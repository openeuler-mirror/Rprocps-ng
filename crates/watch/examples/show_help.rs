// 示例程序：显示帮助和版本信息

fn main() {
    println!("=== HELP OUTPUT ===\n");
    watch::cli::print_help();
    
    println!("\n\n=== VERSION OUTPUT ===\n");
    watch::cli::print_version();
}