//! free 组合选项兼容性测试
//!
//! 测试多个选项组合使用时的退出码、标准输出和标准错误
//!
//! **Property 1: 退出码一致性**
//! **Property 2: 标准输出一致性**
//! **Property 3: 标准错误一致性**
//! **Validates: Requirements 23**

use compat_test::tools::free::run_free_compat_test_with_log;
use compat_test::CompareMode;

/// 测试 -m -w 组合选项的完整兼容性
/// MiB 单位 + 宽输出
#[test]
fn test_mebi_wide() {
    run_free_compat_test_with_log(
        "free_combined",
        "test_mebi_wide",
        &["-m", "-w"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -m -t 组合选项的完整兼容性
/// MiB 单位 + 总计行
#[test]
fn test_mebi_total() {
    run_free_compat_test_with_log(
        "free_combined",
        "test_mebi_total",
        &["-m", "-t"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -m -w -t 组合选项的完整兼容性
/// MiB 单位 + 宽输出 + 总计行
#[test]
fn test_mebi_wide_total() {
    run_free_compat_test_with_log(
        "free_combined",
        "test_mebi_wide_total",
        &["-m", "-w", "-t"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -h -w 组合选项的完整兼容性
/// 人类可读格式 + 宽输出
#[test]
fn test_human_wide() {
    run_free_compat_test_with_log(
        "free_combined",
        "test_human_wide",
        &["-h", "-w"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 --si -h 组合选项的完整兼容性
/// SI 单位 + 人类可读格式
#[test]
fn test_si_human() {
    run_free_compat_test_with_log(
        "free_combined",
        "test_si_human",
        &["--si", "-h"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -l -v 组合选项的完整兼容性
/// Low/High 内存 + 提交内存
/// 注意：Committed_AS 值是动态变化的，使用过滤对比模式
#[test]
fn test_lohi_committed() {
    run_free_compat_test_with_log(
        "free_combined",
        "test_lohi_committed",
        &["-l", "-v"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -l -v -t 组合选项的完整兼容性
/// Low/High 内存 + 提交内存 + 总计行
/// 注意：Committed_AS 值是动态变化的，使用过滤对比模式
#[test]
fn test_lohi_committed_total() {
    run_free_compat_test_with_log(
        "free_combined",
        "test_lohi_committed_total",
        &["-l", "-v", "-t"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -g -w -t -l 组合选项的完整兼容性
/// GiB 单位 + 宽输出 + 总计行 + Low/High 内存
#[test]
fn test_gibi_wide_total_lohi() {
    run_free_compat_test_with_log(
        "free_combined",
        "test_gibi_wide_total_lohi",
        &["-g", "-w", "-t", "-l"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -h -w -t -l -v 组合选项的完整兼容性
/// 人类可读格式 + 宽输出 + 总计行 + Low/High 内存 + 提交内存
/// 注意：Committed_AS 值是动态变化的，使用过滤对比模式
#[test]
fn test_human_wide_total_lohi_committed() {
    run_free_compat_test_with_log(
        "free_combined",
        "test_human_wide_total_lohi_committed",
        &["-h", "-w", "-t", "-l", "-v"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutFiltered,
            CompareMode::StderrExact,
        ],
    );
}

/// 测试 -L -m 组合选项的完整兼容性
/// 单行输出 + MiB 单位
#[test]
fn test_line_mebi() {
    run_free_compat_test_with_log(
        "free_combined",
        "test_line_mebi",
        &["-L", "-m"],
        &[
            CompareMode::ExitCode,
            CompareMode::StdoutExact,
            CompareMode::StderrExact,
        ],
    );
}
