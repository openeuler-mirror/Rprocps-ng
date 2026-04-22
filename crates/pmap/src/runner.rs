//! 主运行器模块
//!
//! 本模块实现 pmap 命令的主运行逻辑，协调各个模块完成以下功能：
//! - 处理 RC 文件操作（读取/创建配置文件）
//! - 遍历所有 PID 并收集内存映射数据
//! - 格式化并输出结果
//! - 处理错误情况

use crate::collector::Collector;
use crate::error::Result;
use crate::formatter::OutputFormatter;
use crate::rc::RcManager;
use crate::types::{Config, DisplayFormat, MemoryMapping, RcOption};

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
    /// 1. 检查是否需要处理 RC 文件创建操作（-n/-N）
    /// 2. 如果是 RC 读取操作（-c/-C），读取配置并设置自定义格式
    /// 3. 验证配置
    /// 4. 遍历所有 PID
    /// 5. 对每个 PID 收集内存映射数据
    /// 6. 格式化并输出结果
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
    pub fn run(mut self) -> std::result::Result<i32, String> {
        // 1. 处理 RC 文件创建操作（-n/-N 不需要 PID，直接返回）
        match &self.config.rc_option {
            RcOption::Create | RcOption::CreateTo(_) => {
                return self.handle_rc_create_operation(&self.config.rc_option.clone());
            }
            RcOption::Read | RcOption::ReadFrom(_) => {
                // 读取 RC 文件并设置自定义格式
                self.handle_rc_read_and_apply(&self.config.rc_option.clone());
            }
            RcOption::None => {}
        }

        // 2. 验证配置
        self.config.validate().map_err(|e| e.to_string())?;

        // 3. 处理 PID 列表
        let mut has_error = false;
        let mut last_error_code = 1;

        for pid in &self.config.pids {
            if let Err(e) = self.process_pid(*pid) {
                // 只在非"进程不存在"错误且非"权限不足"错误时输出到stderr
                // 原生pmap对于不存在的PID和无权限的PID都不输出错误消息
                if !e.is_process_not_found() && !e.is_permission_denied() {
                    eprintln!("pmap: {}: {}", pid, e);
                }
                has_error = true;
                // 记录错误码
                last_error_code = e.exit_code();
                // 继续处理其他 PID
            }
        }

        // 如果有错误，返回相应的错误码
        if has_error && self.config.pids.len() == 1 {
            // 单个 PID 失败时，返回该错误的退出码
            Ok(last_error_code)
        } else if has_error {
            // 多个 PID 时，如果有失败，返回最后一个错误码
            Ok(last_error_code)
        } else {
            Ok(0)
        }
    }

    /// 处理单个 PID
    ///
    /// 收集指定 PID 的内存映射信息并输出。
    ///
    /// # 参数
    ///
    /// - `pid`: 进程 ID
    ///
    /// # 返回值
    ///
    /// - `Ok(())`: 处理成功
    /// - `Err(PmapError)`: 处理失败
    fn process_pid(&self, pid: i32) -> Result<()> {
        // 创建格式化器以输出进程信息行
        let formatter = if self.config.format == DisplayFormat::Custom {
            if let Some(ref rc_config) = self.config.rc_config {
                OutputFormatter::new_custom(rc_config, self.config.quiet)
            } else {
                OutputFormatter::new(
                    DisplayFormat::Default,
                    self.config.show_path,
                    self.config.quiet,
                )
            }
        } else {
            OutputFormatter::new(self.config.format, self.config.show_path, self.config.quiet)
        };

        // 1. 始终先输出进程信息行（即使后续因为权限不足失败）
        print!("{}", formatter.format_process_info_only(pid));

        // 2. 使用 Collector 收集内存映射数据
        let mappings = match if self.config.format == DisplayFormat::Custom {
            if let Some(ref rc_config) = self.config.rc_config {
                Collector::collect_with_rc_config(pid, rc_config)
            } else {
                Collector::collect(pid, self.config.format)
            }
        } else {
            Collector::collect(pid, self.config.format)
        } {
            Ok(m) => m,
            Err(e) => return Err(e),
        };

        // 3. 使用 Collector 应用地址范围过滤
        let filtered_mappings = Collector::filter(mappings, self.config.range.as_ref());

        // 4. 生成并输出格式化结果的其余部分
        self.generate_output_mappings_only(&formatter, pid, &filtered_mappings);

        Ok(())
    }

    /// 生成并输出剩余格式化结果（不含进程信息行）
    fn generate_output_mappings_only(&self, formatter: &OutputFormatter, pid: i32, mappings: &[MemoryMapping]) {
        let output = formatter.format_mappings_only(pid, mappings);
        print!("{}", output);
    }

    /// 处理 RC 文件读取并应用配置
    ///
    /// 读取 RC 文件，将 RcConfig 存储到 Config 中，并设置 DisplayFormat 为 Custom。
    /// 如果读取失败，输出警告但继续执行（使用默认格式）。
    ///
    /// # 参数
    ///
    /// - `rc_option`: RC 操作类型（Read 或 ReadFrom）
    fn handle_rc_read_and_apply(&mut self, rc_option: &RcOption) {
        let result = match rc_option {
            RcOption::Read => RcManager::read_default(),
            RcOption::ReadFrom(path) => RcManager::read_from(path),
            _ => return,
        };

        match result {
            Ok(rc_config) => {
                // 应用 RC 配置中的 show_path 设置
                if rc_config.show_path {
                    self.config.show_path = true;
                }
                // 存储 RcConfig 并设置自定义格式
                self.config.rc_config = Some(rc_config);
                self.config.format = DisplayFormat::Custom;
            }
            Err(e) => {
                // 读取失败，输出警告但继续执行
                let error_msg = e.to_string();
                if error_msg.contains("line") {
                    eprintln!("pmap: syntax error found in the config - {}", error_msg);
                }
                // 其他错误（如文件不存在）静默忽略，与原生 pmap 行为一致
            }
        }
    }

    /// 处理 RC 文件创建操作
    ///
    /// 创建 RC 文件。如果文件已存在，返回错误。
    /// 这与原生 pmap 的行为一致。
    ///
    /// # 参数
    ///
    /// - `rc_option`: RC 操作类型（Create 或 CreateTo）
    ///
    /// # 返回值
    ///
    /// - `Ok(0)`: 操作成功
    /// - `Ok(1)`: 文件已存在或其他错误
    fn handle_rc_create_operation(&self, rc_option: &RcOption) -> std::result::Result<i32, String> {
        let (path, is_default) = match rc_option {
            RcOption::Create => {
                let path = RcManager::default_rc_path()
                    .ok_or_else(|| "pmap: couldn't determine home directory".to_string())?;
                (path, true)
            }
            RcOption::CreateTo(p) => (std::path::PathBuf::from(p), false),
            _ => return Ok(0),
        };

        // 检查文件是否已存在（原生 pmap 行为）
        if path.exists() {
            eprintln!("pmap: the file already exists - delete or rename it first");
            if is_default {
                eprintln!("pmap: couldn't create ~/.pmaprc");
            } else {
                eprintln!("pmap: couldn't create {}", path.display());
            }
            return Ok(1);
        }

        // 创建文件
        let result = if is_default {
            RcManager::create_default()
        } else {
            RcManager::create_to(path.to_str().unwrap_or(""))
        };

        match result {
            Ok(()) => Ok(0),
            Err(e) => {
                eprintln!("pmap: {}", e);
                Ok(1)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{AddressRange, DisplayFormat};

    // ==================== PmapRunner::new() 测试 ====================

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
    fn test_config_accessor_all_fields() {
        let mut config = Config::default();
        config.pids = vec![1, 2, 3];
        config.format = DisplayFormat::Everything;
        config.show_path = true;
        config.quiet = true;
        config.range = Some(AddressRange::new(0x100000, Some(0x200000)));
        config.rc_option = RcOption::Read;

        let runner = PmapRunner::new(config);

        assert_eq!(runner.config().pids, vec![1, 2, 3]);
        assert_eq!(runner.config().format, DisplayFormat::Everything);
        assert!(runner.config().show_path);
        assert!(runner.config().quiet);
        assert!(runner.config().range.is_some());
        assert!(matches!(runner.config().rc_option, RcOption::Read));
    }

    // ==================== RC 操作测试 ====================

    #[test]
    fn test_handle_rc_create_operation_new_file() {
        let config = Config::default();
        let runner = PmapRunner::new(config);

        // 确保文件不存在
        let _ = std::fs::remove_file("/tmp/test_pmap_rc_create.rc");

        let result = runner.handle_rc_create_operation(&RcOption::CreateTo(
            "/tmp/test_pmap_rc_create.rc".to_string(),
        ));

        // 清理测试文件
        let _ = std::fs::remove_file("/tmp/test_pmap_rc_create.rc");

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0);
    }

    #[test]
    fn test_handle_rc_create_operation_file_exists() {
        let config = Config::default();
        let runner = PmapRunner::new(config);

        // 创建一个已存在的文件
        let test_path = "/tmp/test_pmap_rc_exists.rc";
        std::fs::write(test_path, "test").unwrap();

        let result = runner.handle_rc_create_operation(&RcOption::CreateTo(test_path.to_string()));

        // 清理测试文件
        let _ = std::fs::remove_file(test_path);

        // 文件已存在时应该返回退出码 1
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 1);
    }

    #[test]
    fn test_handle_rc_read_and_apply_nonexistent() {
        let config = Config::default();
        let mut runner = PmapRunner::new(config);

        // 读取不存在的文件不会导致错误，只是静默忽略
        runner.handle_rc_read_and_apply(&RcOption::ReadFrom("/nonexistent/file.rc".to_string()));
        // 不会 panic，且格式保持默认
        assert_eq!(runner.config().format, DisplayFormat::Default);
    }

    #[test]
    fn test_handle_rc_read_and_apply_valid_file() {
        // 创建一个临时 RC 文件
        let test_path = "/tmp/test_pmap_rc_read_apply.rc";
        let content = r#"
[Fields Display]
Rss
Pss
Size
Mapping

[Mapping]
ShowPath
"#;
        std::fs::write(test_path, content).unwrap();

        let config = Config::default();
        let mut runner = PmapRunner::new(config);

        runner.handle_rc_read_and_apply(&RcOption::ReadFrom(test_path.to_string()));

        // 清理测试文件
        let _ = std::fs::remove_file(test_path);

        // 验证配置已应用
        assert_eq!(runner.config().format, DisplayFormat::Custom);
        assert!(runner.config().show_path);
        assert!(runner.config().rc_config.is_some());
        let rc_config = runner.config().rc_config.as_ref().unwrap();
        assert_eq!(rc_config.enabled_fields.len(), 4);
    }

    #[test]
    fn test_handle_rc_create_operation_none() {
        let config = Config::default();
        let runner = PmapRunner::new(config);

        let result = runner.handle_rc_create_operation(&RcOption::None);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0);
    }

    // ==================== run() 测试 ====================

    #[test]
    fn test_run_with_rc_create() {
        let test_path = "/tmp/test_pmap_run_rc.rc";
        // 确保文件不存在
        let _ = std::fs::remove_file(test_path);

        let mut config = Config::default();
        config.rc_option = RcOption::CreateTo(test_path.to_string());

        let runner = PmapRunner::new(config);
        let result = runner.run();

        // 清理测试文件
        let _ = std::fs::remove_file(test_path);

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0);
    }

    #[test]
    fn test_run_with_rc_create_file_exists() {
        let test_path = "/tmp/test_pmap_run_rc_exists.rc";
        // 创建一个已存在的文件
        std::fs::write(test_path, "test").unwrap();

        let mut config = Config::default();
        config.rc_option = RcOption::CreateTo(test_path.to_string());

        let runner = PmapRunner::new(config);
        let result = runner.run();

        // 清理测试文件
        let _ = std::fs::remove_file(test_path);

        // 文件已存在时应该返回退出码 1
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 1);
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
    fn test_run_with_valid_pid() {
        let mut config = Config::default();
        config.pids = vec![std::process::id() as i32];

        let runner = PmapRunner::new(config);
        let result = runner.run();

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0);
    }

    #[test]
    fn test_run_with_multiple_pids() {
        let mut config = Config::default();
        let self_pid = std::process::id() as i32;
        config.pids = vec![self_pid, 1]; // 1 是 init 进程，通常存在

        let runner = PmapRunner::new(config);
        let result = runner.run();

        // 应该成功（即使某些 PID 失败，也会继续）
        assert!(result.is_ok());
    }

    #[test]
    fn test_run_with_nonexistent_pid() {
        let mut config = Config::default();
        config.pids = vec![999999]; // 不太可能存在的 PID

        let runner = PmapRunner::new(config);
        let result = runner.run();

        // 应该成功返回，但退出码非零（进程不存在）
        assert!(result.is_ok());
        // 原生 pmap 对于不存在的 PID 返回非零退出码
        assert_ne!(result.unwrap(), 0);
    }

    #[test]
    fn test_run_with_mixed_valid_invalid_pids() {
        let mut config = Config::default();
        let self_pid = std::process::id() as i32;
        config.pids = vec![self_pid, 999999, 1];

        let runner = PmapRunner::new(config);
        let result = runner.run();

        // 应该成功返回，但由于有失败的 PID，退出码非零
        assert!(result.is_ok());
        // 原生 pmap 在有任何 PID 失败时返回非零退出码
        assert_ne!(result.unwrap(), 0);
    }

    // ==================== process_pid() 测试 ====================

    #[test]
    fn test_process_pid_self() {
        let mut config = Config::default();
        config.pids = vec![std::process::id() as i32];

        let runner = PmapRunner::new(config);
        let pid = std::process::id() as i32;

        let result = runner.process_pid(pid);
        assert!(result.is_ok());
    }

    #[test]
    fn test_process_pid_with_filtering() {
        let mut config = Config::default();
        config.pids = vec![std::process::id() as i32];
        config.range = Some(AddressRange::new(0x400000, Some(0x500000)));

        let runner = PmapRunner::new(config);
        let pid = std::process::id() as i32;

        let result = runner.process_pid(pid);
        // 应该成功，即使过滤后可能没有结果
        assert!(result.is_ok());
    }

    #[test]
    fn test_process_pid_invalid() {
        let config = Config::default();
        let runner = PmapRunner::new(config);

        let result = runner.process_pid(999999);
        assert!(result.is_err());
    }

    // ==================== generate_output_mappings_only() 测试 ====================

    fn create_test_mapping() -> MemoryMapping {
        MemoryMapping {
            address_start: 0x400000,
            address_end: 0x401000,
            perms: "r-xp".to_string(),
            offset: 0,
            dev: "08:02".to_string(),
            inode: 12345,
            pathname: "/usr/bin/test".to_string(),
            size: 4,
            rss: 4,
            pss: 4,
            pss_dirty: 0,
            shared_clean: 4,
            shared_dirty: 0,
            private_clean: 0,
            private_dirty: 0,
            referenced: 4,
            anonymous: 0,
            ksm: 0,
            lazy_free: 0,
            shmem_pmd_mapped: 0,
            file_pmd_mapped: 0,
            shared_hugetlb: 0,
            private_hugetlb: 0,
            swap: 0,
            swap_pss: 0,
            kernel_page_size: 4,
            mmu_page_size: 4,
            locked: 0,
            thp_eligible: 0,
            vm_flags: String::new(),
        }
    }

    #[test]
    fn test_generate_output_default_format() {
        let config = Config::default();
        let runner = PmapRunner::new(config);

        let mappings = vec![create_test_mapping()];
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        runner.generate_output_mappings_only(&formatter, 1234, &mappings);
    }

    #[test]
    fn test_generate_output_extended_format() {
        let mut config = Config::default();
        config.format = DisplayFormat::Extended;

        let runner = PmapRunner::new(config);
        let mappings = vec![create_test_mapping()];
        let formatter = OutputFormatter::new(DisplayFormat::Extended, false, false);
        runner.generate_output_mappings_only(&formatter, 1234, &mappings);
    }

    #[test]
    fn test_generate_output_detailed_format() {
        let mut config = Config::default();
        config.format = DisplayFormat::Detailed;

        let runner = PmapRunner::new(config);
        let mappings = vec![create_test_mapping()];
        let formatter = OutputFormatter::new(DisplayFormat::Detailed, false, false);
        runner.generate_output_mappings_only(&formatter, 1234, &mappings);
    }

    #[test]
    fn test_generate_output_everything_format() {
        let mut config = Config::default();
        config.format = DisplayFormat::Everything;

        let runner = PmapRunner::new(config);
        let mappings = vec![create_test_mapping()];
        let formatter = OutputFormatter::new(DisplayFormat::Everything, false, false);
        runner.generate_output_mappings_only(&formatter, 1234, &mappings);
    }

    #[test]
    fn test_generate_output_device_format() {
        let mut config = Config::default();
        config.format = DisplayFormat::Device;

        let runner = PmapRunner::new(config);
        let mappings = vec![create_test_mapping()];
        let formatter = OutputFormatter::new(DisplayFormat::Device, false, false);
        runner.generate_output_mappings_only(&formatter, 1234, &mappings);
    }

    #[test]
    fn test_generate_output_quiet_mode() {
        let mut config = Config::default();
        config.quiet = true;

        let runner = PmapRunner::new(config);
        let mappings = vec![create_test_mapping()];
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, true);
        runner.generate_output_mappings_only(&formatter, 1234, &mappings);
    }

    #[test]
    fn test_generate_output_with_show_path() {
        let mut config = Config::default();
        config.show_path = true;

        let runner = PmapRunner::new(config);

        let mut mapping = create_test_mapping();
        mapping.pathname = "/usr/bin/test".to_string();

        let formatter = OutputFormatter::new(DisplayFormat::Default, true, false);
        runner.generate_output_mappings_only(&formatter, 1234, &[mapping]);
    }

    #[test]
    fn test_generate_output_empty_mappings() {
        let config = Config::default();
        let runner = PmapRunner::new(config);

        let mappings: Vec<MemoryMapping> = vec![];
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        runner.generate_output_mappings_only(&formatter, 1234, &mappings);
    }

    #[test]
    fn test_generate_output_custom_format() {
        use crate::types::{RcConfig, RcField};

        let mut config = Config::default();
        config.format = DisplayFormat::Custom;
        let rc_config = RcConfig {
            enabled_fields: vec![RcField::Perm, RcField::Size, RcField::Rss, RcField::Mapping],
            show_path: false,
        };
        config.rc_config = Some(rc_config.clone());

        let runner = PmapRunner::new(config);
        let mappings = vec![create_test_mapping()];
        let formatter = OutputFormatter::new_custom(&rc_config, false);
        runner.generate_output_mappings_only(&formatter, 1234, &mappings);
    }

    #[test]
    fn test_generate_output_custom_format_no_rc_config() {
        // 测试 Custom 格式但没有 RcConfig 的情况（回退到默认格式）
        let mut config = Config::default();
        config.format = DisplayFormat::Custom;
        config.rc_config = None;

        let runner = PmapRunner::new(config);
        let mappings = vec![create_test_mapping()];
        let formatter = OutputFormatter::new(DisplayFormat::Default, false, false);
        runner.generate_output_mappings_only(&formatter, 1234, &mappings);
    }

    #[test]
    fn test_process_pid_custom_format() {
        use crate::types::{RcConfig, RcField};

        let mut config = Config::default();
        config.format = DisplayFormat::Custom;
        config.rc_config = Some(RcConfig {
            enabled_fields: vec![RcField::Perm, RcField::Size, RcField::Mapping],
            show_path: false,
        });

        let runner = PmapRunner::new(config);
        let pid = std::process::id() as i32;

        let result = runner.process_pid(pid);
        assert!(result.is_ok());
    }

    #[test]
    fn test_process_pid_custom_format_with_smaps_fields() {
        use crate::types::{RcConfig, RcField};

        let mut config = Config::default();
        config.format = DisplayFormat::Custom;
        config.rc_config = Some(RcConfig {
            enabled_fields: vec![RcField::Perm, RcField::Rss, RcField::Pss, RcField::Mapping],
            show_path: false,
        });

        let runner = PmapRunner::new(config);
        let pid = std::process::id() as i32;

        let result = runner.process_pid(pid);
        assert!(result.is_ok());
    }

    #[test]
    fn test_run_with_rc_read() {
        // 创建一个临时 RC 文件
        let test_path = "/tmp/test_pmap_run_rc_read.rc";
        let content = r#"
[Fields Display]
Perm
Size
Mapping
"#;
        std::fs::write(test_path, content).unwrap();

        let mut config = Config::default();
        config.pids = vec![std::process::id() as i32];
        config.rc_option = RcOption::ReadFrom(test_path.to_string());

        let runner = PmapRunner::new(config);
        let result = runner.run();

        // 清理测试文件
        let _ = std::fs::remove_file(test_path);

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0);
    }

    // ==================== 使用 Collector 的集成测试 ====================

    #[test]
    fn test_process_pid_uses_collector_default_format() {
        let mut config = Config::default();
        config.format = DisplayFormat::Default;

        let runner = PmapRunner::new(config);
        let pid = std::process::id() as i32;

        // 验证使用 Collector 采集数据
        let result = runner.process_pid(pid);
        assert!(result.is_ok());
    }

    #[test]
    fn test_process_pid_uses_collector_extended_format() {
        let mut config = Config::default();
        config.format = DisplayFormat::Extended;

        let runner = PmapRunner::new(config);
        let pid = std::process::id() as i32;

        // 验证使用 Collector 采集 smaps 数据
        let result = runner.process_pid(pid);
        assert!(result.is_ok());
    }

    #[test]
    fn test_process_pid_uses_collector_with_filter() {
        let mut config = Config::default();
        config.range = Some(AddressRange::new(0x0, None));

        let runner = PmapRunner::new(config);
        let pid = std::process::id() as i32;

        // 验证使用 Collector::filter
        let result = runner.process_pid(pid);
        assert!(result.is_ok());
    }

    // ==================== 错误处理测试 ====================

    #[test]
    fn test_process_pid_error_handling() {
        let config = Config::default();
        let runner = PmapRunner::new(config);

        // 使用不存在的 PID
        let result = runner.process_pid(999999);
        assert!(result.is_err());

        let err = result.unwrap_err();
        // 应该是进程不存在或 I/O 错误
        assert!(err.is_process_not_found() || err.is_io_error());
    }

    #[test]
    fn test_run_continues_on_error() {
        let mut config = Config::default();
        let self_pid = std::process::id() as i32;
        // 混合有效和无效的 PID
        config.pids = vec![999999, self_pid, 999998];

        let runner = PmapRunner::new(config);
        let result = runner.run();

        // 应该成功完成，即使有些 PID 失败
        assert!(result.is_ok());
    }
}
