# libproc 重构方案 - 对齐 libproc2

## 当前架构的问题分析

### 1. **API设计问题**

#### 问题1.1: 过度耦合的迭代器设计
```rust
// 当前设计：PidsInfo 和 ThreadsInfo 混合了数据和迭代逻辑
pub struct PidsInfo {
    pub items: Vec<PidItem>,  // 要采集的字段
    pub pids: Vec<i32>,       // PID列表
    pub idx: usize,           // 迭代器状态
}
```
**问题**：
- 字段选择（items）和数据源（pids）耦合在一起
- 迭代器状态（idx）污染了数据结构
- 无法灵活地重用或组合

#### 问题1.2: 字段枚举设计不灵活
```rust
pub enum PidItem {
    Pid, Ppid, TtyNr, UtimeTicks, ...
}
```
**问题**：
- 枚举方式限制了扩展性
- 无法表达字段之间的关系
- 难以支持动态字段选择

#### 问题1.3: 数据结构臃肿
```rust
pub struct PidsStack {
    pub pid: i32,
    pub lwp: Option<i32>,
    pub nlwp: Option<i32>,
    // ... 20+ 个 Option 字段
}
```
**问题**：
- 所有字段都是 Option，内存效率低
- 字段过多，难以维护
- 无法区分"未请求"和"读取失败"

### 2. **性能问题**

- 每次迭代都重新读取文件
- 没有缓存机制
- 大量的 Option 检查开销
- 字符串解析重复进行

### 3. **可用性问题**

- API 不直观，学习曲线陡峭
- 错误处理不一致
- 缺少类型安全的字段访问
- 文档不足

## libproc2 的设计理念

### 核心概念

1. **信息源（Info）**：表示数据源的句柄
2. **项（Item）**：表示单个数据点
3. **栈（Stack）**：表示一组相关的项
4. **链（Chain）**：表示多个栈的集合

### 设计原则

1. **关注点分离**：数据获取、解析、迭代分离
2. **延迟计算**：只在需要时读取和解析
3. **类型安全**：使用类型系统保证正确性
4. **零成本抽象**：性能接近手写代码

## 新架构设计

### 1. 核心类型系统

```rust
/// 进程信息项的类型安全标识
pub trait Item: Sized {
    /// 项的唯一标识符
    const ID: ItemId;
    
    /// 项的值类型
    type Value;
    
    /// 从原始数据中提取值
    fn extract(data: &ProcessData) -> Option<Self::Value>;
}

/// 项标识符
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum ItemId {
    Pid,
    Ppid,
    Comm,
    Cmdline,
    State,
    Utime,
    Stime,
    // ... 更多项
}

/// 具体的项类型（零大小类型，用于类型级编程）
pub struct Pid;
pub struct Ppid;
pub struct Comm;
pub struct Cmdline;
// ... 更多

impl Item for Pid {
    const ID: ItemId = ItemId::Pid;
    type Value = i32;
    
    fn extract(data: &ProcessData) -> Option<i32> {
        Some(data.pid)
    }
}

impl Item for Comm {
    const ID: ItemId = ItemId::Comm;
    type Value = String;
    
    fn extract(data: &ProcessData) -> Option<String> {
        data.comm.clone()
    }
}
```

### 2. 进程数据结构

```rust
/// 进程的原始数据（内部使用）
#[derive(Clone, Debug)]
struct ProcessData {
    pid: i32,
    
    // 延迟加载的数据
    stat: OnceCell<StatData>,
    status: OnceCell<StatusData>,
    cmdline: OnceCell<Vec<String>>,
    comm: OnceCell<String>,
    
    // 元数据
    read_errors: HashMap<ItemId, Error>,
}

/// /proc/[pid]/stat 的解析结果
#[derive(Clone, Debug)]
struct StatData {
    state: char,
    ppid: i32,
    pgrp: i32,
    session: i32,
    tty_nr: i32,
    utime: u64,
    stime: u64,
    // ... 其他字段
}

/// /proc/[pid]/status 的解析结果
#[derive(Clone, Debug)]
struct StatusData {
    uid: (u32, u32, u32, u32),  // real, effective, saved, fs
    gid: (u32, u32, u32, u32),
    vm_size: Option<u64>,
    vm_rss: Option<u64>,
    // ... 其他字段
}
```

### 3. 信息源（Info）

```rust
/// 进程信息源
pub struct ProcInfo {
    // 配置
    config: ProcConfig,
    
    // 缓存
    cache: RefCell<HashMap<i32, Arc<ProcessData>>>,
}

#[derive(Clone, Debug)]
pub struct ProcConfig {
    /// 是否缓存进程数据
    pub cache_enabled: bool,
    
    /// 缓存大小限制
    pub cache_size: usize,
    
    /// 是否包含内核线程
    pub include_kernel_threads: bool,
}

impl ProcInfo {
    /// 创建新的进程信息源
    pub fn new() -> Result<Self> {
        Self::with_config(ProcConfig::default())
    }
    
    /// 使用自定义配置创建
    pub fn with_config(config: ProcConfig) -> Result<Self> {
        Ok(Self {
            config,
            cache: RefCell::new(HashMap::new()),
        })
    }
    
    /// 获取单个进程的数据
    pub fn get(&self, pid: i32) -> Result<Process> {
        let data = self.load_process_data(pid)?;
        Ok(Process {
            data,
            info: self,
        })
    }
    
    /// 迭代所有进程
    pub fn iter(&self) -> Result<ProcessIter> {
        let pids = list_pids()?;
        Ok(ProcessIter {
            info: self,
            pids: pids.into_iter(),
        })
    }
    
    /// 根据条件过滤进程
    pub fn filter<F>(&self, predicate: F) -> Result<Vec<Process>>
    where
        F: Fn(&Process) -> bool,
    {
        self.iter()?
            .filter(|p| predicate(p))
            .collect()
    }
    
    // 内部方法
    fn load_process_data(&self, pid: i32) -> Result<Arc<ProcessData>> {
        // 检查缓存
        if self.config.cache_enabled {
            if let Some(data) = self.cache.borrow().get(&pid) {
                return Ok(Arc::clone(data));
            }
        }
        
        // 加载数据
        let data = Arc::new(ProcessData::load(pid)?);
        
        // 更新缓存
        if self.config.cache_enabled {
            self.cache.borrow_mut().insert(pid, Arc::clone(&data));
        }
        
        Ok(data)
    }
}
```

### 4. 进程句柄

```rust
/// 进程句柄（轻量级，可复制）
#[derive(Clone)]
pub struct Process<'a> {
    data: Arc<ProcessData>,
    info: &'a ProcInfo,
}

impl<'a> Process<'a> {
    /// 获取 PID
    pub fn pid(&self) -> i32 {
        self.data.pid
    }
    
    /// 类型安全的字段访问
    pub fn get<I: Item>(&self) -> Result<I::Value> {
        I::extract(&self.data)
            .ok_or_else(|| Error::ItemNotAvailable(I::ID))
    }
    
    /// 批量获取多个字段
    pub fn get_many<T>(&self) -> Result<T>
    where
        T: FromProcess,
    {
        T::from_process(self)
    }
    
    /// 获取子进程
    pub fn children(&self) -> Result<Vec<Process<'a>>> {
        let ppid = self.pid();
        self.info.filter(|p| {
            p.get::<Ppid>().ok() == Some(ppid)
        })
    }
    
    /// 获取线程
    pub fn threads(&self) -> Result<Vec<Thread<'a>>> {
        let tids = list_task_tids(self.pid())?;
        tids.into_iter()
            .map(|tid| Thread::load(self.info, self.pid(), tid))
            .collect()
    }
}

/// 线程句柄
pub struct Thread<'a> {
    pid: i32,
    tid: i32,
    data: Arc<ThreadData>,
    info: &'a ProcInfo,
}
```

### 5. 批量字段提取

```rust
/// 从进程中提取数据的 trait
pub trait FromProcess: Sized {
    fn from_process<'a>(process: &Process<'a>) -> Result<Self>;
}

/// 自动派生宏支持
#[derive(FromProcess)]
pub struct ProcessInfo {
    pub pid: i32,
    pub ppid: i32,
    pub comm: String,
    pub state: char,
}

// 宏展开后的实现
impl FromProcess for ProcessInfo {
    fn from_process<'a>(process: &Process<'a>) -> Result<Self> {
        Ok(Self {
            pid: process.get::<Pid>()?,
            ppid: process.get::<Ppid>()?,
            comm: process.get::<Comm>()?,
            state: process.get::<State>()?,
        })
    }
}
```

### 6. 迭代器设计

```rust
/// 进程迭代器
pub struct ProcessIter<'a> {
    info: &'a ProcInfo,
    pids: std::vec::IntoIter<i32>,
}

impl<'a> Iterator for ProcessIter<'a> {
    type Item = Process<'a>;
    
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let pid = self.pids.next()?;
            
            // 尝试加载进程，跳过失败的
            match self.info.get(pid) {
                Ok(process) => return Some(process),
                Err(_) => continue,  // 进程可能已退出
            }
        }
    }
}

/// 支持过滤的迭代器适配器
pub struct FilteredProcessIter<'a, F> {
    inner: ProcessIter<'a>,
    predicate: F,
}

impl<'a, F> Iterator for FilteredProcessIter<'a, F>
where
    F: Fn(&Process) -> bool,
{
    type Item = Process<'a>;
    
    fn next(&mut self) -> Option<Self::Item> {
        self.inner.find(|p| (self.predicate)(p))
    }
}
```

### 7. 系统信息API

```rust
/// 系统信息
pub struct SysInfo {
    config: SysConfig,
}

impl SysInfo {
    pub fn new() -> Result<Self> {
        Ok(Self {
            config: SysConfig::default(),
        })
    }
    
    /// 获取系统运行时间
    pub fn uptime(&self) -> Result<Duration> {
        read_uptime()
    }
    
    /// 获取负载平均值
    pub fn loadavg(&self) -> Result<LoadAvg> {
        read_loadavg()
    }
    
    /// 获取内存信息
    pub fn meminfo(&self) -> Result<MemInfo> {
        read_meminfo()
    }
    
    /// 获取CPU信息
    pub fn cpuinfo(&self) -> Result<CpuInfo> {
        read_cpuinfo()
    }
}
```

## 使用示例

### 示例1: 基本使用

```rust
use libproc::{ProcInfo, Pid, Comm, State};

fn main() -> Result<()> {
    let info = ProcInfo::new()?;
    
    // 获取单个进程
    let process = info.get(1)?;
    println!("PID: {}", process.get::<Pid>()?);
    println!("Comm: {}", process.get::<Comm>()?);
    println!("State: {}", process.get::<State>()?);
    
    Ok(())
}
```

### 示例2: 迭代所有进程

```rust
use libproc::{ProcInfo, Comm};

fn main() -> Result<()> {
    let info = ProcInfo::new()?;
    
    for process in info.iter()? {
        if let Ok(comm) = process.get::<Comm>() {
            println!("{}: {}", process.pid(), comm);
        }
    }
    
    Ok(())
}
```

### 示例3: 过滤进程

```rust
use libproc::{ProcInfo, Comm, Euid};

fn main() -> Result<()> {
    let info = ProcInfo::new()?;
    
    // 查找所有名为 "bash" 的进程
    let bash_processes = info.filter(|p| {
        p.get::<Comm>().ok() == Some("bash".to_string())
    })?;
    
    // 查找当前用户的进程
    let my_uid = unsafe { libc::getuid() };
    let my_processes = info.filter(|p| {
        p.get::<Euid>().ok() == Some(my_uid)
    })?;
    
    Ok(())
}
```

### 示例4: 批量字段提取

```rust
use libproc::{ProcInfo, FromProcess};

#[derive(FromProcess)]
struct ProcessSummary {
    pid: i32,
    ppid: i32,
    comm: String,
    state: char,
    utime: u64,
    stime: u64,
}

fn main() -> Result<()> {
    let info = ProcInfo::new()?;
    
    for process in info.iter()? {
        if let Ok(summary) = process.get_many::<ProcessSummary>() {
            println!("{:?}", summary);
        }
    }
    
    Ok(())
}
```

### 示例5: pidof 实现

```rust
use libproc::{ProcInfo, Comm, Cmdline};

fn pidof(program: &str) -> Result<Vec<i32>> {
    let info = ProcInfo::new()?;
    
    let pids = info.filter(|p| {
        // 匹配 comm
        if p.get::<Comm>().ok().as_deref() == Some(program) {
            return true;
        }
        
        // 匹配 cmdline
        if let Ok(cmdline) = p.get::<Cmdline>() {
            if !cmdline.is_empty() {
                let exe = &cmdline[0];
                if exe.ends_with(program) {
                    return true;
                }
            }
        }
        
        false
    })?;
    
    Ok(pids.into_iter().map(|p| p.pid()).collect())
}
```

## 迁移策略

### Phase 1: 新API实现（不破坏现有代码）

1. 在 `libproc` 中创建新的模块 `v2`
2. 实现新的 API
3. 保持旧 API 不变
4. 添加 feature flag `libproc-v2`

### Phase 2: 工具迁移

1. 创建迁移指南文档
2. 逐个工具迁移到新 API
3. 保持输出兼容性

### Phase 3: 废弃旧API

1. 标记旧 API 为 deprecated
2. 提供迁移工具
3. 在下一个主版本中移除

## 性能优化

### 1. 延迟加载

```rust
impl ProcessData {
    fn stat(&self) -> Result<&StatData> {
        self.stat.get_or_try_init(|| {
            read_and_parse_stat(self.pid)
        })
    }
}
```

### 2. 缓存策略

- LRU 缓存最近访问的进程
- 可配置的缓存大小
- 自动失效机制

### 3. 批量读取

```rust
impl ProcInfo {
    /// 批量加载多个进程
    pub fn get_many(&self, pids: &[i32]) -> Vec<Result<Process>> {
        // 并行读取
        pids.par_iter()
            .map(|&pid| self.get(pid))
            .collect()
    }
}
```

## 测试策略

### 1. 单元测试

- 每个 Item 的 extract 方法
- 解析函数
- 缓存逻辑

### 2. 集成测试

- 完整的工作流
- 错误处理
- 边界情况

### 3. 性能测试

- 基准测试
- 内存使用
- 与旧 API 对比

## 文档计划

1. **API 文档**：完整的 rustdoc
2. **迁移指南**：从旧 API 到新 API
3. **设计文档**：架构决策记录
4. **示例集合**：常见用例

## 时间表

- **Week 1-2**: 核心类型系统和 ProcessData
- **Week 3-4**: ProcInfo 和迭代器
- **Week 5-6**: 所有 Item 实现
- **Week 7-8**: 测试和文档
- **Week 9-10**: 工具迁移
- **Week 11-12**: 性能优化和发布

## 总结

新架构的优势：

1. **类型安全**：编译时保证字段访问正确
2. **高性能**：延迟加载和缓存
3. **易用性**：直观的 API
4. **可扩展**：容易添加新字段
5. **可维护**：清晰的关注点分离

这个设计完全对齐 libproc2 的理念，同时利用 Rust 的类型系统提供更好的安全性和性能。