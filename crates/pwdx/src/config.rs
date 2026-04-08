//! 配置模块
//!
//! 本模块定义 pwdx 的运行时配置类型，负责从命令行参数创建配置并进行验证。

use crate::cli::Cli;
use crate::error::{PwdxError, Result};

/// 运行时配置
///
/// 包含 pwdx 运行所需的所有配置信息。
/// 从 [`Cli`] 结构转换而来，并进行必要的验证。
#[derive(Debug, Clone)]
#[allow(dead_code)] // pids 字段将在任务 7 的 runner 模块中使用
pub struct Config {
    /// 要查询的 PID 列表
    pub pids: Vec<i32>,
}

impl Config {
    /// 从命令行参数创建配置
    ///
    /// 将 [`Cli`] 结构转换为 [`Config`]，并验证 PID 列表非空。
    ///
    /// # 参数
    ///
    /// * `cli` - 命令行参数结构
    ///
    /// # 返回值
    ///
    /// 成功时返回 `Ok(Config)`，失败时返回 `Err(PwdxError)`
    ///
    /// # 错误
    ///
    /// 当 PID 列表为空时返回 [`PwdxError::NoPidsProvided`]
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pwdx::cli::Cli;
    /// use pwdx::config::Config;
    ///
    /// let cli = Cli { help: false, version: false, pids: vec![1234] };
    /// let config = Config::from_cli(&cli).unwrap();
    ///
    /// assert_eq!(config.pids, vec![1234]);
    /// ```
    pub fn from_cli(cli: &Cli) -> Result<Self> {
        // 验证至少有一个 PID
        if cli.pids.is_empty() {
            return Err(PwdxError::NoPidsProvided);
        }

        Ok(Self {
            pids: cli.pids.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 辅助函数：创建测试用的 Cli 结构
    fn create_cli(pids: Vec<i32>) -> Cli {
        Cli {
            help: false,
            version: false,
            pids,
        }
    }

    // ==================== from_cli 测试 ====================

    #[test]
    fn test_from_cli_single_pid() {
        let cli = create_cli(vec![1234]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.pids, vec![1234]);
    }

    #[test]
    fn test_from_cli_multiple_pids() {
        let cli = create_cli(vec![1234, 5678, 9012]);
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.pids, vec![1234, 5678, 9012]);
    }

    #[test]
    fn test_from_cli_empty_pids() {
        let cli = create_cli(vec![]);
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
        match result {
            Err(PwdxError::NoPidsProvided) => {}
            _ => panic!("Expected NoPidsProvided error"),
        }
    }

    // ==================== Clone trait 测试 ====================

    #[test]
    fn test_config_clone() {
        let cli = create_cli(vec![1234, 5678]);
        let config = Config::from_cli(&cli).unwrap();
        let cloned = config.clone();
        assert_eq!(config.pids, cloned.pids);
    }

    // ==================== Debug trait 测试 ====================

    #[test]
    fn test_config_debug() {
        let cli = create_cli(vec![1234]);
        let config = Config::from_cli(&cli).unwrap();
        let debug_str = format!("{:?}", config);
        assert!(debug_str.contains("Config"));
        assert!(debug_str.contains("pids"));
        assert!(debug_str.contains("1234"));
    }

    // ==================== 集成测试：从实际命令行参数创建 ====================

    #[test]
    fn test_from_real_cli_args() {
        let mut full_args: Vec<std::ffi::OsString> = vec!["pwdx".into(), "1234".into(), "5678".into()];
        let mut pico_args = pico_args::Arguments::from_vec(full_args.into_iter().skip(1).collect());
        let mut pids = Vec::new();
        for arg in pico_args.finish() {
            if let Ok(pid) = arg.to_string_lossy().parse::<i32>() {
                pids.push(pid);
            }
        }
        let cli = Cli { help: false, version: false, pids };
        let config = Config::from_cli(&cli).unwrap();
        assert_eq!(config.pids, vec![1234, 5678]);
    }

    #[test]
    fn test_from_real_cli_args_no_pids() {
        let cli = Cli { help: false, version: false, pids: vec![] };
        let result = Config::from_cli(&cli);
        assert!(result.is_err());
    }
}
