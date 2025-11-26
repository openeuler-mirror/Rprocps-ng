//! 测试验证框架核心模块
//!
//! 提供用于对比 Rust 实现与原生 procps-ng 工具输出的测试框架

#![allow(dead_code)]
#![allow(unused_imports)]

pub mod comparator;
pub mod config;
pub mod executor;
pub mod format;
pub mod helpers;
pub mod normalizer;
pub mod numeric;
pub mod reporter;
pub mod tolerance;
pub mod validator;

pub use comparator::ComparisonResult;
pub use config::TestConfig;
pub use executor::{TestCase, TestExecutor, TestSuite};
pub use format::FormatValidator;
pub use helpers::*;
pub use normalizer::{Normalizer, PidMapper};
pub use reporter::{ReportFormat, TestReporter};
pub use tolerance::ToleranceValidator;
pub use validator::OutputValidator;

/// 测试结果
#[derive(Debug, Clone)]
pub struct TestResult {
    pub test_id: String,
    pub test_name: String,
    pub passed: bool,
    pub duration_ms: u64,
    pub native_output: String,
    pub rust_output: String,
    pub comparison: ComparisonResult,
    pub error: Option<String>,
}

impl TestResult {
    pub fn passed(&self) -> bool {
        self.passed
    }

    pub fn failed(&self) -> bool {
        !self.passed
    }
}

/// 测试套件结果
#[derive(Debug, Clone)]
pub struct TestSuiteResult {
    pub suite_name: String,
    pub results: Vec<TestResult>,
    pub total_duration_ms: u64,
}

impl TestSuiteResult {
    pub fn passed_count(&self) -> usize {
        self.results.iter().filter(|r| r.passed).count()
    }

    pub fn failed_count(&self) -> usize {
        self.results.iter().filter(|r| !r.passed).count()
    }

    pub fn total_count(&self) -> usize {
        self.results.len()
    }

    pub fn has_failures(&self) -> bool {
        self.failed_count() > 0
    }

    pub fn pass_rate(&self) -> f64 {
        if self.total_count() == 0 {
            return 0.0;
        }
        self.passed_count() as f64 / self.total_count() as f64
    }
}
