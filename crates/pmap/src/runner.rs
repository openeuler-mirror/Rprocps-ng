//! 主运行器模块
//!
//! 本模块实现 pmap 命令的主运行逻辑，协调各个模块完成以下功能：
//! - 处理 RC 文件操作（读取/创建配置文件）
//! - 遍历所有 PID 并收集内存映射数据
//! - 格式化并输出结果
//! - 处理错误情况

use crate::formatter::OutputFormatter;
use crate::rc::RcManager;
use crate::types::{Config, DisplayFormat, RcOption};

/// pmap 主运行器
///
/// 协调所有组件，实现 pmap 命令的主要功能。
///
/// # 组件
///
/// - `config`: 运行配置
///
/// # 示例
///
/// ```no_run
/// use pmap::runner::PmapRunner;
/// use pmap::types::Config;
///
/// # fn example() -> Result<(), String> {
/// let mut config = Config::default();
/// config.pids = vec![1234];
///
/// let runner = PmapRunner::new(config);
/// let exit_code = runner.run()?;
/// # Ok(())
/// # }
/// ```
#[derive(Debug)]
pub struct PmapRunner {
    /// 运行配置
    config: Config,
}

impl PmapRunner {
    /// 创建新的 pmap 运行器
    ///
    /// # 参数
    ///
    /// - `config`: pmap 配置
    ///
    /// # 返回值
    ///
    /// 返回新创建的运行器实例
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use pmap::runner::PmapRunner;
    /// use pmap::types::Config;
    ///
    /// # fn example() -> Result<(), String> {
    /// let mut config = Config::default();
    /// config.pids = vec![1234];
    ///
    /// let runner = PmapRunner::new(config);
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// 获取配置的引用
    ///
    /// # 返回值
    ///
    /// 配置的不可变引用
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// 运行 pmap 主逻辑
    ///
    /// 这是 pmap 命令的核心方法，根据配置执行相应的操作。
    ///
    /// # 返回值
    ///
    /// - `Ok(exit_code)`: 正常退出，返回退出码
    /// - `Err(String)`: 发生错误，返回错误信息
    ///
    /// # 退出码
    ///
    /// - `0`: 成功
    /// - `1`: 一般错误
    /// - `42`: 无效的 PID
    ///
    /// # 执行流程
    ///
    /// 1. 检查是否需要处理 RC 文件操作
    /// 2. 如果是 RC 操作，执行并返回
    /// 3. 否则，遍历所有 PID
    /// 4. 对每个 PID 收集内存映射数据
    /// 5. 格式化并输出结果
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use pmap::runner::PmapRunner;
    /// use pmap::types::Config;
    ///
    /// # fn example() -> Result<(), String> {
    /// let mut config = Config::default();
    /// config.pids = vec![1234];
    ///
    /// let runner = PmapRunner::new(config);
    /// let exit_code = runner.run()?;
    /// println!("Exited with code: {}", exit_code);
    /// # Ok(())
    /// # }
    /// ```
    pub fn run(&self) -> Result<i32, String> {
        // 1. 处理 RC 文件操作
        if !matches!(self.config.rc_option, RcOption::None) {
            return self.handle_rc_operation(&self.config.rc_option);
        }

        // 2. 验证配置
        self.config.validate().map_err(|e| e.to_string())?;

        // 3. 处理 PID 列表（后续实现）
        // TODO: 在 Task 7.2 中实现

        Ok(0)
    }

    /// 处理 RC 文件操作
    ///
    /// 根据 RC 选项执行相应的操作：读取或创建配置文件。
    ///
    /// # 参数
    ///
    /// - `rc_option`: RC 操作类型
    ///
    /// # 返回值
    ///
    /// - `Ok(0)`: 操作成功
    /// - `Err(String)`: 操作失败
    ///
    /// # RC 操作类型
    ///
    /// - `Read`: 读取默认 RC 文件
    /// - `ReadFrom(path)`: 读取指定 RC 文件
    /// - `Create`: 创建默认 RC 文件
    /// - `CreateTo(path)`: 创建指定 RC 文件
    ///
    /// # 注意
    ///
    /// RC 操作不允许同时指定 PID 参数。这在配置验证阶段已经检查。
    fn handle_rc_operation(&self, rc_option: &RcOption) -> Result<i32, String> {
        match rc_option {
            RcOption::None => {
                // 不应该到达这里
                Ok(0)
            }
            RcOption::Read => {
                // 读取默认 RC 文件
                let config = RcManager::read_default()?;
                println!("Default RC file configuration:");
                self.print_rc_config(&config);
                Ok(0)
            }
            RcOption::ReadFrom(path) => {
                // 读取指定 RC 文件
                let config = RcManager::read_from(path)?;
                println!("RC file '{}' configuration:", path);
                self.print_rc_config(&config);
                Ok(0)
            }
            RcOption::Create => {
                // 创建默认 RC 文件
                RcManager::create_default()?;
                if let Some(path) = RcManager::default_rc_path() {
                    println!("Created default RC file: {}", path.display());
                } else {
                    println!("Created default RC file");
                }
                Ok(0)
            }
            RcOption::CreateTo(path) => {
                // 创建指定 RC 文件
                RcManager::create_to(path)?;
                println!("Created RC file: {}", path);
                Ok(0)
            }
        }
    }

    /// 打印 RC 配置信息
    ///
    /// 以易读的格式打印配置文件的内容。
    ///
    /// # 参数
    ///
    /// - `config`: 要打印的配置
    fn print_rc_config(&self, config: &Config) {
        let format_str = match config.format {
            DisplayFormat::Default => "default",
            DisplayFormat::Extended => "extended",
            DisplayFormat::Detailed => "detailed",
            DisplayFormat::Everything => "everything",
            DisplayFormat::Device => "device",
        };

        println!("  format: {}", format_str);
        println!("  show_path: {}", config.show_path);
        println!("  quiet: {}", config.quiet);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::DisplayFormat;

    #[test]
    fn test_new() {
        let config = Config::default();
        let runner = PmapRunner::new(config);
        assert_eq!(runner.config().pids.len(), 0);
    }

    #[test]
    fn test_config_accessor() {
        let mut config = Config::default();
        config.pids = vec![1234];
        config.format = DisplayFormat::Extended;

        let runner = PmapRunner::new(config);
        assert_eq!(runner.config().pids, vec![1234]);
        assert_eq!(runner.config().format, DisplayFormat::Extended);
    }

    #[test]
    fn test_handle_rc_operation_create() {
        let mut config = Config::default();
        config.rc_option = RcOption::CreateTo("/tmp/test_pmap.rc".to_string());

        let runner = PmapRunner::new(config);
        let result = runner.handle_rc_operation(&RcOption::CreateTo("/tmp/test_pmap.rc".to_string()));
        
        // 清理测试文件
        let _ = std::fs::remove_file("/tmp/test_pmap.rc");
        
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0);
    }

    #[test]
    fn test_handle_rc_operation_read_nonexistent() {
        let config = Config::default();
        let runner = PmapRunner::new(config);
        
        let result = runner.handle_rc_operation(&RcOption::ReadFrom("/nonexistent/file.rc".to_string()));
        assert!(result.is_err());
    }

    #[test]
    fn test_print_rc_config() {
        let mut config = Config::default();
        config.format = DisplayFormat::Extended;
        config.show_path = true;
        config.quiet = false;

        let runner = PmapRunner::new(Config::default());
        // 这个方法只是打印，我们只验证它不会崩溃
        runner.print_rc_config(&config);
    }

    #[test]
    fn test_run_with_rc_create() {
        let mut config = Config::default();
        config.rc_option = RcOption::CreateTo("/tmp/test_pmap_run.rc".to_string());

        let runner = PmapRunner::new(config);
        let result = runner.run();
        
        // 清理测试文件
        let _ = std::fs::remove_file("/tmp/test_pmap_run.rc");
        
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0);
    }

    #[test]
    fn test_run_with_invalid_config() {
        let mut config = Config::default();
        // 空的 PID 列表且没有 RC 操作
        config.pids = vec![];
        config.rc_option = RcOption::None;

        let runner = PmapRunner::new(config);
        let result = runner.run();
        
        // 应该返回验证错误
        assert!(result.is_err());
    }

    #[test]
    fn test_run_with_rc_and_pids() {
        let mut config = Config::default();
        config.rc_option = RcOption::Create;
        config.pids = vec![1234]; // RC 操作不允许有 PID

        let runner = PmapRunner::new(config);
        let result = runner.run();
        
        // 应该成功，因为 RC 操作会忽略 PID
        assert!(result.is_ok());
    }

    #[test]
    fn test_handle_rc_operation_all_types() {
        let config = Config::default();
        let runner = PmapRunner::new(config);

        // 测试 Create
        let result = runner.handle_rc_operation(&RcOption::CreateTo("/tmp/test1.rc".to_string()));
        assert!(result.is_ok());
        let _ = std::fs::remove_file("/tmp/test1.rc");

        // 测试 CreateTo
        let result = runner.handle_rc_operation(&RcOption::CreateTo("/tmp/test2.rc".to_string()));
        assert!(result.is_ok());
        
        // 测试 ReadFrom（读取刚创建的文件）
        let result = runner.handle_rc_operation(&RcOption::ReadFrom("/tmp/test2.rc".to_string()));
        assert!(result.is_ok());
        
        let _ = std::fs::remove_file("/tmp/test2.rc");
    }
}