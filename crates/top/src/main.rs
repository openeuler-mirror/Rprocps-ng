//! top 命令入口点

use std::process::ExitCode;

use top::{cli, Config, Runner, SortKey};

fn main() -> ExitCode {
    let cli = cli::parse();

    // 处理 -O 选项：列出所有字段名并退出
    if cli.list_fields {
        for field in SortKey::all_field_names() {
            println!("{}", field);
        }
        return ExitCode::SUCCESS;
    }

    // 构建配置
    let config = match Config::from_cli(&cli) {
        Ok(config) => config,
        Err(e) => {
            eprintln!("top: {}", e);
            return ExitCode::from(e.exit_code() as u8);
        }
    };

    // 创建并运行 Runner
    let mut runner = Runner::new(config);
    let exit_code = runner.run();

    ExitCode::from(exit_code as u8)
}
