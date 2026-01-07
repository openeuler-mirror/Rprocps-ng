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
    /// 1. 检查是否需要处理 RC 文件操作
    /// 2. 如果是 RC 操作，执行并返回
    /// 3. 否则，验证配置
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
    pub fn run(&self) -> std::result::Result<i32, String> {
        // 1. 处理 RC 文件操作
        if !matches!(self.config.rc_option, RcOption::None) {
            return self.handle_rc_operation(&self.config.rc_option);
        }

        // 2. 验证配置
        self.config.validate().map_err(|e| e.to_string())?;

        // 3. 处理 PID 列表
        let mut has_error = false;
        let mut last_error_code = 1;
        
        for pid in &self.config.pids {
            if let Err(e) = self.process_pid(*pid) {
                // 只在非"进程不存在"错误时输出到stderr
                // 原生pmap对于不存在的PID不输出错误消息
                if !e.is_process_not_found() {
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
        // 1. 使用 Collector 收集内存映射数据
        let mappings = Collector::collect(pid, self.config.format)?;

        // 2. 使用 Collector 应用地址范围过滤
        let filtered_mappings = Collector::filter(mappings, self.config.range.as_ref());

        // 3. 生成并输出格式化结果
        self.generate_output(pid, &filtered_mappings);

        Ok(())
    }

    /// 生成并输出格式化结果
    ///
    /// 创建 OutputFormatter 实例，格式化内存映射数据并打印到标准输出。
    ///
    /// # 参数
    ///
    /// - `pid`: 进程 ID
    /// - `mappings`: 内存映射列表
    ///
    /// # 输出行为
    ///
    /// - 根据配置的格式类型（Default, Extended, Detailed, Everything, Device）生成相应的输出
    /// - 如果配置了 quiet 模式，不显示头部和尾部
    /// - 如果配置了 show_path，显示完整路径，否则只显示文件名
    fn generate_output(&self, pid: i32, mappings: &[MemoryMapping]) {
        // 创建格式化器
        let formatter =
            OutputFormatter::new(self.config.format, self.config.show_path, self.config.quiet);

        // 生成格式化输出
        let output = formatter.format(pid, mappings);

        // 打印到标准输出
        print!("{}", output);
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
    fn handle_rc_operation(&self, rc_option: &RcOption) -> std::result::Result<i32, String> {
        match rc_option {
            RcOption::None => {
                // 不应该到达这里
                Ok(0)
            }
            RcOption::Read => {
                // 读取默认 RC 文件
                let config = RcManager::read_default().map_err(|e| e.to_string())?;
                println!("Default RC file configuration:");
                self.print_rc_config(&config);
                Ok(0)
            }
            RcOption::ReadFrom(path) => {
                // 读取指定 RC 文件
                let config = RcManager::read_from(path).map_err(|e| e.to_string())?;
                println!("RC file '{}' configuration:", path);
                self.print_rc_config(&config);
                Ok(0)
            }
            RcOption::Create => {
                // 创建默认 RC 文件
                RcManager::create_default().map_err(|e| e.to_string())?;
                if let Some(path) = RcManager::default_rc_path() {
                    println!("Created default RC file: {}", path.display());
                } else {
                    println!("Created default RC file");
                }
                Ok(0)
            }
            RcOption::CreateTo(path) => {
                // 创建指定 RC 文件
                RcManager::create_to(path).map_err(|e| e.to_string())?;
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
    fn test_handle_rc_operation_create() {
        let config = Config::default();
        let runner = PmapRunner::new(config);
        let result =
            runner.handle_rc_operation(&RcOption::CreateTo("/tmp/test_pmap.rc".to_string()));

        // 清理测试文件
        let _ = std::fs::remove_file("/tmp/test_pmap.rc");

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0);
    }

    #[test]
    fn test_handle_rc_operation_read_nonexistent() {
        let config = Config::default();
        let runner = PmapRunner::new(config);

        let result =
            runner.handle_rc_operation(&RcOption::ReadFrom("/nonexistent/file.rc".to_string()));
        assert!(result.is_err());
    }

    #[test]
    fn test_handle_rc_operation_none() {
        let config = Config::default();
        let runner = PmapRunner::new(config);

        let result = runner.handle_rc_operation(&RcOption::None);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0);
    }

    #[test]
    fn test_handle_rc_operation_all_types() {
        let config = Config::default();
        let runner = PmapRunner::new(config);

        // 测试 CreateTo
        let result = runner.handle_rc_operation(&RcOption::CreateTo("/tmp/test1.rc".to_string()));
        assert!(result.is_ok());

        // 测试 ReadFrom（读取刚创建的文件）
        let result = runner.handle_rc_operation(&RcOption::ReadFrom("/tmp/test1.rc".to_string()));
        assert!(result.is_ok());

        let _ = std::fs::remove_file("/tmp/test1.rc");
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
    fn test_print_rc_config_all_formats() {
        let runner = PmapRunner::new(Config::default());

        let formats = vec![
            DisplayFormat::Default,
            DisplayFormat::Extended,
            DisplayFormat::Detailed,
            DisplayFormat::Everything,
            DisplayFormat::Device,
        ];

        for format in formats {
            let mut config = Config::default();
            config.format = format;
            runner.print_rc_config(&config);
        }
    }

    // ==================== run() 测试 ====================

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

    // ==================== generate_output() 测试 ====================

    fn create_test_mapping() -> MemoryMapping {
        MemoryMapping {
            address_start: 0x400000,
            address_end: 0x450000,
            perms: "r-xp".to_string(),
            offset: 0,
            dev: "08:02".to_string(),
            inode: 12345,
            pathname: "/bin/test".to_string(),
            size: 320,
            rss: 320,
            pss: 320,
            pss_dirty: 0,
            shared_clean: 0,
            shared_dirty: 0,
            private_clean: 320,
            private_dirty: 0,
            referenced: 320,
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
        runner.generate_output(1234, &mappings);
    }

    #[test]
    fn test_generate_output_extended_format() {
        let mut config = Config::default();
        config.format = DisplayFormat::Extended;

        let runner = PmapRunner::new(config);
        let mappings = vec![create_test_mapping()];
        runner.generate_output(1234, &mappings);
    }

    #[test]
    fn test_generate_output_detailed_format() {
        let mut config = Config::default();
        config.format = DisplayFormat::Detailed;

        let runner = PmapRunner::new(config);
        let mappings = vec![create_test_mapping()];
        runner.generate_output(1234, &mappings);
    }

    #[test]
    fn test_generate_output_everything_format() {
        let mut config = Config::default();
        config.format = DisplayFormat::Everything;

        let runner = PmapRunner::new(config);
        let mappings = vec![create_test_mapping()];
        runner.generate_output(1234, &mappings);
    }

    #[test]
    fn test_generate_output_device_format() {
        let mut config = Config::default();
        config.format = DisplayFormat::Device;

        let runner = PmapRunner::new(config);
        let mappings = vec![create_test_mapping()];
        runner.generate_output(1234, &mappings);
    }

    #[test]
    fn test_generate_output_quiet_mode() {
        let mut config = Config::default();
        config.quiet = true;

        let runner = PmapRunner::new(config);
        let mappings = vec![create_test_mapping()];
        runner.generate_output(1234, &mappings);
    }

    #[test]
    fn test_generate_output_with_show_path() {
        let mut config = Config::default();
        config.show_path = true;

        let runner = PmapRunner::new(config);

        let mut mapping = create_test_mapping();
        mapping.pathname = "/usr/bin/test".to_string();

        runner.generate_output(1234, &[mapping]);
    }

    #[test]
    fn test_generate_output_empty_mappings() {
        let config = Config::default();
        let runner = PmapRunner::new(config);

        let mappings: Vec<MemoryMapping> = vec![];
        runner.generate_output(1234, &mappings);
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
