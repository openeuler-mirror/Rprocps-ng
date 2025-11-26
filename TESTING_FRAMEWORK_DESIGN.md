# Rprocps-ng 测试验证框架设计方案

## 1. 执行摘要

本文档设计了一个全面的测试验证框架，用于确保 Rust 重构的 procps-ng 工具与原生实现完全一致。该框架超越简单的 diff 对比，提供多层次、多维度的验证策略，确保输出内容、数值格式、边界情况、性能表现等方面的完全复刻。

## 2. 现有测试方法分析

### 2.1 当前方法的优势

1. **简单直接**：使用 bash diff 对比，易于理解和实施
2. **快速反馈**：能快速发现明显的输出差异
3. **覆盖广泛**：已覆盖多种命令行参数组合
4. **自动化程度高**：通过脚本批量执行测试

### 2.2 当前方法的局限性

#### 2.2.1 动态数据问题
- **时间戳差异**：uptime、ps 等命令包含实时时间戳
- **进程状态变化**：进程列表在测试期间可能变化
- **系统负载波动**：CPU、内存使用率实时变化
- **并发执行干扰**：测试脚本本身影响系统状态

#### 2.2.2 格式细节遗漏
- **空格数量**：diff 可能忽略空格数量差异
- **对齐方式**：列对齐的细微差异难以发现
- **数值精度**：浮点数舍入方式的差异
- **单位格式**：如 "1.5G" vs "1.5Gi" 的细微差别
- **颜色代码**：ANSI 转义序列的差异

#### 2.2.3 边界情况覆盖不足
- **极端数值**：超大内存、超多进程的情况
- **特殊字符**：进程名包含特殊字符
- **错误路径**：各种错误情况的输出一致性
- **国际化**：不同 locale 下的输出

#### 2.2.4 性能验证缺失
- **执行时间**：无法验证性能是否退化
- **内存使用**：无法监控内存占用
- **系统调用**：无法验证系统调用次数和效率

#### 2.2.5 回归测试困难
- **快照管理**：缺乏系统化的输出快照管理
- **版本追踪**：难以追踪不同版本间的变化
- **失败分析**：失败时缺乏详细的诊断信息

## 3. 测试验证框架架构

### 3.1 整体架构

```
┌─────────────────────────────────────────────────────────────┐
│                    测试验证框架总控                          │
│                  (Test Orchestrator)                        │
└────────────────────┬────────────────────────────────────────┘
                     │
        ┌────────────┼────────────┐
        │            │            │
        ▼            ▼            ▼
┌──────────────┐ ┌──────────────┐ ┌──────────────┐
│  单元测试层  │ │  集成测试层  │ │  系统测试层  │
│  (Unit)      │ │ (Integration)│ │  (System)    │
└──────┬───────┘ └──────┬───────┘ └──────┬───────┘
       │                │                │
       └────────────────┼────────────────┘
                        │
        ┌───────────────┼───────────────┐
        │               │               │
        ▼               ▼               ▼
┌──────────────┐ ┌──────────────┐ ┌──────────────┐
│  输出验证器  │ │  性能验证器  │ │  兼容性验证  │
│  (Output)    │ │ (Performance)│ │ (Compat)     │
└──────┬───────┘ └──────┬───────┘ └──────┬───────┘
       │                │                │
       └────────────────┼────────────────┘
                        │
                        ▼
        ┌───────────────────────────────┐
        │      测试数据管理系统          │
        │   (Test Data Management)      │
        │  - Golden Snapshots           │
        │  - Test Fixtures              │
        │  - Mock Data                  │
        └───────────────┬───────────────┘
                        │
                        ▼
        ┌───────────────────────────────┐
        │      测试报告系统              │
        │   (Reporting System)          │
        │  - HTML Reports               │
        │  - Metrics Dashboard          │
        │  - Trend Analysis             │
        └───────────────────────────────┘
```

### 3.2 核心组件

#### 3.2.1 测试执行引擎 (Test Executor)
```rust
// tests/framework/executor.rs
pub struct TestExecutor {
    native_binary: PathBuf,
    rust_binary: PathBuf,
    config: TestConfig,
    reporters: Vec<Box<dyn Reporter>>,
}

impl TestExecutor {
    pub fn run_test_suite(&self, suite: &TestSuite) -> TestResult;
    pub fn run_single_test(&self, test: &TestCase) -> TestResult;
    pub fn compare_outputs(&self, native: &Output, rust: &Output) -> Comparison;
}
```

#### 3.2.2 输出验证器 (Output Validator)
```rust
// tests/framework/validator.rs
pub trait OutputValidator {
    fn validate(&self, native: &str, rust: &str) -> ValidationResult;
}

pub struct StructuredValidator {
    // 结构化对比：按行、按列、按字段
}

pub struct NumericValidator {
    // 数值精度验证
    tolerance: f64,
}

pub struct FormatValidator {
    // 格式细节验证：空格、对齐、颜色
}
```

#### 3.2.3 测试数据管理器 (Test Data Manager)
```rust
// tests/framework/data_manager.rs
pub struct TestDataManager {
    snapshot_dir: PathBuf,
    fixture_dir: PathBuf,
}

impl TestDataManager {
    pub fn save_snapshot(&self, test_id: &str, output: &str);
    pub fn load_snapshot(&self, test_id: &str) -> Option<String>;
    pub fn create_fixture(&self, name: &str) -> TestFixture;
}
```

## 4. 输出对比验证策略

### 4.1 多层次验证方法

#### 4.1.1 字节级精确对比
```rust
pub struct ByteLevelComparator {
    ignore_timestamps: bool,
    ignore_pids: bool,
    ignore_dynamic_values: bool,
}

impl ByteLevelComparator {
    pub fn compare(&self, left: &[u8], right: &[u8]) -> ComparisonResult {
        // 逐字节对比，标记差异位置
    }
}
```

#### 4.1.2 结构化对比
```rust
pub struct StructuredComparator {
    parsers: HashMap<String, Box<dyn OutputParser>>,
}

impl StructuredComparator {
    pub fn compare(&self, cmd: &str, left: &str, right: &str) -> ComparisonResult {
        // 1. 解析输出为结构化数据
        let left_data = self.parse(cmd, left)?;
        let right_data = self.parse(cmd, right)?;
        
        // 2. 对比结构
        self.compare_structure(&left_data, &right_data)?;
        
        // 3. 对比数值
        self.compare_values(&left_data, &right_data)?;
        
        // 4. 对比格式
        self.compare_format(left, right)?;
    }
}
```

#### 4.1.3 语义级对比
```rust
pub struct SemanticComparator {
    // 理解输出含义，允许等价但不同的表达
}

impl SemanticComparator {
    pub fn compare(&self, left: &str, right: &str) -> ComparisonResult {
        // 例如：
        // "1024K" 等价于 "1M"
        // "0.00" 等价于 "0"
        // "running" 等价于 "R"
    }
}
```

### 4.2 动态数据处理策略

#### 4.2.1 时间戳标准化
```rust
pub struct TimestampNormalizer {
    patterns: Vec<Regex>,
}

impl TimestampNormalizer {
    pub fn normalize(&self, text: &str) -> String {
        // 将时间戳替换为占位符
        // "2025-11-26 10:30:45" -> "<TIMESTAMP>"
        // "10:30:45" -> "<TIME>"
    }
}
```

#### 4.2.2 进程ID标准化
```rust
pub struct PidNormalizer {
    pid_map: HashMap<i32, i32>,
}

impl PidNormalizer {
    pub fn normalize(&self, text: &str) -> String {
        // 将实际PID映射为稳定的测试PID
        // 保持相对关系不变
    }
}
```

#### 4.2.3 快照时间窗口
```rust
pub struct SnapshotWindow {
    duration_ms: u64,
}

impl SnapshotWindow {
    pub fn capture_both(&self, native_cmd: &str, rust_cmd: &str) 
        -> (Output, Output) {
        // 在极短时间窗口内连续执行两个命令
        // 最小化系统状态变化
    }
}
```

### 4.3 格式细节验证

#### 4.3.1 空格和对齐验证
```rust
pub struct WhitespaceValidator {
    check_trailing: bool,
    check_alignment: bool,
}

impl WhitespaceValidator {
    pub fn validate(&self, native: &str, rust: &str) -> ValidationResult {
        // 验证：
        // 1. 列对齐是否一致
        // 2. 空格数量是否相同
        // 3. 制表符使用是否一致
        // 4. 行尾空格处理
    }
}
```

#### 4.3.2 数值格式验证
```rust
pub struct NumericFormatValidator {
    precision_rules: HashMap<String, PrecisionRule>,
}

pub struct PrecisionRule {
    decimal_places: usize,
    rounding_mode: RoundingMode,
    thousand_separator: Option<char>,
}

impl NumericFormatValidator {
    pub fn validate_number(&self, field: &str, native: &str, rust: &str) 
        -> ValidationResult {
        // 验证：
        // 1. 小数位数
        // 2. 舍入方式（向上/向下/四舍五入）
        // 3. 千位分隔符
        // 4. 前导零
        // 5. 正负号
    }
}
```

#### 4.3.3 单位格式验证
```rust
pub struct UnitFormatValidator {
    unit_rules: HashMap<String, UnitRule>,
}

pub struct UnitRule {
    allowed_units: Vec<String>,
    case_sensitive: bool,
    space_before_unit: bool,
}

impl UnitFormatValidator {
    pub fn validate_unit(&self, value: &str) -> ValidationResult {
        // 验证：
        // "1.5G" vs "1.5 G" vs "1.5GB" vs "1.5 GB"
        // "Ki" vs "K" vs "k"
        // 二进制 vs 十进制单位
    }
}
```

#### 4.3.4 颜色代码验证
```rust
pub struct ColorCodeValidator {
    strip_colors: bool,
}

impl ColorCodeValidator {
    pub fn validate(&self, native: &str, rust: &str) -> ValidationResult {
        // 验证 ANSI 转义序列
        // 可选：剥离颜色后对比内容
    }
}
```

## 5. 数值格式精确验证方案

### 5.1 数值提取器

```rust
pub struct NumericExtractor {
    patterns: Vec<NumericPattern>,
}

pub struct NumericPattern {
    field_name: String,
    regex: Regex,
    value_type: NumericType,
}

pub enum NumericType {
    Integer,
    Float { precision: usize },
    Percentage { precision: usize },
    Memory { unit: MemoryUnit },
    Time { format: TimeFormat },
}

impl NumericExtractor {
    pub fn extract_all(&self, text: &str) -> Vec<NumericValue> {
        // 从输出中提取所有数值及其上下文
    }
}
```

### 5.2 数值对比器

```rust
pub struct NumericComparator {
    tolerance_rules: HashMap<String, ToleranceRule>,
}

pub struct ToleranceRule {
    absolute_tolerance: Option<f64>,
    relative_tolerance: Option<f64>,
    allow_rounding_diff: bool,
}

impl NumericComparator {
    pub fn compare(&self, field: &str, native: f64, rust: f64) 
        -> NumericComparisonResult {
        let rule = self.tolerance_rules.get(field)
            .unwrap_or(&ToleranceRule::default());
        
        // 1. 检查绝对差异
        if let Some(abs_tol) = rule.absolute_tolerance {
            if (native - rust).abs() <= abs_tol {
                return NumericComparisonResult::Match;
            }
        }
        
        // 2. 检查相对差异
        if let Some(rel_tol) = rule.relative_tolerance {
            let rel_diff = ((native - rust) / native).abs();
            if rel_diff <= rel_tol {
                return NumericComparisonResult::Match;
            }
        }
        
        // 3. 检查舍入差异
        if rule.allow_rounding_diff {
            if self.is_rounding_difference(native, rust) {
                return NumericComparisonResult::RoundingDiff;
            }
        }
        
        NumericComparisonResult::Mismatch {
            native,
            rust,
            diff: native - rust,
        }
    }
}
```

### 5.3 特定命令的数值规则

```rust
// tests/framework/numeric_rules.rs

pub fn free_numeric_rules() -> HashMap<String, ToleranceRule> {
    let mut rules = HashMap::new();
    
    // 内存值：允许1KB的绝对差异（由于采样时间差）
    rules.insert("total".to_string(), ToleranceRule {
        absolute_tolerance: Some(1024.0),
        relative_tolerance: None,
        allow_rounding_diff: true,
    });
    
    // 百分比：允许0.1%的差异
    rules.insert("percentage".to_string(), ToleranceRule {
        absolute_tolerance: Some(0.1),
        relative_tolerance: None,
        allow_rounding_diff: true,
    });
    
    rules
}

pub fn ps_numeric_rules() -> HashMap<String, ToleranceRule> {
    let mut rules = HashMap::new();
    
    // CPU百分比：允许0.1%的差异
    rules.insert("cpu".to_string(), ToleranceRule {
        absolute_tolerance: Some(0.1),
        relative_tolerance: None,
        allow_rounding_diff: true,
    });
    
    // 内存：允许4KB的差异
    rules.insert("rss".to_string(), ToleranceRule {
        absolute_tolerance: Some(4096.0),
        relative_tolerance: None,
        allow_rounding_diff: true,
    });
    
    rules
}
```

## 6. 测试数据管理方案

### 6.1 Golden Snapshot 系统

```rust
// tests/framework/snapshots.rs

pub struct SnapshotManager {
    base_dir: PathBuf,
    version: String,
}

pub struct Snapshot {
    id: String,
    command: String,
    timestamp: SystemTime,
    output: String,
    metadata: SnapshotMetadata,
}

pub struct SnapshotMetadata {
    system_info: SystemInfo,
    environment: HashMap<String, String>,
    procps_version: String,
}

impl SnapshotManager {
    pub fn create_snapshot(&self, test_case: &TestCase) -> Result<Snapshot> {
        // 1. 执行原生命令
        let output = self.execute_native(&test_case.command)?;
        
        // 2. 收集系统信息
        let metadata = self.collect_metadata()?;
        
        // 3. 保存快照
        let snapshot = Snapshot {
            id: test_case.id.clone(),
            command: test_case.command.clone(),
            timestamp: SystemTime::now(),
            output,
            metadata,
        };
        
        self.save_snapshot(&snapshot)?;
        Ok(snapshot)
    }
    
    pub fn load_snapshot(&self, test_id: &str) -> Result<Snapshot> {
        // 从文件系统加载快照
    }
    
    pub fn update_snapshot(&self, test_id: &str) -> Result<()> {
        // 更新现有快照
    }
    
    pub fn compare_with_snapshot(&self, test_id: &str, actual: &str) 
        -> ComparisonResult {
        // 与快照对比
    }
}
```

### 6.2 测试夹具 (Test Fixtures)

```rust
// tests/framework/fixtures.rs

pub struct TestFixture {
    name: String,
    setup: Box<dyn Fn() -> Result<()>>,
    teardown: Box<dyn Fn() -> Result<()>>,
}

pub struct ProcessFixture {
    // 创建可控的测试进程
    processes: Vec<TestProcess>,
}

impl ProcessFixture {
    pub fn create_process(&mut self, config: ProcessConfig) -> Result<TestProcess> {
        // 创建具有特定属性的测试进程
    }
    
    pub fn cleanup(&mut self) -> Result<()> {
        // 清理所有测试进程
    }
}

pub struct MemoryFixture {
    // 创建特定内存状态
}

pub struct FileSystemFixture {
    // 创建临时文件系统结构
    temp_dir: TempDir,
}
```

### 6.3 Mock 数据生成器

```rust
// tests/framework/mock_data.rs

pub struct MockDataGenerator {
    seed: u64,
}

impl MockDataGenerator {
    pub fn generate_proc_stat(&self) -> String {
        // 生成 /proc/stat 的模拟数据
    }
    
    pub fn generate_proc_meminfo(&self) -> String {
        // 生成 /proc/meminfo 的模拟数据
    }
    
    pub fn generate_proc_pid_stat(&self, pid: i32) -> String {
        // 生成 /proc/[pid]/stat 的模拟数据
    }
}
```

## 7. 本地测试执行流程

### 7.1 测试执行流程

```rust
// tests/framework/runner.rs

pub struct TestRunner {
    config: TestConfig,
    executor: TestExecutor,
    reporter: TestReporter,
}

impl TestRunner {
    pub fn run_all_tests(&self) -> TestRunResult {
        let mut results = Vec::new();
        
        // 1. 发现所有测试
        let test_suites = self.discover_tests()?;
        
        // 2. 按优先级排序
        let ordered_suites = self.prioritize_tests(test_suites);
        
        // 3. 执行测试
        for suite in ordered_suites {
            let suite_result = self.run_suite(&suite)?;
            results.push(suite_result);
            
            // 4. 早期失败检测
            if self.config.fail_fast && suite_result.has_failures() {
                break;
            }
        }
        
        // 5. 生成报告
        let report = self.reporter.generate_report(&results)?;
        
        // 6. 保存结果
        self.save_results(&results)?;
        
        TestRunResult {
            results,
            report,
            summary: self.calculate_summary(&results),
        }
    }
}
```

### 7.2 并行测试执行

```rust
// tests/framework/parallel.rs

pub struct ParallelTestRunner {
    thread_pool: ThreadPool,
    max_concurrent: usize,
}

impl ParallelTestRunner {
    pub fn run_tests_parallel(&self, tests: Vec<TestCase>) 
        -> Vec<TestResult> {
        let (tx, rx) = mpsc::channel();
        
        for test in tests {
            let tx = tx.clone();
            self.thread_pool.execute(move || {
                let result = self.run_single_test(&test);
                tx.send(result).unwrap();
            });
        }
        
        drop(tx);
        rx.iter().collect()
    }
}
```

## 8. 测试报告和可视化方案

### 8.1 HTML 报告生成器

```rust
// tests/framework/reporting/html.rs

pub struct HtmlReporter {
    template_engine: TemplateEngine,
}

impl HtmlReporter {
    pub fn generate_report(&self, results: &[TestResult]) -> Result<String> {
        let context = ReportContext {
            summary: self.calculate_summary(results),
            test_results: results,
            charts: self.generate_charts(results),
            timestamp: SystemTime::now(),
        };
        
        self.template_engine.render("report.html", &context)
    }
    
    fn generate_charts(&self, results: &[TestResult]) -> Vec<Chart> {
        vec![
            self.create_pass_fail_chart(results),
            self.create_performance_chart(results),
            self.create_coverage_chart(results),
        ]
    }
}
```

### 8.2 指标仪表板

```rust
// tests/framework/reporting/dashboard.rs

pub struct MetricsDashboard {
    metrics: Vec<Metric>,
}

pub struct Metric {
    name: String,
    value: f64,
    unit: String,
    trend: Trend,
    threshold: Option<Threshold>,
}

pub enum Trend {
    Improving,
    Stable,
    Degrading,
}

impl MetricsDashboard {
    pub fn add_metric(&mut self, metric: Metric) {
        self.metrics.push(metric);
    }
    
    pub fn render(&self) -> String {
        // 生成仪表板 HTML
    }
    
    pub fn export_json(&self) -> Result<String> {
        // 导出为 JSON 格式
    }
}
```

### 8.3 趋势分析

```rust
// tests/framework/reporting/trends.rs

pub struct TrendAnalyzer {
    history: Vec<TestRunResult>,
}

impl TrendAnalyzer {
    pub fn analyze_trends(&self) -> TrendReport {
        TrendReport {
            pass_rate_trend: self.analyze_pass_rate(),
            performance_trend: self.analyze_performance(),
            coverage_trend: self.analyze_coverage(),
            regression_detection: self.detect_regressions(),
        }
    }
    
    fn detect_regressions(&self) -> Vec<Regression> {
        // 检测性能或功能退化
    }
}
```

### 8.4 差异可视化

```rust
// tests/framework/reporting/diff_viewer.rs

pub struct DiffViewer {
    highlighter: SyntaxHighlighter,
}

impl DiffViewer {
    pub fn generate_diff_html(&self, native: &str, rust: &str) 
        -> String {
        // 生成并排对比的 HTML
        // 高亮差异部分
        // 提供行号和上下文
    }
    
    pub fn generate_unified_diff(&self, native: &str, rust: &str) 
        -> String {
        // 生成统一格式的 diff
    }
}
```

## 9. 特定命令的测试策略

### 9.1 free 命令测试

```rust
// tests/commands/free_tests.rs

pub struct FreeTestSuite {
    validator: FreeOutputValidator,
}

pub struct FreeOutputValidator {
    memory_tolerance: u64,  // 允许的内存差异（字节）
}

impl FreeOutputValidator {
    pub fn validate(&self, native: &str, rust: &str) -> ValidationResult {
        // 1. 解析输出为结构化数据
        let native_data = self.parse_free_output(native)?;
        let rust_data = self.parse_free_output(rust)?;
        
        // 2. 验证表头
        self.validate_headers(&native_data, &rust_data)?;
        
        // 3. 验证数值（考虑采样时间差）
        self.validate_memory_values(&native_data, &rust_data)?;
        
        // 4. 验证格式（对齐、单位）
        self.validate_formatting(native, rust)?;
        
        Ok(ValidationResult::Pass)
    }
}
```

### 9.2 ps 命令测试

```rust
// tests/commands/ps_tests.rs

pub struct PsTestSuite {
    validator: PsOutputValidator,
}

pub struct PsOutputValidator {
    pid_normalizer: PidNormalizer,
    time_normalizer: TimestampNormalizer,
}

impl PsOutputValidator {
    pub fn validate(&self, native: &str, rust: &str) -> ValidationResult {
        // 1. 标准化动态数据
        let native_normalized = self.normalize(native)?;
        let rust_normalized = self.normalize(rust)?;
        
        // 2. 解析进程列表
        let native_procs = self.parse_ps_output(&native_normalized)?;
        let rust_procs = self.parse_ps_output(&rust_normalized)?;
        
        // 3. 验证进程数量
        self.validate_process_count(&native_procs, &rust_procs)?;
        
        // 4. 验证每个进程的字段
        self.validate_process_fields(&native_procs, &rust_procs)?;
        
        // 5. 验证排序顺序
        self.validate_sort_order(&native_procs, &rust_procs)?;
        
        Ok(ValidationResult::Pass)
    }
}
```

### 9.3 uptime 命令测试

```rust
// tests/commands/uptime_tests.rs

pub struct UptimeTestSuite {
    validator: UptimeOutputValidator,
}

impl UptimeOutputValidator {
    pub fn validate(&self, native: &str, rust: &str) -> ValidationResult {
        // 1. 提取各个组成部分
        let native_parts = self.parse_uptime(native)?;
        let rust_parts = self.parse_uptime(rust)?;
        
        // 2. 验证时间格式
        self.validate_time_format(&native_parts.time, &rust_parts.time)?;
        
        // 3. 验证运行时间（允许秒级差异）
        self.validate_uptime(&native_parts.uptime, &rust_parts.uptime)?;
        
        // 4. 验证用户数
        self.validate_users(&native_parts.users, &rust_parts.users)?;
        
        // 5. 验证负载平均值（允许小数差异）
        self.validate_load_average(&native_parts.load, &rust_parts.load)?;
        
        Ok(ValidationResult::Pass)
    }
}
```

### 9.4 pidof 命令测试

```rust
// tests/commands/pidof_tests.rs

pub struct PidofTestSuite {
    validator: PidofOutputValidator,
}

impl PidofOutputValidator {
    pub fn validate(&self, native: &str, rust: &str) -> ValidationResult {
        // 1. 解析PID列表
        let native_pids = self.parse_pids(native)?;
        let rust_pids = self.parse_pids(rust)?;
        
        // 2. 排序后对比（顺序可能不同）
        let
        // 2. 排序后对比（顺序可能不同）
        let mut native_sorted = native_pids.clone();
        let mut rust_sorted = rust_pids.clone();
        native_sorted.sort();
        rust_sorted.sort();
        
        // 3. 验证PID集合是否相同
        if native_sorted != rust_sorted {
            return Err(ValidationError::PidMismatch {
                native: native_sorted,
                rust: rust_sorted,
            });
        }
        
        Ok(ValidationResult::Pass)
    }
}
```

### 9.5 pwdx 命令测试

```rust
// tests/commands/pwdx_tests.rs

pub struct PwdxTestSuite {
    validator: PwdxOutputValidator,
}

impl PwdxOutputValidator {
    pub fn validate(&self, native: &str, rust: &str) -> ValidationResult {
        // 1. 解析输出（格式：PID: /path/to/cwd）
        let native_entries = self.parse_pwdx_output(native)?;
        let rust_entries = self.parse_pwdx_output(rust)?;
        
        // 2. 验证每个PID的路径
        for (pid, native_path) in &native_entries {
            let rust_path = rust_entries.get(pid)
                .ok_or(ValidationError::MissingPid(*pid))?;
            
            if native_path != rust_path {
                return Err(ValidationError::PathMismatch {
                    pid: *pid,
                    native: native_path.clone(),
                    rust: rust_path.clone(),
                });
            }
        }
        
        Ok(ValidationResult::Pass)
    }
}
```

## 10. 实施计划

### 10.1 第一阶段：基础框架（2周）

**目标**：建立核心测试框架

**任务**：
1. 创建测试框架目录结构
   - `tests/framework/` 核心框架代码
   - `tests/commands/` 命令特定测试
   - `tests/fixtures/` 测试夹具
   - `tests/snapshots/` Golden 快照

2. 实现 TestExecutor 核心类
   - 命令执行器
   - 输出捕获
   - 超时控制

3. 实现基本的 OutputValidator
   - 字节级对比
   - 基本的结构化对比

4. 创建简单的测试报告生成器
   - 文本格式报告
   - 基础 HTML 报告

5. 编写框架使用文档

**交付物**：
- `tests/framework/` 目录结构
- 基础测试执行能力
- 简单的 HTML 报告
- 使用文档

### 10.2 第二阶段：高级验证器（2周）

**目标**：实现精确的输出验证

**任务**：
1. 实现数值验证器
   - 数值提取
   - 精度对比
   - 容差规则

2. 实现格式验证器
   - 空格对齐验证
   - 单位格式验证
   - 颜色代码验证

3. 实现动态数据处理
   - 时间戳标准化
   - PID 标准化
   - 快照时间窗口

4. 为每个命令实现专用验证器
   - [`FreeOutputValidator`](tests/commands/free_tests.rs)
   - [`PsOutputValidator`](tests/commands/ps_tests.rs)
   - [`UptimeOutputValidator`](tests/commands/uptime_tests.rs)
   - [`PidofOutputValidator`](tests/commands/pidof_tests.rs)
   - [`PwdxOutputValidator`](tests/commands/pwdx_tests.rs)

**交付物**：
- 完整的验证器套件
- 命令特定的测试用例
- 验证规则配置文件

### 10.3 第三阶段：测试数据管理（1周）

**目标**：建立测试数据管理系统

**任务**：
1. 实现 Golden Snapshot 系统
   - 快照创建和保存
   - 快照加载和对比
   - 快照版本管理

2. 实现测试夹具系统
   - 进程夹具
   - 内存夹具
   - 文件系统夹具

3. 实现 Mock 数据生成器
   - `/proc` 文件模拟
   - 可重现的随机数据

4. 创建测试数据集
   - 正常场景数据
   - 边界场景数据
   - 异常场景数据

**交付物**：
- 快照管理系统
- 测试夹具库
- Mock 数据生成器
- 初始测试数据集

### 10.4 第四阶段：本地测试优化（1周）

**目标**：优化本地测试执行

**任务**：
1. 实现并行测试执行
   - 线程池管理
   - 测试隔离
   - 结果聚合

2. 实现回归检测
   - 基线对比
   - 性能退化检测
   - 本地告警

3. 优化测试性能
   - 测试优先级排序
   - 智能测试选择
   - 缓存机制

4. 创建本地测试脚本
   - 一键运行所有测试
   - 选择性测试执行
   - 结果汇总

**交付物**：
- 并行测试执行器
- 回归检测工具
- 性能优化报告
- 本地测试脚本

### 10.5 第五阶段：本地报告和可视化（1周）

**目标**：完善本地测试报告系统

**任务**：
1. 实现高级 HTML 报告
   - 交互式图表
   - 差异可视化
   - 详细诊断信息

2. 实现本地指标仪表板
   - 测试结果展示
   - 趋势分析
   - 告警阈值

3. 实现本地趋势分析
   - 历史数据追踪
   - 回归检测
   - 本地存储

4. 创建命令行报告工具
   - 文本格式报告
   - JSON 格式导出
   - 差异高亮显示

**交付物**：
- 完整的 HTML 报告系统
- 本地指标仪表板
- 趋势分析工具
- 命令行报告工具

### 10.6 第六阶段：文档和培训（1周）

**目标**：完善文档和培训材料

**任务**：
1. 编写完整的用户文档
   - 快速开始指南
   - API 参考文档
   - 最佳实践

2. 创建开发者指南
   - 架构说明
   - 扩展指南
   - 贡献指南

3. 准备培训材料
   - 视频教程
   - 示例代码
   - 常见问题解答

4. 进行团队培训
   - 框架使用培训
   - 测试编写培训
   - 问题排查培训

**交付物**：
- 完整的用户文档
- 开发者指南
- 培训材料
- 培训记录

## 11. 目录结构设计

```
Rprocps-ng/
├── tests/
│   ├── framework/                    # 测试框架核心
│   │   ├── mod.rs
│   │   ├── executor.rs              # 测试执行器
│   │   ├── validator.rs             # 输出验证器
│   │   ├── comparator.rs            # 对比器
│   │   ├── normalizer.rs            # 标准化器
│   │   ├── data_manager.rs          # 数据管理器
│   │   ├── runner.rs                # 测试运行器
│   │   ├── parallel.rs              # 并行执行
│   │   ├── config.rs                # 配置管理
│   │   ├── numeric/                 # 数值验证
│   │   │   ├── mod.rs
│   │   │   ├── extractor.rs
│   │   │   ├── comparator.rs
│   │   │   └── rules.rs
│   │   ├── format/                  # 格式验证
│   │   │   ├── mod.rs
│   │   │   ├── whitespace.rs
│   │   │   ├── alignment.rs
│   │   │   ├── units.rs
│   │   │   └── colors.rs
│   │   ├── snapshots/               # 快照管理
│   │   │   ├── mod.rs
│   │   │   ├── manager.rs
│   │   │   ├── storage.rs
│   │   │   └── metadata.rs
│   │   ├── fixtures/                # 测试夹具
│   │   │   ├── mod.rs
│   │   │   ├── process.rs
│   │   │   ├── memory.rs
│   │   │   └── filesystem.rs
│   │   ├── mock/                    # Mock 数据
│   │   │   ├── mod.rs
│   │   │   ├── generator.rs
│   │   │   └── proc_data.rs
│   │   └── reporting/               # 报告系统
│   │       ├── mod.rs
│   │       ├── html.rs
│   │       ├── dashboard.rs
│   │       ├── trends.rs
│   │       ├── diff_viewer.rs
│   │       └── templates/
│   │           ├── report.html
│   │           ├── dashboard.html
│   │           └── diff.html
│   │
│   ├── commands/                     # 命令特定测试
│   │   ├── mod.rs
│   │   ├── free_tests.rs
│   │   ├── ps_tests.rs
│   │   ├── uptime_tests.rs
│   │   ├── pidof_tests.rs
│   │   ├── pwdx_tests.rs
│   │   └── common.rs
│   │
│   ├── integration/                  # 集成测试
│   │   ├── mod.rs
│   │   ├── e2e_tests.rs
│   │   ├── compatibility_tests.rs
│   │   └── regression_tests.rs
│   │
│   ├── data/                         # 测试数据
│   │   ├── snapshots/               # Golden 快照
│   │   │   ├── free/
│   │   │   ├── ps/
│   │   │   ├── uptime/
│   │   │   ├── pidof/
│   │   │   └── pwdx/
│   │   ├── fixtures/                # 测试夹具数据
│   │   │   ├── proc/
│   │   │   └── sys/
│   │   └── mock/                    # Mock 数据
│   │       └── proc_samples/
│   │
│   ├── config/                       # 测试配置
│   │   ├── test_config.toml
│   │   ├── numeric_rules.toml
│   │   ├── format_rules.toml
│   │   └── tolerance_rules.toml
│   │
│   └── bin/                          # 测试工具
│       ├── test_runner.rs           # 测试运行器
│       ├── snapshot_manager.rs      # 快照管理工具
│       ├── report_generator.rs      # 报告生成器
│       └── regression_checker.rs    # 回归检测工具
│
├── scripts/                          # 测试脚本（保留现有）
│   ├── free.sh
│   ├── ps.sh
│   ├── uptime.sh
│   ├── pidof_compare.sh
│   ├── pwdx.sh
│   └── run_all_tests.sh             # 新增：运行所有测试
│
└── docs/                             # 文档
    ├── testing/
    │   ├── TESTING_FRAMEWORK.md     # 本文档
    │   ├── USER_GUIDE.md            # 用户指南
    │   ├── DEVELOPER_GUIDE.md       # 开发者指南
    │   ├── API_REFERENCE.md         # API 参考
    │   └── BEST_PRACTICES.md        # 最佳实践
    └── examples/
        ├── basic_test.rs
        ├── custom_validator.rs
        └── snapshot_test.rs
```

## 12. 配置文件示例

### 12.1 测试配置

```toml
# tests/config/test_config.toml

[general]
fail_fast = false
parallel = true
max_concurrent = 4
timeout_seconds = 30

[snapshots]
base_dir = "tests/data/snapshots"
auto_update = false
version = "4.0.4"

[reporting]
output_dir = "test-results"
format = ["html", "json", "junit"]
include_diffs = true
max_diff_lines = 100

[execution]
retry_count = 3
retry_delay_ms = 100
capture_stdout = true
capture_stderr = true

[filtering]
include_tags = []
exclude_tags = ["slow", "flaky"]
```

### 12.2 数值规则配置

```toml
# tests/config/numeric_rules.toml

[free.memory]
absolute_tolerance = 1024.0  # 1KB
relative_tolerance = 0.001   # 0.1%
allow_rounding_diff = true

[free.percentage]
absolute_tolerance = 0.1
allow_rounding_diff = true

[ps.cpu]
absolute_tolerance = 0.1
allow_rounding_diff = true

[ps.memory]
absolute_tolerance = 4096.0  # 4KB
allow_rounding_diff = true

[uptime.load_average]
absolute_tolerance = 0.01
allow_rounding_diff = true
```

### 12.3 格式规则配置

```toml
# tests/config/format_rules.toml

[whitespace]
check_trailing = true
check_alignment = true
check_tabs = true

[alignment]
column_alignment = "strict"  # strict, relaxed, ignore
header_alignment = "strict"

[units]
case_sensitive = true
space_before_unit = false
binary_units = ["Ki", "Mi", "Gi", "Ti"]
decimal_units = ["K", "M", "G", "T"]

[colors]
check_ansi_codes = true
strip_for_comparison = false
```

## 13. 使用示例

### 13.1 基本使用

```rust
use testing_framework::*;

#[test]
fn test_free_basic() {
    let executor = TestExecutor::new()
        .native_binary("/usr/bin/free")
        .rust_binary("./target/debug/free");
    
    let test_case = TestCase::new("free -h")
        .command("free -h")
        .validator(FreeOutputValidator::default());
    
    let result = executor.run_test(&test_case).unwrap();
    assert!(result.passed());
}
```

### 13.2 使用快照

```rust
#[test]
fn test_ps_with_snapshot() {
    let snapshot_mgr = SnapshotManager::new("tests/data/snapshots");
    
    // 创建快照（首次运行）
    if !snapshot_mgr.exists("ps_aux") {
        snapshot_mgr.create_snapshot("ps_aux", "ps aux").unwrap();
    }
    
    // 对比快照
    let output = execute_command("./target/debug/ps aux").unwrap();
    let result = snapshot_mgr.compare("ps_aux", &output).unwrap();
    
    assert!(result.passed());
}
```

### 13.3 自定义验证器

```rust
struct CustomValidator {
    // 自定义验证逻辑
}

impl OutputValidator for CustomValidator {
    fn validate(&self, native: &str, rust: &str) -> ValidationResult {
        // 实现自定义验证逻辑
        if self.custom_check(native, rust) {
            ValidationResult::Pass
        } else {
            ValidationResult::Fail {
                reason: "Custom validation failed".to_string(),
            }
        }
    }
}
```

### 13.4 批量测试

```rust
#[test]
fn test_free_all_options() {
    let test_suite = TestSuite::new("free")
        .add_test(TestCase::new("free"))
        .add_test(TestCase::new("free -h"))
        .add_test(TestCase::new("free -m"))
        .add_test(TestCase::new("free -g"))
        .add_test(TestCase::new("free -t"))
        .add_test(TestCase::new("free -w"))
        .add_test(TestCase::new("free -l"));
    
    let runner = TestRunner::new();
    let results = runner.run_suite(&test_suite).unwrap();
    
    assert_eq!(results.passed_count(), results.total_count());
}
```

## 14. 性能考虑

### 14.1 测试执行优化

1. **并行执行**：独立测试并行运行
2. **智能调度**：快速测试优先执行
3. **增量测试**：只运行受影响的测试
4. **缓存机制**：缓存不变的测试结果

### 14.2 资源管理

1. **进程隔离**：每个测试独立进程
2. **超时控制**：防止测试挂起
3. **资源清理**：及时清理测试资源
4. **内存限制**：控制测试内存使用

## 15. 维护和扩展

### 15.1 添加新命令测试

1. 在 [`tests/commands/`](tests/commands/) 创建新文件
2. 实现命令特定的验证器
3. 添加测试用例
4. 更新文档

### 15.2 添加新验证规则

1. 在配置文件中定义规则
2. 实现规则验证逻辑
3. 添加单元测试
4. 更新文档

### 15.3 更新快照

```bash
# 更新所有快照
cargo test -- --update-snapshots

# 更新特定命令的快照
cargo test free -- --update-snapshots

# 查看快照差异
cargo test -- --show-snapshot-diffs
```

## 16. 故障排查

### 16.1 常见问题

**问题：测试不稳定，时而通过时而失败**
- 原因：动态数据变化
- 解决：使用时间窗口捕获或标准化动态数据

**问题：数值对比失败**
- 原因：精度或舍入差异
- 解决：调整容差规则

**问题：格式对比失败**
- 原因：空格或对齐差异
- 解决：检查格式验证规则

### 16.2 调试技巧

```rust
// 启用详细日志
RUST_LOG=debug cargo test

// 保存失败的输出
cargo test -- --save-failed-outputs

// 生成详细报告
cargo test -- --report-level verbose
```

## 17. 总结

本测试验证框架提供了：

1. **多层次验证**：从字节级到语义级的全面对比
2. **精确数值验证**：考虑容差和舍入的数值对比
3. **格式细节验证**：空格、对齐、单位、颜色的精确验证
4. **动态数据处理**：时间戳、PID等动态数据的标准化
5. **测试数据管理**：快照、夹具、Mock数据的系统化管理
6. **本地测试流程**：并行执行和本地报告生成
7. **可视化报告**：HTML报告、本地仪表板、趋势分析

通过这个框架，可以在本地环境中确保 Rust 重构的 procps-ng 工具与原生实现完全一致，包括输出内容、数值格式、边界情况等各个方面。

## 18. 参考资源

- [Rust 测试文档](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [procps-ng 源码](https://gitlab.com/procps-ng/procps)
- [Golden Testing 最佳实践](https://ro-che.info/articles/2017-12-04-golden-tests)
- [Property-based Testing](https://github.com/BurntSushi/quickcheck)

---

**文档版本**: 1.0  
**最后更新**: 2025-11-26  
**作者**: Kilo Code  
**状态**: 设计完成，待实施