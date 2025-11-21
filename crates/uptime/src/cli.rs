use clap::Parser;

#[derive(Clone, Debug, Parser)]
#[command(name = "uptime", disable_help_flag = true, disable_version_flag = true)]
pub struct Cli {
    /// Display this help and exit
    #[arg(short = 'h', long = "help")]
    pub help: bool,

    /// Show container uptime
    #[arg(short = 'c', long = "container")]
    pub container: bool,

    /// Show uptime in pretty format
    #[arg(short = 'p', long = "pretty")]
    pub pretty: bool,

    /// Show uptime values in raw format
    #[arg(short = 'r', long = "raw")]
    pub raw: bool,

    /// System up since
    #[arg(short = 's', long = "since")]
    pub since: bool,

    /// Output version information and exit
    #[arg(short = 'V', long = "version")]
    pub version: bool,
}

/// 验证参数是否有效
fn validate_args() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    
    // 跳过程序名
    for arg in args.iter().skip(1) {
        if arg.is_empty() {
            return Err("Empty argument".to_string());
        }
        
        // 检查长选项
        if let Some(long_opt) = arg.strip_prefix("--") {
            if !matches!(
                long_opt,
                "help" | "version" | "container" | "pretty" | "raw" | "since"
            ) {
                return Err(format!("unrecognized option '{}'", arg));
            }
        }
        // 检查短选项
        else if let Some(short_opts) = arg.strip_prefix('-') {
            if short_opts.is_empty() {
                return Err("Invalid option '-'".to_string());
            }
            
            for ch in short_opts.chars() {
                if !matches!(ch, 'h' | 'V' | 'c' | 'p' | 'r' | 's') {
                    return Err(format!("invalid option -- '{}'", ch));
                }
            }
        }
        // 不允许位置参数
        else {
            return Err(format!("unexpected argument: {}", arg));
        }
    }
    
    Ok(())
}

/// 解析命令行参数
pub fn parse() -> Cli {
    // 先验证参数
    if let Err(err) = validate_args() {
        if err.starts_with("invalid option -- ") {
            println!("uptime: {}", err);
        }
        print_help();
        std::process::exit(1);
    }
    
    Cli::parse()
}

/// 打印帮助信息
pub fn print_help() {
    println!();
    println!("Usage:");
    println!(" uptime [options]");
    println!();
    println!("Options:");
    println!(" -c, --container show container uptime");
    println!(" -p, --pretty   show uptime in pretty format");
    println!(" -r, --raw      show uptime values in raw format");
    println!(" -s, --since    system up since");
    println!();
    println!(" -h, --help     display this help and exit");
    println!(" -V, --version  output version information and exit");
    println!();
    println!("For more details see uptime(1).");
}

/// 打印版本信息
pub fn print_version() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_validate_valid_args() {
        // 这个测试需要模拟命令行参数，实际使用中会比较复杂
        // 这里只是示例结构
    }
}
