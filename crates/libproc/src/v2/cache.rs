//! 缓存优化功能
//!
//! 提供LRU缓存和自动过期机制，优化进程数据的内存使用。

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// LRU缓存条目
#[derive(Debug, Clone)]
struct CacheEntry<V> {
    /// 缓存的值
    value: V,
    
    /// 最后访问时间
    last_access: Instant,
    
    /// 创建时间
    created_at: Instant,
}

impl<V> CacheEntry<V> {
    /// 创建新的缓存条目
    fn new(value: V) -> Self {
        let now = Instant::now();
        Self {
            value,
            last_access: now,
            created_at: now,
        }
    }
    
    /// 更新最后访问时间
    fn touch(&mut self) {
        self.last_access = Instant::now();
    }
    
    /// 检查是否过期
    fn is_expired(&self, ttl: Duration) -> bool {
        self.created_at.elapsed() > ttl
    }
    
    /// 获取空闲时间
    fn idle_time(&self) -> Duration {
        self.last_access.elapsed()
    }
}

/// LRU缓存配置
#[derive(Debug, Clone)]
pub struct CacheConfig {
    /// 最大缓存条目数
    pub max_size: usize,
    
    /// 生存时间（TTL）
    pub ttl: Option<Duration>,
    
    /// 空闲超时时间
    pub idle_timeout: Option<Duration>,
    
    /// 是否启用自动清理
    pub auto_cleanup: bool,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            max_size: 1000,
            ttl: Some(Duration::from_secs(60)),
            idle_timeout: Some(Duration::from_secs(30)),
            auto_cleanup: true,
        }
    }
}

impl CacheConfig {
    /// 创建无限制的缓存配置
    pub fn unlimited() -> Self {
        Self {
            max_size: usize::MAX,
            ttl: None,
            idle_timeout: None,
            auto_cleanup: false,
        }
    }
    
    /// 创建小型缓存配置
    pub fn small() -> Self {
        Self {
            max_size: 100,
            ttl: Some(Duration::from_secs(30)),
            idle_timeout: Some(Duration::from_secs(15)),
            auto_cleanup: true,
        }
    }
    
    /// 创建大型缓存配置
    pub fn large() -> Self {
        Self {
            max_size: 10000,
            ttl: Some(Duration::from_secs(300)),
            idle_timeout: Some(Duration::from_secs(60)),
            auto_cleanup: true,
        }
    }
}

/// LRU缓存
pub struct LruCache<K, V> {
    /// 缓存数据
    cache: HashMap<K, CacheEntry<V>>,
    
    /// 访问顺序（最近访问的在前）
    access_order: Vec<K>,
    
    /// 缓存配置
    config: CacheConfig,
    
    /// 统计信息
    stats: CacheStats,
}

impl<K, V> LruCache<K, V>
where
    K: Eq + std::hash::Hash + Clone,
    V: Clone,
{
    /// 创建新的LRU缓存
    pub fn new(config: CacheConfig) -> Self {
        Self {
            cache: HashMap::new(),
            access_order: Vec::new(),
            config,
            stats: CacheStats::default(),
        }
    }
    
    /// 使用默认配置创建缓存
    pub fn with_default_config() -> Self {
        Self::new(CacheConfig::default())
    }
    
    /// 获取缓存值
    pub fn get(&mut self, key: &K) -> Option<V> {
        // 先检查是否存在和是否过期
        let should_remove = if let Some(entry) = self.cache.get(key) {
            if let Some(ttl) = self.config.ttl {
                if entry.is_expired(ttl) {
                    true
                } else if let Some(idle_timeout) = self.config.idle_timeout {
                    entry.idle_time() > idle_timeout
                } else {
                    false
                }
            } else if let Some(idle_timeout) = self.config.idle_timeout {
                entry.idle_time() > idle_timeout
            } else {
                false
            }
        } else {
            self.stats.misses += 1;
            return None;
        };
        
        // 如果需要移除，先移除再返回
        if should_remove {
            self.stats.expired_count += 1;
            self.cache.remove(key);
            self.access_order.retain(|k| k != key);
            return None;
        }
        
        // 更新访问时间和顺序，然后返回值
        if let Some(entry) = self.cache.get_mut(key) {
            entry.touch();
            let value = entry.value.clone();
            
            // 更新访问顺序
            self.access_order.retain(|k| k != key);
            self.access_order.insert(0, key.clone());
            
            self.stats.hits += 1;
            Some(value)
        } else {
            None
        }
    }
    
    /// 插入缓存值
    pub fn insert(&mut self, key: K, value: V) {
        // 如果已存在，更新值
        let exists = self.cache.contains_key(&key);
        if exists {
            if let Some(entry) = self.cache.get_mut(&key) {
                entry.value = value;
                entry.touch();
            }
            // 更新访问顺序需要在释放可变借用后
            self.access_order.retain(|k| k != &key);
            self.access_order.insert(0, key);
            return;
        }
        
        // 检查是否需要驱逐
        if self.cache.len() >= self.config.max_size {
            self.evict_lru();
        }
        
        // 插入新条目
        self.cache.insert(key.clone(), CacheEntry::new(value));
        self.access_order.insert(0, key);
        self.stats.inserts += 1;
    }
    
    /// 移除缓存值
    pub fn remove(&mut self, key: &K) -> Option<V> {
        if let Some(entry) = self.cache.remove(key) {
            self.access_order.retain(|k| k != key);
            self.stats.removals += 1;
            Some(entry.value)
        } else {
            None
        }
    }
    
    /// 清空缓存
    pub fn clear(&mut self) {
        self.cache.clear();
        self.access_order.clear();
        self.stats.clears += 1;
    }
    
    /// 获取缓存大小
    pub fn len(&self) -> usize {
        self.cache.len()
    }
    
    /// 检查缓存是否为空
    pub fn is_empty(&self) -> bool {
        self.cache.is_empty()
    }
    
    /// 获取统计信息
    pub fn stats(&self) -> &CacheStats {
        &self.stats
    }
    
    /// 重置统计信息
    pub fn reset_stats(&mut self) {
        self.stats = CacheStats::default();
    }
    
    /// 清理过期条目
    pub fn cleanup_expired(&mut self) -> usize {
        let mut removed = 0;
        let keys_to_remove: Vec<K> = self.cache.iter()
            .filter(|(_, entry)| {
                if let Some(ttl) = self.config.ttl {
                    if entry.is_expired(ttl) {
                        return true;
                    }
                }
                if let Some(idle_timeout) = self.config.idle_timeout {
                    if entry.idle_time() > idle_timeout {
                        return true;
                    }
                }
                false
            })
            .map(|(k, _)| k.clone())
            .collect();
        
        for key in keys_to_remove {
            self.remove(&key);
            removed += 1;
        }
        
        self.stats.expired_count += removed;
        removed
    }
    
    /// 更新访问顺序
    fn update_access_order(&mut self, key: &K) {
        self.access_order.retain(|k| k != key);
        self.access_order.insert(0, key.clone());
    }
    
    /// 驱逐最少使用的条目
    fn evict_lru(&mut self) {
        if let Some(key) = self.access_order.pop() {
            self.cache.remove(&key);
            self.stats.evictions += 1;
        }
    }
}

/// 缓存统计信息
#[derive(Debug, Clone, Default)]
pub struct CacheStats {
    /// 命中次数
    pub hits: usize,
    
    /// 未命中次数
    pub misses: usize,
    
    /// 插入次数
    pub inserts: usize,
    
    /// 移除次数
    pub removals: usize,
    
    /// 驱逐次数
    pub evictions: usize,
    
    /// 过期次数
    pub expired_count: usize,
    
    /// 清空次数
    pub clears: usize,
}

impl CacheStats {
    /// 获取命中率
    pub fn hit_rate(&self) -> f64 {
        let total = self.hits + self.misses;
        if total > 0 {
            self.hits as f64 / total as f64
        } else {
            0.0
        }
    }
    
    /// 获取未命中率
    pub fn miss_rate(&self) -> f64 {
        1.0 - self.hit_rate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_lru_cache_basic() {
        let mut cache = LruCache::new(CacheConfig {
            max_size: 3,
            ttl: None,
            idle_timeout: None,
            auto_cleanup: false,
        });
        
        cache.insert(1, "one");
        cache.insert(2, "two");
        cache.insert(3, "three");
        
        assert_eq!(cache.len(), 3);
        assert_eq!(cache.get(&1), Some("one"));
        assert_eq!(cache.get(&2), Some("two"));
        assert_eq!(cache.get(&3), Some("three"));
    }
    
    #[test]
    fn test_lru_cache_eviction() {
        let mut cache = LruCache::new(CacheConfig {
            max_size: 2,
            ttl: None,
            idle_timeout: None,
            auto_cleanup: false,
        });
        
        cache.insert(1, "one");
        cache.insert(2, "two");
        cache.insert(3, "three"); // 应该驱逐1
        
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.get(&1), None); // 已被驱逐
        assert_eq!(cache.get(&2), Some("two"));
        assert_eq!(cache.get(&3), Some("three"));
    }
    
    #[test]
    fn test_lru_cache_update() {
        let mut cache = LruCache::with_default_config();
        
        cache.insert(1, "one");
        cache.insert(1, "ONE"); // 更新值
        
        assert_eq!(cache.len(), 1);
        assert_eq!(cache.get(&1), Some("ONE"));
    }
    
    #[test]
    fn test_lru_cache_remove() {
        let mut cache = LruCache::with_default_config();
        
        cache.insert(1, "one");
        assert_eq!(cache.remove(&1), Some("one"));
        assert_eq!(cache.len(), 0);
        assert_eq!(cache.get(&1), None);
    }
    
    #[test]
    fn test_lru_cache_clear() {
        let mut cache = LruCache::with_default_config();
        
        cache.insert(1, "one");
        cache.insert(2, "two");
        cache.clear();
        
        assert_eq!(cache.len(), 0);
        assert!(cache.is_empty());
    }
    
    #[test]
    fn test_lru_cache_stats() {
        let mut cache = LruCache::with_default_config();
        
        cache.insert(1, "one");
        cache.get(&1); // hit
        cache.get(&2); // miss
        
        let stats = cache.stats();
        assert_eq!(stats.hits, 1);
        assert_eq!(stats.misses, 1);
        assert_eq!(stats.hit_rate(), 0.5);
    }
    
    #[test]
    fn test_cache_expiration() {
        let mut cache = LruCache::new(CacheConfig {
            max_size: 10,
            ttl: Some(Duration::from_millis(100)),
            idle_timeout: None,
            auto_cleanup: false,
        });
        
        cache.insert(1, "one");
        assert_eq!(cache.get(&1), Some("one"));
        
        std::thread::sleep(Duration::from_millis(150));
        assert_eq!(cache.get(&1), None); // 已过期
    }
    
    #[test]
    fn test_idle_timeout() {
        let mut cache = LruCache::new(CacheConfig {
            max_size: 10,
            ttl: None,
            idle_timeout: Some(Duration::from_millis(100)),
            auto_cleanup: false,
        });
        
        cache.insert(1, "one");
        std::thread::sleep(Duration::from_millis(150));
        
        assert_eq!(cache.get(&1), None); // 空闲超时
    }
    
    #[test]
    fn test_cleanup_expired() {
        let mut cache = LruCache::new(CacheConfig {
            max_size: 10,
            ttl: Some(Duration::from_millis(100)),
            idle_timeout: None,
            auto_cleanup: false,
        });
        
        cache.insert(1, "one");
        cache.insert(2, "two");
        
        std::thread::sleep(Duration::from_millis(150));
        
        let removed = cache.cleanup_expired();
        assert_eq!(removed, 2);
        assert_eq!(cache.len(), 0);
    }
}