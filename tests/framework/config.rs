//! 测试配置管理

use std::path::PathBuf;
use std::time::Duration;

/// 测试配置
#[derive(Debug, Clone)]
pub struct TestConfig {
    /// 原生二进制文件路径
    pub native_binary: PathBuf,
    /// Rust 实现二进制文件路径
    pub rust_binary: PathBuf,
    /// 测试超时时间
    pub timeout: Duration,
    /// 失败时立即停止
    pub fail_fast: bool,
    /// 是否捕获标准输出
    pub capture_stdout: bool,
    /// 是否捕获标准错误
    pub capture_stderr: bool,
    /// 重试次数
    pub retry_count: usize,
    /// 重试延迟
    pub retry_delay: Duration,
}

impl Default for TestConfig {
    fn default() -> Self {
        Self {
            native_binary: PathBuf::from("/usr/bin"),
            rust_binary: PathBuf::from("./target/debug"),
            timeout: Duration::from_secs(30),
            fail_fast: false,
            capture_stdout: true,
            capture_stderr: true,
            retry_count: 3,
            retry_delay: Duration::from_millis(100),
        }
    }
}

impl TestConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn native_binary(mut self, path: PathBuf) -> Self {
        self.native_binary = path;
        self
    }

    pub fn rust_binary(mut self, path: PathBuf) -> Self {
        self.rust_binary = path;
        self
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn fail_fast(mut self, fail_fast: bool) -> Self {
        self.fail_fast = fail_fast;
        self
    }

    pub fn retry_count(mut self, count: usize) -> Self {
        self.retry_count = count;
        self
    }

    pub fn retry_delay(mut self, delay: Duration) -> Self {
        self.retry_delay = delay;
        self
    }
}
