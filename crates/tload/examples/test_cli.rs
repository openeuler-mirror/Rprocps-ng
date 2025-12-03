use tload::cli::ArgParser;

fn main() {
    println!("=== 测试 tload CLI 解析器 ===\n");

    // 测试基本解析
    println!("1. 测试基本选项解析:");
    let args = vec![
        "tload".to_string(),
        "-d".to_string(),
        "1.5".to_string(),
        "-s".to_string(),
        "10".to_string(),
    ];
    let mut parser = ArgParser::new(args);
    match parser.parse() {
        Ok(config) => {
            println!("   ✓ 解析成功:");
            println!("     delay: {}", config.delay);
            println!("     scale: {:?}", config.scale);
            println!("     tty: {:?}", config.tty);
        }
        Err(e) => println!("   ✗ 解析失败: {}", e),
    }

    // 测试帮助
    println!("\n2. 测试帮助选项:");
    let args = vec!["tload".to_string(), "-h".to_string()];
    let mut parser = ArgParser::new(args);
    match parser.parse() {
        Ok(_) => println!("   ✗ 应该返回帮助错误"),
        Err(e) if e == "help" => println!("   ✓ 帮助选项正确"),
        Err(e) => println!("   ✗ 错误的错误: {}", e),
    }

    // 测试版本
    println!("\n3. 测试版本选项:");
    let args = vec!["tload".to_string(), "--version".to_string()];
    let mut parser = ArgParser::new(args);
    match parser.parse() {
        Ok(_) => println!("   ✗ 应该返回版本错误"),
        Err(e) if e == "version" => println!("   ✓ 版本选项正确"),
        Err(e) => println!("   ✗ 错误的错误: {}", e),
    }

    // 测试 TTY 参数
    println!("\n4. 测试 TTY 参数:");
    let args = vec![
        "tload".to_string(),
        "-d".to_string(),
        "2.0".to_string(),
        "/dev/tty1".to_string(),
    ];
    let mut parser = ArgParser::new(args);
    match parser.parse() {
        Ok(config) => {
            println!("   ✓ TTY 解析成功:");
            println!("     tty: {:?}", config.tty);
        }
        Err(e) => println!("   ✗ TTY 解析失败: {}", e),
    }

    // 测试长选项
    println!("\n5. 测试长选项:");
    let args = vec![
        "tload".to_string(),
        "--delay=0.5".to_string(),
        "--scale=5".to_string(),
    ];
    let mut parser = ArgParser::new(args);
    match parser.parse() {
        Ok(config) => {
            println!("   ✓ 长选项解析成功:");
            println!("     delay: {}", config.delay);
            println!("     scale: {:?}", config.scale);
        }
        Err(e) => println!("   ✗ 长选项解析失败: {}", e),
    }

    // 测试无效延迟
    println!("\n6. 测试无效延迟:");
    let args = vec![
        "tload".to_string(),
        "-d".to_string(),
        "0".to_string(),
    ];
    let mut parser = ArgParser::new(args);
    match parser.parse() {
        Ok(_) => println!("   ✗ 应该拒绝零延迟"),
        Err(e) => println!("   ✓ 正确拒绝: {}", e),
    }

    println!("\n=== 测试完成 ===");
}