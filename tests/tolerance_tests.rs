//! 容差验证测试
//!
//! 测试使用 ToleranceValidator 处理动态数据
//!
//! 注意：free 命令的容差测试已移至 tests/commands/free.rs
//! 本文件保留用于其他命令的容差测试

mod commands;
mod framework;

// Free 命令的容差测试现在在 commands::free 模块中
// 这里只保留一个重新导出的测试作为向后兼容

#[test]
#[ignore]
fn test_free_with_tolerance() {
    // 重新导出 commands::free 中的容差测试
    // 实际测试逻辑在 tests/commands/free.rs 中
    println!("Note: Free tolerance tests have been moved to tests/commands/free.rs");
    println!("Please run: cargo test --test commands::free::tolerance_tests");
}
