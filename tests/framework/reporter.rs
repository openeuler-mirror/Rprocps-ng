//! 测试报告生成器
//!
//! 生成各种格式的测试报告

use crate::framework::{TestResult, TestSuiteResult};
use std::fmt::Write;

/// 报告格式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportFormat {
    /// 文本格式
    Text,
    /// HTML 格式
    Html,
    /// JSON 格式
    Json,
}

/// 测试报告生成器
pub struct TestReporter {
    format: ReportFormat,
}

impl TestReporter {
    pub fn new(format: ReportFormat) -> Self {
        Self { format }
    }

    pub fn text() -> Self {
        Self::new(ReportFormat::Text)
    }

    pub fn html() -> Self {
        Self::new(ReportFormat::Html)
    }

    pub fn json() -> Self {
        Self::new(ReportFormat::Json)
    }

    /// 生成测试结果报告
    pub fn generate_report(&self, result: &TestResult) -> String {
        match self.format {
            ReportFormat::Text => self.generate_text_report(result),
            ReportFormat::Html => self.generate_html_report(result),
            ReportFormat::Json => self.generate_json_report(result),
        }
    }

    /// 生成测试套件报告
    pub fn generate_suite_report(&self, suite: &TestSuiteResult) -> String {
        match self.format {
            ReportFormat::Text => self.generate_text_suite_report(suite),
            ReportFormat::Html => self.generate_html_suite_report(suite),
            ReportFormat::Json => self.generate_json_suite_report(suite),
        }
    }

    // ========== 文本格式报告 ==========

    fn generate_text_report(&self, result: &TestResult) -> String {
        let mut report = String::new();

        writeln!(report, "Test: {}", result.test_name).unwrap();
        writeln!(report, "ID: {}", result.test_id).unwrap();
        writeln!(
            report,
            "Status: {}",
            if result.passed {
                "✓ PASSED"
            } else {
                "✗ FAILED"
            }
        )
        .unwrap();
        writeln!(report, "Duration: {}ms", result.duration_ms).unwrap();
        writeln!(report, "Comparison: {}", result.comparison).unwrap();

        if let Some(error) = &result.error {
            writeln!(report, "Error: {error}").unwrap();
        }

        if !result.passed {
            writeln!(report, "\n--- Native Output ---").unwrap();
            writeln!(report, "{}", result.native_output).unwrap();
            writeln!(report, "\n--- Rust Output ---").unwrap();
            writeln!(report, "{}", result.rust_output).unwrap();
        }

        report
    }

    fn generate_text_suite_report(&self, suite: &TestSuiteResult) -> String {
        let mut report = String::new();

        writeln!(report, "========================================").unwrap();
        writeln!(report, "Test Suite: {}", suite.suite_name).unwrap();
        writeln!(report, "========================================").unwrap();
        writeln!(report).unwrap();

        writeln!(report, "Summary:").unwrap();
        writeln!(report, "  Total:  {}", suite.total_count()).unwrap();
        writeln!(
            report,
            "  Passed: {} ({}%)",
            suite.passed_count(),
            (suite.pass_rate() * 100.0) as u32
        )
        .unwrap();
        writeln!(report, "  Failed: {}", suite.failed_count()).unwrap();
        writeln!(report, "  Duration: {}ms", suite.total_duration_ms).unwrap();
        writeln!(report).unwrap();

        if suite.has_failures() {
            writeln!(report, "Failed Tests:").unwrap();
            for result in &suite.results {
                if result.failed() {
                    writeln!(
                        report,
                        "  ✗ {} ({}ms)",
                        result.test_name, result.duration_ms
                    )
                    .unwrap();
                    writeln!(report, "    {}", result.comparison).unwrap();
                }
            }
            writeln!(report).unwrap();
        }

        writeln!(report, "All Tests:").unwrap();
        for result in &suite.results {
            let status = if result.passed { "✓" } else { "✗" };
            writeln!(
                report,
                "  {} {} ({}ms)",
                status, result.test_name, result.duration_ms
            )
            .unwrap();
        }

        report
    }

    // ========== HTML 格式报告 ==========

    fn generate_html_report(&self, result: &TestResult) -> String {
        let status_class = if result.passed { "passed" } else { "failed" };
        let status_text = if result.passed { "PASSED" } else { "FAILED" };

        format!(
            r#"
<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <title>Test Report: {}</title>
    <style>
        body {{ font-family: Arial, sans-serif; margin: 20px; }}
        .test-result {{ border: 1px solid #ddd; padding: 15px; margin: 10px 0; }}
        .passed {{ border-left: 5px solid #4CAF50; }}
        .failed {{ border-left: 5px solid #f44336; }}
        .status {{ font-weight: bold; font-size: 1.2em; }}
        .status.passed {{ color: #4CAF50; }}
        .status.failed {{ color: #f44336; }}
        .output {{ background: #f5f5f5; padding: 10px; margin: 10px 0; overflow-x: auto; }}
        pre {{ margin: 0; white-space: pre-wrap; }}
    </style>
</head>
<body>
    <h1>Test Report</h1>
    <div class="test-result {}">
        <h2>{}</h2>
        <p><strong>ID:</strong> {}</p>
        <p class="status {}"><strong>Status:</strong> {}</p>
        <p><strong>Duration:</strong> {}ms</p>
        <p><strong>Comparison:</strong> {}</p>
        {}
        {}
    </div>
</body>
</html>
"#,
            result.test_name,
            status_class,
            result.test_name,
            result.test_id,
            status_class,
            status_text,
            result.duration_ms,
            result.comparison,
            if let Some(error) = &result.error {
                format!("<p><strong>Error:</strong> {error}</p>")
            } else {
                String::new()
            },
            if !result.passed {
                format!(
                    r#"
        <h3>Native Output</h3>
        <div class="output"><pre>{}</pre></div>
        <h3>Rust Output</h3>
        <div class="output"><pre>{}</pre></div>
"#,
                    result.native_output, result.rust_output
                )
            } else {
                String::new()
            }
        )
    }

    fn generate_html_suite_report(&self, suite: &TestSuiteResult) -> String {
        let mut tests_html = String::new();

        for result in &suite.results {
            let status_class = if result.passed { "passed" } else { "failed" };
            let status_symbol = if result.passed { "✓" } else { "✗" };

            write!(
                tests_html,
                r#"
        <tr class="{}">
            <td>{}</td>
            <td>{}</td>
            <td>{}ms</td>
            <td>{}</td>
        </tr>
"#,
                status_class,
                status_symbol,
                result.test_name,
                result.duration_ms,
                result.comparison
            )
            .unwrap();
        }

        format!(
            r#"
<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <title>Test Suite Report: {}</title>
    <style>
        body {{ font-family: Arial, sans-serif; margin: 20px; }}
        .summary {{ background: #f5f5f5; padding: 15px; margin: 20px 0; }}
        .summary-item {{ margin: 5px 0; }}
        table {{ width: 100%; border-collapse: collapse; margin: 20px 0; }}
        th, td {{ padding: 10px; text-align: left; border-bottom: 1px solid #ddd; }}
        th {{ background: #4CAF50; color: white; }}
        tr.passed {{ background: #f1f8f4; }}
        tr.failed {{ background: #fef1f1; }}
        .passed-count {{ color: #4CAF50; font-weight: bold; }}
        .failed-count {{ color: #f44336; font-weight: bold; }}
    </style>
</head>
<body>
    <h1>Test Suite Report: {}</h1>
    
    <div class="summary">
        <h2>Summary</h2>
        <div class="summary-item"><strong>Total Tests:</strong> {}</div>
        <div class="summary-item"><strong>Passed:</strong> <span class="passed-count">{}</span> ({}%)</div>
        <div class="summary-item"><strong>Failed:</strong> <span class="failed-count">{}</span></div>
        <div class="summary-item"><strong>Duration:</strong> {}ms</div>
    </div>
    
    <h2>Test Results</h2>
    <table>
        <thead>
            <tr>
                <th>Status</th>
                <th>Test Name</th>
                <th>Duration</th>
                <th>Result</th>
            </tr>
        </thead>
        <tbody>
{}
        </tbody>
    </table>
</body>
</html>
"#,
            suite.suite_name,
            suite.suite_name,
            suite.total_count(),
            suite.passed_count(),
            (suite.pass_rate() * 100.0) as u32,
            suite.failed_count(),
            suite.total_duration_ms,
            tests_html
        )
    }

    // ========== JSON 格式报告 ==========

    fn generate_json_report(&self, result: &TestResult) -> String {
        format!(
            r#"{{
  "test_id": "{}",
  "test_name": "{}",
  "passed": {},
  "duration_ms": {},
  "native_output": {},
  "rust_output": {},
  "error": {}
}}"#,
            result.test_id,
            result.test_name,
            result.passed,
            result.duration_ms,
            serde_json::to_string(&result.native_output).unwrap_or_else(|_| "null".to_string()),
            serde_json::to_string(&result.rust_output).unwrap_or_else(|_| "null".to_string()),
            result
                .error
                .as_ref()
                .map(|e| serde_json::to_string(e).unwrap_or_else(|_| "null".to_string()))
                .unwrap_or_else(|| "null".to_string())
        )
    }

    fn generate_json_suite_report(&self, suite: &TestSuiteResult) -> String {
        let mut tests_json = String::new();

        for (i, result) in suite.results.iter().enumerate() {
            if i > 0 {
                tests_json.push_str(",\n    ");
            }
            write!(
                tests_json,
                r#"{{
      "test_id": "{}",
      "test_name": "{}",
      "passed": {},
      "duration_ms": {}
    }}"#,
                result.test_id, result.test_name, result.passed, result.duration_ms
            )
            .unwrap();
        }

        format!(
            r#"{{
  "suite_name": "{}",
  "total_count": {},
  "passed_count": {},
  "failed_count": {},
  "pass_rate": {},
  "total_duration_ms": {},
  "tests": [
    {}
  ]
}}"#,
            suite.suite_name,
            suite.total_count(),
            suite.passed_count(),
            suite.failed_count(),
            suite.pass_rate(),
            suite.total_duration_ms,
            tests_json
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::framework::ComparisonResult;

    fn create_test_result() -> TestResult {
        TestResult {
            test_id: "test_1".to_string(),
            test_name: "Test 1".to_string(),
            passed: true,
            duration_ms: 100,
            native_output: "output".to_string(),
            rust_output: "output".to_string(),
            comparison: ComparisonResult::Identical,
            error: None,
        }
    }

    #[test]
    fn test_text_report_generation() {
        let reporter = TestReporter::text();
        let result = create_test_result();
        let report = reporter.generate_report(&result);

        assert!(report.contains("Test: Test 1"));
        assert!(report.contains("✓ PASSED"));
    }

    #[test]
    fn test_html_report_generation() {
        let reporter = TestReporter::html();
        let result = create_test_result();
        let report = reporter.generate_report(&result);

        assert!(report.contains("<!DOCTYPE html>"));
        assert!(report.contains("Test 1"));
    }

    #[test]
    fn test_json_report_generation() {
        let reporter = TestReporter::json();
        let result = create_test_result();
        let report = reporter.generate_report(&result);

        assert!(report.contains("\"test_id\": \"test_1\""));
        assert!(report.contains("\"passed\": true"));
    }
}
