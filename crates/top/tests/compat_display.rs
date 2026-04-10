//! top 显示模式兼容性测试
//!
//! 测试各种显示模式切换。
//! 使用 compare_exit_code() 因为输出包含动态进程数据。

use compat_test::Comparator;

/// 测试显示完整命令行 `-c`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持 -c 参数显示完整命令行而非进程名
///
/// **Validates: Requirements 5.1**
#[test]
fn test_display_cmdline() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_display_cmdline", &["-b", "-n", "1", "-c"]);
}

/// 测试显示线程 `-H`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持 -H 参数显示所有线程
///
/// **Validates: Requirements 5.2**
#[test]
fn test_display_threads() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_display_threads", &["-b", "-n", "1", "-H"]);
}

/// 测试隐藏空闲进程 `-i`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持 -i 参数隐藏空闲进程
///
/// **Validates: Requirements 5.3**
#[test]
fn test_display_idle_toggle() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_display_idle_toggle", &["-b", "-n", "1", "-i"]);
}

/// 测试显示累计时间 `-S`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持 -S 参数显示累计 CPU 时间
///
/// **Validates: Requirements 5.4**
#[test]
fn test_display_accum_time() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_display_accum_time", &["-b", "-n", "1", "-S"]);
}

/// 测试单 CPU 显示 `-1`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持 -1 参数显示单个 CPU 统计
///
/// **Validates: Requirements 5.5**
#[test]
fn test_display_single_cpu() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_display_single_cpu", &["-b", "-n", "1", "-1"]);
}

/// 测试安全模式 `-s`
///
/// 验证：
/// - 命令成功执行（退出码 0）
/// - 支持 -s 参数启用安全模式（禁用交互命令）
///
/// **Validates: Requirements 11.1**
#[test]
fn test_display_secure_mode() {
    let mut comparator = Comparator::new("top");
    comparator.compare_exit_code("test_display_secure_mode", &["-b", "-n", "1", "-s"]);
}
