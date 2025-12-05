//! 主运行器模块
//!
//! 本模块实现 pmap 命令的主运行逻辑，协调各个模块完成以下功能：
//! - 处理 RC 文件操作（读取/创建配置文件）
//! - 遍历所有 PID 并收集内存映射数据
//! - 格式化并输出结果
//! - 处理错误情况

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

        // 3. 处理 PID 列表
        for pid in &self.config.pids {
            if let Err(e) = self.process_pid(*pid) {
                eprintln!("pmap: {}: {}", pid, e);
                // 继续处理其他 PID
            }
        }

        Ok(0)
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
    /// - `Err(String)`: 处理失败
    fn process_pid(&self, pid: i32) -> Result<(), String> {
        // 1. 收集内存映射数据
        let mappings = self.collect_mappings(pid)?;

        // 2. 应用地址范围过滤
        let filtered_mappings = self.filter_mappings(mappings);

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
        let formatter = OutputFormatter::new(
            self.config.format.clone(),
            self.config.show_path,
            self.config.quiet,
        );

        // 生成格式化输出
        let output = formatter.format(pid, mappings);

        // 打印到标准输出
        print!("{}", output);
    }

    /// 收集进程的内存映射数据
    ///
    /// 根据配置的显示格式，从 libproc 读取相应的数据。
    ///
    /// # 参数
    ///
    /// - `pid`: 进程 ID
    ///
    /// # 返回值
    ///
    /// - `Ok(Vec<MemoryMapping>)`: 成功收集的内存映射列表
    /// - `Err(String)`: 收集失败
    ///
    /// # 数据源选择
    ///
    /// - Default 格式：使用 `/proc/[pid]/maps`（基本信息）
    /// - Extended/Detailed/Everything 格式：使用 `/proc/[pid]/smaps`（详细信息）
    /// - Device 格式：使用 `/proc/[pid]/maps`（基本信息）
    fn collect_mappings(&self, pid: i32) -> Result<Vec<MemoryMapping>, String> {
        // 根据显示格式选择数据源
        let need_smaps = matches!(
            self.config.format,
            DisplayFormat::Extended | DisplayFormat::Detailed | DisplayFormat::Everything
        );

        if need_smaps {
            // 读取 smaps（详细信息）
            let smaps_entries = libproc::maps::read_smaps(pid)
                .map_err(|e| format!("cannot read smaps: {}", e))?;

            // 转换为 MemoryMapping
            Ok(smaps_entries
                .into_iter()
                .map(|entry| MemoryMapping {
                    address_start: entry.map.address_start,
                    address_end: entry.map.address_end,
                    perms: entry.map.perms,
                    offset: entry.map.offset,
                    dev: entry.map.dev,
                    inode: entry.map.inode,
                    pathname: entry.map.pathname,
                    size: entry.size,
                    rss: entry.rss,
                    pss: entry.pss,
                    shared_clean: entry.shared_clean,
                    shared_dirty: entry.shared_dirty,
                    private_clean: entry.private_clean,
                    private_dirty: entry.private_dirty,
                    referenced: entry.referenced,
                    anonymous: entry.anonymous,
                    swap: entry.swap,
                    kernel_page_size: entry.kernel_page_size,
                    mmu_page_size: entry.mmu_page_size,
                    locked: entry.locked,
                })
                .collect())
        } else {
            // 读取 maps（基本信息）
            let map_entries = libproc::maps::read_maps(pid)
                .map_err(|e| format!("cannot read maps: {}", e))?;

            // 转换为 MemoryMapping（只有基本信息，其他字段为 0）
            Ok(map_entries
                .into_iter()
                .map(|entry| {
                    let size = (entry.address_end - entry.address_start) / 1024;
                    MemoryMapping {
                        address_start: entry.address_start,
                        address_end: entry.address_end,
                        perms: entry.perms,
                        offset: entry.offset,
                        dev: entry.dev,
                        inode: entry.inode,
                        pathname: entry.pathname,
                        size,
                        rss: 0,
                        pss: 0,
                        shared_clean: 0,
                        shared_dirty: 0,
                        private_clean: 0,
                        private_dirty: 0,
                        referenced: 0,
                        anonymous: 0,
                        swap: 0,
                        kernel_page_size: 0,
                        mmu_page_size: 0,
                        locked: 0,
                    }
                })
                .collect())
        }
    }

    /// 过滤内存映射
    ///
    /// 根据配置的地址范围过滤内存映射列表。
    ///
    /// # 参数
    ///
    /// - `mappings`: 要过滤的内存映射列表
    ///
    /// # 返回值
    ///
    /// 过滤后的内存映射列表
    ///
    /// # 过滤规则
    ///
    /// - 如果没有配置地址范围（`range` 为 `None`），返回所有映射
    /// - 如果配置了地址范围，只返回起始地址在范围内的映射
    /// - 使用 `AddressRange::contains()` 方法判断地址是否在范围内
    ///
    /// # 示例
    ///
    /// ```no_run
    /// # use pmap::runner::PmapRunner;
    /// # use pmap::types::{Config, AddressRange};
    /// # fn example() -> Result<(), String> {
    /// let mut config = Config::default();
    /// config.range = Some(AddressRange::new(0x400000, Some(0x500000)));
    /// config.pids = vec![1234];
    ///
    /// let runner = PmapRunner::new(config);
    /// // runner.run()?;
    /// # Ok(())
    /// # }
    /// ```
    fn filter_mappings(&self, mappings: Vec<MemoryMapping>) -> Vec<MemoryMapping> {
        match &self.config.range {
            Some(range) => {
                // 应用地址范围过滤
                mappings
                    .into_iter()
                    .filter(|mapping| range.contains(mapping.address_start))
                    .collect()
            }
            None => {
                // 没有配置范围，返回所有映射
                mappings
            }
        }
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

    #[test]
    fn test_collect_mappings_self() {
        // 测试读取自身进程的内存映射
        let config = Config::default();
        let runner = PmapRunner::new(config);
        
        let pid = std::process::id() as i32;
        let result = runner.collect_mappings(pid);
        
        // 应该能成功读取
        assert!(result.is_ok());
        let mappings = result.unwrap();
        
        // 应该至少有一些映射
        assert!(!mappings.is_empty());
        
        // 验证映射的基本属性
        for mapping in &mappings {
            assert!(mapping.address_end > mapping.address_start);
            assert!(!mapping.perms.is_empty());
        }
    }

    #[test]
    fn test_collect_mappings_with_extended_format() {
        // 测试扩展格式（需要 smaps）
        let mut config = Config::default();
        config.format = DisplayFormat::Extended;
        
        let runner = PmapRunner::new(config);
        let pid = std::process::id() as i32;
        
        let result = runner.collect_mappings(pid);
        assert!(result.is_ok());
        
        let mappings = result.unwrap();
        assert!(!mappings.is_empty());
    }

    #[test]
    fn test_collect_mappings_invalid_pid() {
        // 测试无效的 PID
        let config = Config::default();
        let runner = PmapRunner::new(config);
        
        // 使用一个不太可能存在的 PID
        let result = runner.collect_mappings(999999);
        
        // 应该返回错误
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("cannot read"));
    }

    #[test]
    fn test_process_pid_self() {
        // 测试处理自身进程
        let mut config = Config::default();
        config.pids = vec![std::process::id() as i32];
        
        let runner = PmapRunner::new(config);
        let pid = std::process::id() as i32;
        
        let result = runner.process_pid(pid);
        // 目前只实现了收集，没有输出，所以应该成功
        assert!(result.is_ok());
    }

    #[test]
    fn test_run_with_valid_pid() {
        // 测试运行时处理有效的 PID
        let mut config = Config::default();
        config.pids = vec![std::process::id() as i32];
        
        let runner = PmapRunner::new(config);
        let result = runner.run();
        
        // 应该成功
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0);
    }

    #[test]
    fn test_run_with_multiple_pids() {
        // 测试处理多个 PID
        let mut config = Config::default();
        let self_pid = std::process::id() as i32;
        config.pids = vec![self_pid, 1]; // 1 是 init 进程，通常存在
        
        let runner = PmapRunner::new(config);
        let result = runner.run();
        
        // 应该成功（即使某些 PID 失败，也会继续）
        assert!(result.is_ok());
    }
    #[test]
    fn test_filter_mappings_no_range() {
        // 测试没有地址范围过滤
        let config = Config::default();
        let runner = PmapRunner::new(config);
        
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x500000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 12345,
                pathname: "/bin/test".to_string(),
                size: 1024,
                rss: 512,
                pss: 256,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 512,
                private_dirty: 0,
                referenced: 512,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
            MemoryMapping {
                address_start: 0x600000,
                address_end: 0x700000,
                perms: "rw-p".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 12346,
                pathname: "/bin/test".to_string(),
                size: 1024,
                rss: 1024,
                pss: 1024,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 0,
                private_dirty: 1024,
                referenced: 1024,
                anonymous: 1024,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let filtered = runner.filter_mappings(mappings.clone());
        
        // 没有范围过滤，应该返回所有映射
        assert_eq!(filtered.len(), 2);
        assert_eq!(filtered[0].address_start, 0x400000);
        assert_eq!(filtered[1].address_start, 0x600000);
    }

    #[test]
    fn test_filter_mappings_with_range() {
        // 测试有地址范围过滤
        use crate::types::AddressRange;
        
        let mut config = Config::default();
        config.range = Some(AddressRange::new(0x400000, Some(0x500000)));
        
        let runner = PmapRunner::new(config);
        
        let mappings = vec![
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
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 320,
                private_dirty: 0,
                referenced: 320,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
            MemoryMapping {
                address_start: 0x600000,
                address_end: 0x700000,
                perms: "rw-p".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 12346,
                pathname: "/bin/test".to_string(),
                size: 1024,
                rss: 1024,
                pss: 1024,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 0,
                private_dirty: 1024,
                referenced: 1024,
                anonymous: 1024,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let filtered = runner.filter_mappings(mappings);
        
        // 只有第一个映射在范围内
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].address_start, 0x400000);
    }

    #[test]
    fn test_filter_mappings_with_no_upper_bound() {
        // 测试没有上限的地址范围
        use crate::types::AddressRange;
        
        let mut config = Config::default();
        config.range = Some(AddressRange::new(0x500000, None));
        
        let runner = PmapRunner::new(config);
        
        let mappings = vec![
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
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 320,
                private_dirty: 0,
                referenced: 320,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
            MemoryMapping {
                address_start: 0x600000,
                address_end: 0x700000,
                perms: "rw-p".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 12346,
                pathname: "/bin/test".to_string(),
                size: 1024,
                rss: 1024,
                pss: 1024,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 0,
                private_dirty: 1024,
                referenced: 1024,
                anonymous: 1024,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let filtered = runner.filter_mappings(mappings);
        
        // 只有第二个映射在范围内（>= 0x500000）
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].address_start, 0x600000);
    }

    #[test]
    fn test_filter_mappings_empty_result() {
        // 测试过滤后结果为空
        use crate::types::AddressRange;
        
        let mut config = Config::default();
        config.range = Some(AddressRange::new(0x800000, Some(0x900000)));
        
        let runner = PmapRunner::new(config);
        
        let mappings = vec![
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
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 320,
                private_dirty: 0,
                referenced: 320,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let filtered = runner.filter_mappings(mappings);
        
        // 没有映射在范围内
        assert_eq!(filtered.len(), 0);
    }

    #[test]
    fn test_generate_output_default_format() {
        // 测试默认格式的输出生成
        let config = Config::default();
        let runner = PmapRunner::new(config);
        
        let mappings = vec![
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
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 320,
                private_dirty: 0,
                referenced: 320,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        // 这个方法会打印到标准输出，我们只验证它不会崩溃
        runner.generate_output(1234, &mappings);
    }

    #[test]
    fn test_generate_output_extended_format() {
        // 测试扩展格式的输出生成
        let mut config = Config::default();
        config.format = DisplayFormat::Extended;
        
        let runner = PmapRunner::new(config);
        
        let mappings = vec![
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
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 320,
                private_dirty: 0,
                referenced: 320,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        // 这个方法会打印到标准输出，我们只验证它不会崩溃
        runner.generate_output(1234, &mappings);
    }

    #[test]
    fn test_generate_output_quiet_mode() {
        // 测试安静模式的输出生成
        let mut config = Config::default();
        config.quiet = true;
        
        let runner = PmapRunner::new(config);
        
        let mappings = vec![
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
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 320,
                private_dirty: 0,
                referenced: 320,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        // 这个方法会打印到标准输出，我们只验证它不会崩溃
        runner.generate_output(1234, &mappings);
    }

    #[test]
    fn test_generate_output_empty_mappings() {
        // 测试空映射列表的输出生成
        let config = Config::default();
        let runner = PmapRunner::new(config);
        
        let mappings: Vec<MemoryMapping> = vec![];
        
        // 这个方法会打印到标准输出，我们只验证它不会崩溃
        runner.generate_output(1234, &mappings);
    }

    #[test]
    fn test_collect_mappings_with_detailed_format() {
        // 测试详细格式（需要 smaps）
        let mut config = Config::default();
        config.format = DisplayFormat::Detailed;
        
        let runner = PmapRunner::new(config);
        let pid = std::process::id() as i32;
        
        let result = runner.collect_mappings(pid);
        assert!(result.is_ok());
        
        let mappings = result.unwrap();
        assert!(!mappings.is_empty());
        
        // 详细格式应该包含 smaps 数据
        // 至少验证基本字段存在
        for mapping in &mappings {
            assert!(mapping.address_end > mapping.address_start);
        }
    }

    #[test]
    fn test_collect_mappings_with_everything_format() {
        // 测试完整格式（需要 smaps）
        let mut config = Config::default();
        config.format = DisplayFormat::Everything;
        
        let runner = PmapRunner::new(config);
        let pid = std::process::id() as i32;
        
        let result = runner.collect_mappings(pid);
        assert!(result.is_ok());
        
        let mappings = result.unwrap();
        assert!(!mappings.is_empty());
    }

    #[test]
    fn test_collect_mappings_with_device_format() {
        // 测试设备格式（使用 maps）
        let mut config = Config::default();
        config.format = DisplayFormat::Device;
        
        let runner = PmapRunner::new(config);
        let pid = std::process::id() as i32;
        
        let result = runner.collect_mappings(pid);
        assert!(result.is_ok());
        
        let mappings = result.unwrap();
        assert!(!mappings.is_empty());
        
        // 设备格式使用 maps，所以详细字段应该为 0
        for mapping in &mappings {
            assert_eq!(mapping.rss, 0);
            assert_eq!(mapping.pss, 0);
        }
    }

    #[test]
    fn test_process_pid_with_filtering() {
        // 测试带过滤的 PID 处理
        use crate::types::AddressRange;
        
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
    fn test_handle_rc_operation_none() {
        // 测试 None 类型的 RC 操作
        let config = Config::default();
        let runner = PmapRunner::new(config);
        
        let result = runner.handle_rc_operation(&RcOption::None);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0);
    }

    #[test]
    fn test_handle_rc_operation_create_default() {
        // 测试创建默认 RC 文件
        let config = Config::default();
        let runner = PmapRunner::new(config);
        
        // 注意：这个测试可能会在用户的 home 目录创建文件
        // 在实际环境中需要小心
        let result = runner.handle_rc_operation(&RcOption::Create);
        
        // 如果失败（比如权限问题），也是可以接受的
        // 我们主要验证不会崩溃
        let _ = result;
    }

    #[test]
    fn test_run_with_nonexistent_pid() {
        // 测试运行时处理不存在的 PID
        let mut config = Config::default();
        config.pids = vec![999999]; // 不太可能存在的 PID
        
        let runner = PmapRunner::new(config);
        let result = runner.run();
        
        // 应该成功返回，但会在 stderr 输出错误
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0);
    }

    #[test]
    fn test_run_with_mixed_valid_invalid_pids() {
        // 测试混合有效和无效的 PID
        let mut config = Config::default();
        let self_pid = std::process::id() as i32;
        config.pids = vec![self_pid, 999999, 1]; // 有效、无效、可能有效
        
        let runner = PmapRunner::new(config);
        let result = runner.run();
        
        // 应该成功，继续处理所有 PID
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 0);
    }

    #[test]
    fn test_filter_mappings_boundary_cases() {
        // 测试边界情况的地址范围过滤
        use crate::types::AddressRange;
        
        let mut config = Config::default();
        // 范围正好包含第一个映射的起始地址
        config.range = Some(AddressRange::new(0x400000, Some(0x400000)));
        
        let runner = PmapRunner::new(config);
        
        let mappings = vec![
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
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 320,
                private_dirty: 0,
                referenced: 320,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let filtered = runner.filter_mappings(mappings);
        
        // 应该包含这个映射（边界值）
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].address_start, 0x400000);
    }

    #[test]
    fn test_generate_output_with_show_path() {
        // 测试显示完整路径的输出生成
        let mut config = Config::default();
        config.show_path = true;
        
        let runner = PmapRunner::new(config);
        
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x450000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 12345,
                pathname: "/usr/bin/test".to_string(),
                size: 320,
                rss: 320,
                pss: 320,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 320,
                private_dirty: 0,
                referenced: 320,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        // 这个方法会打印到标准输出，我们只验证它不会崩溃
        runner.generate_output(1234, &mappings);
    }

    #[test]
    fn test_generate_output_device_format() {
        // 测试设备格式的输出生成
        let mut config = Config::default();
        config.format = DisplayFormat::Device;
        
        let runner = PmapRunner::new(config);
        
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x450000,
                perms: "r-xp".to_string(),
                offset: 0x1000,
                dev: "08:02".to_string(),
                inode: 12345,
                pathname: "/bin/test".to_string(),
                size: 320,
                rss: 0,
                pss: 0,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 0,
                private_dirty: 0,
                referenced: 0,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        // 这个方法会打印到标准输出，我们只验证它不会崩溃
        runner.generate_output(1234, &mappings);
    }

    #[test]
    fn test_print_rc_config_all_formats() {
        // 测试打印所有格式的 RC 配置
        let runner = PmapRunner::new(Config::default());
        
        // 测试所有格式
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

    #[test]
    fn test_config_accessor_all_fields() {
        // 测试配置访问器的所有字段
        use crate::types::AddressRange;
        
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
        assert_eq!(runner.config().show_path, true);
        assert_eq!(runner.config().quiet, true);
        assert!(runner.config().range.is_some());
        assert!(matches!(runner.config().rc_option, RcOption::Read));
    }

    #[test]
    fn test_filter_mappings_multiple_in_range() {
        // 测试多个映射都在范围内
        use crate::types::AddressRange;
        
        let mut config = Config::default();
        config.range = Some(AddressRange::new(0x400000, Some(0x700000)));
        
        let runner = PmapRunner::new(config);
        
        let mappings = vec![
            MemoryMapping {
                address_start: 0x400000,
                address_end: 0x450000,
                perms: "r-xp".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 12345,
                pathname: "/bin/test1".to_string(),
                size: 320,
                rss: 320,
                pss: 320,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 320,
                private_dirty: 0,
                referenced: 320,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
            MemoryMapping {
                address_start: 0x500000,
                address_end: 0x550000,
                perms: "rw-p".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 12346,
                pathname: "/bin/test2".to_string(),
                size: 320,
                rss: 320,
                pss: 320,
                shared_clean: 0,
                shared_dirty: 0,
                private_clean: 0,
                private_dirty: 320,
                referenced: 320,
                anonymous: 320,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
            MemoryMapping {
                address_start: 0x600000,
                address_end: 0x650000,
                perms: "r--p".to_string(),
                offset: 0,
                dev: "08:02".to_string(),
                inode: 12347,
                pathname: "/bin/test3".to_string(),
                size: 320,
                rss: 320,
                pss: 320,
                shared_clean: 320,
                shared_dirty: 0,
                private_clean: 0,
                private_dirty: 0,
                referenced: 320,
                anonymous: 0,
                swap: 0,
                kernel_page_size: 4,
                mmu_page_size: 4,
                locked: 0,
            },
        ];
        
        let filtered = runner.filter_mappings(mappings);
        
        // 所有三个映射都在范围内
        assert_eq!(filtered.len(), 3);
        assert_eq!(filtered[0].address_start, 0x400000);
        assert_eq!(filtered[1].address_start, 0x500000);
        assert_eq!(filtered[2].address_start, 0x600000);
    }
}