//! PS 命令主程序

use ps::{cli, config, app};

fn main() {
    // 解析命令行参数
    let raw_args = cli::RawArgs::from_env();
    let parsed_args = match cli::parse(raw_args) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    };
    
    // 处理特殊命令
    if let Some(special) = parsed_args.special {
        handle_special_command(special);
        return;
    }
    
    // 验证参数
    if let Err(e) = cli::validate(&parsed_args) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
    
    // 构建配置
    let config = match config::build(parsed_args) {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    };
    
    // 运行应用
    let ps_app = app::PsApp::new(config);
    if let Err(e) = ps_app.run() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

fn handle_special_command(cmd: cli::SpecialCommand) {
    match cmd {
        cli::SpecialCommand::Help(section) => {
            cli::print_help(section.as_deref());
        }
        cli::SpecialCommand::Version => {
            cli::print_version();
        }
        cli::SpecialCommand::ShowFormatSpecifiers => {
            cli::print_format_specifiers();
        }
    }
}
