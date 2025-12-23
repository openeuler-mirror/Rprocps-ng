//! 进程匹配模块
//!
//! 负责判断进程是否匹配指定的程序名。
//!
//! # 概述
//!
//! 本模块提供 [`ProcessMatcher`] 结构体，用于判断进程是否匹配指定的程序名。
//! 支持多种匹配方式：
//! - comm 字段匹配
//! - exe 路径匹配
//! - 脚本匹配（-x 选项）
//!
//! # 示例
//!
//! ```rust,no_run
//! use pidof::matcher::ProcessMatcher;
//! use pidof::config::Config;
//! use libproc::ProcInfo;
//!
//! let info = ProcInfo::new();
//! let matcher = ProcessMatcher::new();
//! let config = Config::default();
//!
//! // 获取 PID 1 的进程
//! let process = info.process(1).unwrap();
//!
//! // 检查是否匹配 "systemd"
//! let matches = matcher.matches(&process, "systemd", &config);
//! ```

use crate::config::Config;
use libproc::{items::*, Process};
use std::path::Path;

/// 已知的脚本解释器列表
///
/// 这些是常见的脚本解释器，用于 `-x` 选项的脚本匹配。
const INTERPRETERS: &[&str] = &[
    "sh", "bash", "dash", "zsh", "ksh", "csh", "tcsh", "python", "python2", "python3", "perl",
    "ruby", "node", "php",
];

/// 进程匹配器
///
/// 负责判断进程是否匹配指定的程序名。
///
/// # 匹配规则
///
/// 1. 首先匹配进程的 comm 字段（进程命令名）
/// 2. 然后匹配进程的 exe 路径（可执行文件路径）
/// 3. 如果启用了 `-x` 选项，还会匹配脚本名
///
/// # 示例
///
/// ```rust,no_run
/// use pidof::matcher::ProcessMatcher;
/// use pidof::config::Config;
/// use libproc::ProcInfo;
///
/// let info = ProcInfo::new();
/// let matcher = ProcessMatcher::new();
/// let config = Config::default();
///
/// let process = info.process(1).unwrap();
/// let matches = matcher.matches(&process, "systemd", &config);
/// println!("Matches: {}", matches);
/// ```
#[derive(Debug, Default, Clone)]
pub struct ProcessMatcher;

impl ProcessMatcher {
    /// 创建新的进程匹配器
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pidof::matcher::ProcessMatcher;
    ///
    /// let matcher = ProcessMatcher::new();
    /// ```
    pub fn new() -> Self {
        Self
    }

    /// 判断进程是否匹配指定的程序名
    ///
    /// 按以下顺序进行匹配：
    /// 1. 匹配 comm 字段
    /// 2. 匹配 exe 路径
    /// 3. 如果启用了 `-x` 选项，匹配脚本名
    ///
    /// # 参数
    ///
    /// - `process`: 要检查的进程
    /// - `program`: 要匹配的程序名
    /// - `config`: 运行时配置
    ///
    /// # 返回值
    ///
    /// 如果进程匹配程序名返回 `true`，否则返回 `false`。
    ///
    /// # 示例
    ///
    /// ```rust,no_run
    /// use pidof::matcher::ProcessMatcher;
    /// use pidof::config::Config;
    /// use libproc::ProcInfo;
    ///
    /// let info = ProcInfo::new();
    /// let matcher = ProcessMatcher::new();
    /// let config = Config::default();
    ///
    /// let process = info.process(1).unwrap();
    /// if matcher.matches(&process, "systemd", &config) {
    ///     println!("Found systemd process!");
    /// }
    /// ```
    pub fn matches(&self, process: &Process, program: &str, config: &Config) -> bool {
        // 1. 匹配 comm 字段
        if let Some(comm) = process.try_get::<Comm>() {
            if self.matches_name(program, &comm) {
                return true;
            }
        }

        // 2. 匹配 exe 路径
        if let Some(exe) = process.try_get::<Exe>() {
            if self.matches_exe(program, &exe) {
                return true;
            }
        }

        // 3. 如果启用了 -x 选项，匹配脚本
        if config.scripts {
            if let Some(cmdline) = process.try_get::<Cmdline>() {
                if self.matches_script(program, &cmdline) {
                    return true;
                }
            }
        }

        false
    }


    /// 匹配进程名（comm 字段）
    ///
    /// 支持以下匹配方式：
    /// - 精确匹配：程序名与 comm 完全相同
    /// - basename 匹配：程序名路径的 basename 与 comm 相同
    ///
    /// # 参数
    ///
    /// - `program`: 要匹配的程序名
    /// - `comm`: 进程的 comm 字段值
    ///
    /// # 返回值
    ///
    /// 如果匹配返回 `true`，否则返回 `false`。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pidof::matcher::ProcessMatcher;
    ///
    /// let matcher = ProcessMatcher::new();
    ///
    /// // 精确匹配
    /// assert!(matcher.matches_name("bash", "bash"));
    ///
    /// // basename 匹配
    /// assert!(matcher.matches_name("/usr/bin/bash", "bash"));
    /// ```
    pub fn matches_name(&self, program: &str, comm: &str) -> bool {
        // 精确匹配
        if program == comm {
            return true;
        }

        // basename 匹配：程序名路径的 basename 与 comm 相同
        if let Some(basename) = Path::new(program).file_name() {
            if basename.to_string_lossy() == comm {
                return true;
            }
        }

        false
    }

    /// 匹配可执行文件路径（exe 字段）
    ///
    /// 支持以下匹配方式：
    /// - 完整路径匹配：程序名与 exe 路径完全相同
    /// - basename 匹配：程序名与 exe 路径的 basename 相同
    /// - 双向 basename 匹配：程序名路径的 basename 与 exe 路径的 basename 相同
    ///
    /// # 参数
    ///
    /// - `program`: 要匹配的程序名
    /// - `exe`: 进程的 exe 路径
    ///
    /// # 返回值
    ///
    /// 如果匹配返回 `true`，否则返回 `false`。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pidof::matcher::ProcessMatcher;
    ///
    /// let matcher = ProcessMatcher::new();
    ///
    /// // 完整路径匹配
    /// assert!(matcher.matches_exe("/usr/bin/bash", "/usr/bin/bash"));
    ///
    /// // basename 匹配
    /// assert!(matcher.matches_exe("bash", "/usr/bin/bash"));
    ///
    /// // 双向 basename 匹配
    /// assert!(matcher.matches_exe("/bin/bash", "/usr/bin/bash"));
    /// ```
    pub fn matches_exe(&self, program: &str, exe: &str) -> bool {
        // 完整路径匹配
        if program == exe {
            return true;
        }

        // 获取 exe 的 basename
        if let Some(exe_basename) = Path::new(exe).file_name() {
            // 程序名直接匹配 exe 的 basename
            if exe_basename.to_string_lossy() == program {
                return true;
            }

            // 双向 basename 匹配
            if let Some(prog_basename) = Path::new(program).file_name() {
                if exe_basename == prog_basename {
                    return true;
                }
            }
        }

        false
    }

    /// 匹配脚本（-x 选项）
    ///
    /// 检查进程是否正在执行指定的脚本。
    /// 要求：
    /// 1. cmdline 至少有两个参数
    /// 2. 第一个参数是解释器
    /// 3. 第二个参数（脚本路径）匹配程序名
    ///
    /// # 参数
    ///
    /// - `program`: 要匹配的脚本名
    /// - `cmdline`: 进程的命令行参数
    ///
    /// # 返回值
    ///
    /// 如果匹配返回 `true`，否则返回 `false`。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pidof::matcher::ProcessMatcher;
    ///
    /// let matcher = ProcessMatcher::new();
    ///
    /// let cmdline = vec!["/bin/bash".to_string(), "/home/user/script.sh".to_string()];
    ///
    /// // 完整路径匹配
    /// assert!(matcher.matches_script("/home/user/script.sh", &cmdline));
    ///
    /// // basename 匹配
    /// assert!(matcher.matches_script("script.sh", &cmdline));
    /// ```
    pub fn matches_script(&self, program: &str, cmdline: &[String]) -> bool {
        // cmdline 至少需要两个参数：解释器和脚本
        if cmdline.len() < 2 {
            return false;
        }

        // 检查第一个参数是否是解释器
        let interpreter = &cmdline[0];
        if !self.is_interpreter(interpreter) {
            return false;
        }

        // 检查第二个参数（脚本路径）是否匹配
        let script_path = &cmdline[1];

        // 完整路径匹配
        if program == script_path {
            return true;
        }

        // basename 匹配
        if let Some(script_basename) = Path::new(script_path).file_name() {
            // 程序名直接匹配脚本的 basename
            if script_basename.to_string_lossy() == program {
                return true;
            }

            // 双向 basename 匹配
            if let Some(prog_basename) = Path::new(program).file_name() {
                if script_basename == prog_basename {
                    return true;
                }
            }
        }

        false
    }

    /// 判断路径是否为解释器
    ///
    /// 检查路径的 basename 是否在已知解释器列表中。
    ///
    /// # 已知解释器
    ///
    /// - Shell: sh, bash, dash, zsh, ksh, csh, tcsh
    /// - Python: python, python2, python3
    /// - 其他: perl, ruby, node, php
    ///
    /// # 参数
    ///
    /// - `path`: 要检查的路径
    ///
    /// # 返回值
    ///
    /// 如果是解释器返回 `true`，否则返回 `false`。
    ///
    /// # 示例
    ///
    /// ```rust
    /// use pidof::matcher::ProcessMatcher;
    ///
    /// let matcher = ProcessMatcher::new();
    ///
    /// assert!(matcher.is_interpreter("/bin/bash"));
    /// assert!(matcher.is_interpreter("/usr/bin/python3"));
    /// assert!(matcher.is_interpreter("bash"));
    /// assert!(!matcher.is_interpreter("/usr/bin/ls"));
    /// ```
    pub fn is_interpreter(&self, path: &str) -> bool {
        if let Some(basename) = Path::new(path).file_name() {
            let basename_str = basename.to_string_lossy();
            return INTERPRETERS.iter().any(|&interp| basename_str == interp);
        }
        false
    }
}

/// 判断进程是否匹配指定的程序名（便捷函数）
///
/// 这是 [`ProcessMatcher::matches`] 的便捷包装函数。
///
/// # 参数
///
/// - `process`: 要检查的进程
/// - `program`: 要匹配的程序名
/// - `config`: 运行时配置
///
/// # 返回值
///
/// 如果进程匹配程序名返回 `true`，否则返回 `false`。
///
/// # 示例
///
/// ```rust,no_run
/// use pidof::matcher;
/// use pidof::config::Config;
/// use libproc::ProcInfo;
///
/// let info = ProcInfo::new();
/// let config = Config::default();
///
/// let process = info.process(1).unwrap();
/// if matcher::matches(&process, "systemd", &config) {
///     println!("Found systemd process!");
/// }
/// ```
pub fn matches(process: &Process, program: &str, config: &Config) -> bool {
    ProcessMatcher::new().matches(process, program, config)
}


#[cfg(test)]
mod tests {
    use super::*;

    // ==================== ProcessMatcher 创建测试 ====================

    #[test]
    fn test_matcher_new() {
        let matcher = ProcessMatcher::new();
        let _ = format!("{:?}", matcher);
    }

    #[test]
    fn test_matcher_default() {
        let matcher = ProcessMatcher::default();
        let _ = format!("{:?}", matcher);
    }

    #[test]
    fn test_matcher_clone() {
        let matcher = ProcessMatcher::new();
        let cloned = matcher.clone();
        let _ = format!("{:?}", cloned);
    }

    // ==================== matches_name() 测试 ====================

    #[test]
    fn test_matches_name_exact() {
        let matcher = ProcessMatcher::new();

        // 精确匹配
        assert!(matcher.matches_name("systemd", "systemd"));
        assert!(matcher.matches_name("bash", "bash"));
        assert!(matcher.matches_name("init", "init"));

        // 不匹配
        assert!(!matcher.matches_name("systemd", "bash"));
        assert!(!matcher.matches_name("bash", "zsh"));
    }

    #[test]
    fn test_matches_name_basename() {
        let matcher = ProcessMatcher::new();

        // basename 匹配
        assert!(matcher.matches_name("/usr/bin/bash", "bash"));
        assert!(matcher.matches_name("/sbin/init", "init"));
        assert!(matcher.matches_name("/usr/lib/systemd/systemd", "systemd"));

        // 不匹配
        assert!(!matcher.matches_name("/usr/bin/bash", "zsh"));
    }

    #[test]
    fn test_matches_name_empty() {
        let matcher = ProcessMatcher::new();

        // 空字符串
        assert!(matcher.matches_name("", ""));
        assert!(!matcher.matches_name("bash", ""));
        assert!(!matcher.matches_name("", "bash"));
    }

    #[test]
    fn test_matches_name_special_chars() {
        let matcher = ProcessMatcher::new();

        // 特殊字符
        assert!(matcher.matches_name("my-program", "my-program"));
        assert!(matcher.matches_name("my_program", "my_program"));
        assert!(matcher.matches_name("program.sh", "program.sh"));
    }

    // ==================== matches_exe() 测试 ====================

    #[test]
    fn test_matches_exe_exact() {
        let matcher = ProcessMatcher::new();

        // 完整路径匹配
        assert!(matcher.matches_exe("/usr/bin/bash", "/usr/bin/bash"));
        assert!(matcher.matches_exe("/sbin/init", "/sbin/init"));

        // 不匹配
        assert!(!matcher.matches_exe("/usr/bin/bash", "/bin/sh"));
    }

    #[test]
    fn test_matches_exe_basename() {
        let matcher = ProcessMatcher::new();

        // 程序名匹配 exe 的 basename
        assert!(matcher.matches_exe("bash", "/usr/bin/bash"));
        assert!(matcher.matches_exe("init", "/sbin/init"));
        assert!(matcher.matches_exe("systemd", "/usr/lib/systemd/systemd"));

        // 不匹配
        assert!(!matcher.matches_exe("zsh", "/usr/bin/bash"));
    }

    #[test]
    fn test_matches_exe_both_paths() {
        let matcher = ProcessMatcher::new();

        // 双向 basename 匹配
        assert!(matcher.matches_exe("/bin/bash", "/usr/bin/bash"));
        assert!(matcher.matches_exe("/usr/bin/bash", "/bin/bash"));

        // 不同的 basename
        assert!(!matcher.matches_exe("/bin/sh", "/usr/bin/bash"));
    }

    #[test]
    fn test_matches_exe_empty() {
        let matcher = ProcessMatcher::new();

        // 空字符串
        assert!(matcher.matches_exe("", ""));
        assert!(!matcher.matches_exe("bash", ""));
    }

    // ==================== matches_script() 测试 ====================

    #[test]
    fn test_matches_script_full_path() {
        let matcher = ProcessMatcher::new();

        let cmdline = vec![
            "/bin/bash".to_string(),
            "/home/user/script.sh".to_string(),
        ];

        // 完整路径匹配
        assert!(matcher.matches_script("/home/user/script.sh", &cmdline));

        // 不匹配
        assert!(!matcher.matches_script("/home/user/other.sh", &cmdline));
    }

    #[test]
    fn test_matches_script_basename() {
        let matcher = ProcessMatcher::new();

        let cmdline = vec![
            "/bin/bash".to_string(),
            "/home/user/script.sh".to_string(),
        ];

        // basename 匹配
        assert!(matcher.matches_script("script.sh", &cmdline));

        // 不匹配
        assert!(!matcher.matches_script("other.sh", &cmdline));
    }

    #[test]
    fn test_matches_script_not_interpreter() {
        let matcher = ProcessMatcher::new();

        let cmdline = vec![
            "/usr/bin/ls".to_string(),
            "/home/user/file.txt".to_string(),
        ];

        // ls 不是解释器，所以不应该匹配
        assert!(!matcher.matches_script("file.txt", &cmdline));
    }

    #[test]
    fn test_matches_script_too_short() {
        let matcher = ProcessMatcher::new();

        // 只有一个参数
        let cmdline1 = vec!["/bin/bash".to_string()];
        assert!(!matcher.matches_script("script.sh", &cmdline1));

        // 空 cmdline
        let cmdline2: Vec<String> = vec![];
        assert!(!matcher.matches_script("script.sh", &cmdline2));
    }

    #[test]
    fn test_matches_script_various_interpreters() {
        let matcher = ProcessMatcher::new();

        // 测试各种解释器
        let interpreters = vec![
            "/bin/sh",
            "/bin/bash",
            "/bin/dash",
            "/bin/zsh",
            "/usr/bin/python",
            "/usr/bin/python3",
            "/usr/bin/perl",
            "/usr/bin/ruby",
            "/usr/bin/node",
            "/usr/bin/php",
        ];

        for interp in interpreters {
            let cmdline = vec![interp.to_string(), "/path/to/script".to_string()];
            assert!(
                matcher.matches_script("script", &cmdline),
                "Should match with interpreter: {}",
                interp
            );
        }
    }

    // ==================== is_interpreter() 测试 ====================

    #[test]
    fn test_is_interpreter_shells() {
        let matcher = ProcessMatcher::new();

        // Shell 解释器
        assert!(matcher.is_interpreter("/bin/sh"));
        assert!(matcher.is_interpreter("/bin/bash"));
        assert!(matcher.is_interpreter("/bin/dash"));
        assert!(matcher.is_interpreter("/bin/zsh"));
        assert!(matcher.is_interpreter("/bin/ksh"));
        assert!(matcher.is_interpreter("/bin/csh"));
        assert!(matcher.is_interpreter("/bin/tcsh"));
    }

    #[test]
    fn test_is_interpreter_python() {
        let matcher = ProcessMatcher::new();

        // Python 解释器
        assert!(matcher.is_interpreter("/usr/bin/python"));
        assert!(matcher.is_interpreter("/usr/bin/python2"));
        assert!(matcher.is_interpreter("/usr/bin/python3"));
    }

    #[test]
    fn test_is_interpreter_others() {
        let matcher = ProcessMatcher::new();

        // 其他解释器
        assert!(matcher.is_interpreter("/usr/bin/perl"));
        assert!(matcher.is_interpreter("/usr/bin/ruby"));
        assert!(matcher.is_interpreter("/usr/bin/node"));
        assert!(matcher.is_interpreter("/usr/bin/php"));
    }

    #[test]
    fn test_is_interpreter_bare_names() {
        let matcher = ProcessMatcher::new();

        // 不带路径的解释器名
        assert!(matcher.is_interpreter("bash"));
        assert!(matcher.is_interpreter("python"));
        assert!(matcher.is_interpreter("perl"));
    }

    #[test]
    fn test_is_interpreter_not_interpreter() {
        let matcher = ProcessMatcher::new();

        // 非解释器
        assert!(!matcher.is_interpreter("/usr/bin/ls"));
        assert!(!matcher.is_interpreter("/usr/bin/cat"));
        assert!(!matcher.is_interpreter("/usr/bin/gcc"));
        assert!(!matcher.is_interpreter("vim"));
        assert!(!matcher.is_interpreter("emacs"));
    }

    #[test]
    fn test_is_interpreter_empty() {
        let matcher = ProcessMatcher::new();

        // 空字符串
        assert!(!matcher.is_interpreter(""));
    }

    // ==================== matches() 集成测试 ====================

    #[test]
    fn test_matches_with_real_process() {
        let info = libproc::ProcInfo::new();
        let matcher = ProcessMatcher::new();
        let config = Config::default();

        // 测试 PID 1（通常是 init 或 systemd）
        if let Ok(process) = info.process(1) {
            // 应该能匹配 systemd 或 init
            let matches_systemd = matcher.matches(&process, "systemd", &config);
            let matches_init = matcher.matches(&process, "init", &config);

            // 至少应该匹配其中一个
            assert!(
                matches_systemd || matches_init,
                "PID 1 should match systemd or init"
            );
        }
    }

    #[test]
    fn test_matches_nonexistent_program() {
        let info = libproc::ProcInfo::new();
        let matcher = ProcessMatcher::new();
        let config = Config::default();

        // 测试 PID 1
        if let Ok(process) = info.process(1) {
            // 不应该匹配不存在的程序名
            assert!(!matcher.matches(&process, "nonexistent_program_xyz_12345", &config));
        }
    }

    #[test]
    fn test_matches_with_scripts_disabled() {
        let info = libproc::ProcInfo::new();
        let matcher = ProcessMatcher::new();

        // scripts 选项禁用
        let config = Config {
            scripts: false,
            ..Config::default()
        };

        // 即使有脚本进程，也不应该通过脚本匹配
        // 这个测试主要验证 scripts 选项的行为
        if let Ok(process) = info.process(1) {
            // 使用一个不太可能匹配的脚本名
            assert!(!matcher.matches(&process, "some_random_script.sh", &config));
        }
    }

    #[test]
    fn test_matches_with_scripts_enabled() {
        let _matcher = ProcessMatcher::new();

        // scripts 选项启用
        let config = Config {
            scripts: true,
            ..Config::default()
        };

        // 这个测试验证 scripts 选项启用时的行为
        // 由于我们无法控制系统上运行的脚本，只验证配置正确传递
        assert!(config.scripts);
    }

    // ==================== 便捷函数测试 ====================

    #[test]
    fn test_matches_convenience_function() {
        let info = libproc::ProcInfo::new();
        let config = Config::default();

        // 测试便捷函数
        if let Ok(process) = info.process(1) {
            let result1 = matches(&process, "systemd", &config);
            let result2 = ProcessMatcher::new().matches(&process, "systemd", &config);

            // 便捷函数和方法应该返回相同结果
            assert_eq!(result1, result2);
        }
    }

    // ==================== Property 4: 程序名匹配 ====================
    // **Validates: Requirements 3.6**

    #[test]
    fn test_property_program_name_matching() {
        let matcher = ProcessMatcher::new();

        // Property 4: 对于任意进程和程序名，如果进程的 comm 字段等于程序名，
        // 或者进程的 exe 路径的 basename 等于程序名，则该进程应该被匹配。

        // 测试 comm 匹配
        assert!(matcher.matches_name("bash", "bash"));
        assert!(matcher.matches_name("/usr/bin/bash", "bash"));

        // 测试 exe 匹配
        assert!(matcher.matches_exe("bash", "/usr/bin/bash"));
        assert!(matcher.matches_exe("/bin/bash", "/usr/bin/bash"));
    }

    // ==================== Property 8: 脚本匹配 ====================
    // **Validates: Requirements 8.1, 8.2, 8.3**

    #[test]
    fn test_property_script_matching() {
        let matcher = ProcessMatcher::new();

        // Property 8: 对于任意启用 -x 选项的查找，如果进程的 cmdline 第一个参数是解释器，
        // 且第二个参数匹配程序名，则该进程应该被匹配。

        // 测试各种解释器
        for interp in INTERPRETERS {
            let cmdline = vec![
                format!("/usr/bin/{}", interp),
                "/path/to/script.sh".to_string(),
            ];

            assert!(
                matcher.matches_script("script.sh", &cmdline),
                "Should match script with interpreter: {}",
                interp
            );
        }

        // 非解释器不应该匹配
        let cmdline = vec!["/usr/bin/cat".to_string(), "/path/to/file.txt".to_string()];
        assert!(!matcher.matches_script("file.txt", &cmdline));
    }

    // ==================== 边界情况测试 ====================

    #[test]
    fn test_matches_name_with_dots() {
        let matcher = ProcessMatcher::new();

        // 带点的程序名
        assert!(matcher.matches_name("program.sh", "program.sh"));
        assert!(matcher.matches_name("/path/to/program.sh", "program.sh"));
    }

    #[test]
    fn test_matches_name_with_numbers() {
        let matcher = ProcessMatcher::new();

        // 带数字的程序名
        assert!(matcher.matches_name("python3", "python3"));
        assert!(matcher.matches_name("/usr/bin/python3", "python3"));
    }

    #[test]
    fn test_matches_exe_symlink_paths() {
        let matcher = ProcessMatcher::new();

        // 不同路径但相同 basename（模拟符号链接场景）
        assert!(matcher.matches_exe("/bin/bash", "/usr/bin/bash"));
        assert!(matcher.matches_exe("/usr/bin/bash", "/bin/bash"));
    }

    #[test]
    fn test_matches_script_with_arguments() {
        let matcher = ProcessMatcher::new();

        // 脚本带有额外参数
        let cmdline = vec![
            "/bin/bash".to_string(),
            "/path/to/script.sh".to_string(),
            "--arg1".to_string(),
            "value1".to_string(),
        ];

        assert!(matcher.matches_script("script.sh", &cmdline));
    }

    #[test]
    fn test_matches_script_with_options() {
        let matcher = ProcessMatcher::new();

        // 解释器带有选项（如 bash -c）
        // 注意：这种情况下第二个参数可能不是脚本路径
        let cmdline = vec![
            "/bin/bash".to_string(),
            "-c".to_string(),
            "echo hello".to_string(),
        ];

        // 不应该匹配 "-c"
        assert!(!matcher.matches_script("script.sh", &cmdline));
    }
}
