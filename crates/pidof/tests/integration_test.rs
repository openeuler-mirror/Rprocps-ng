//! pidof 集成测试

use std::process::Command;
use std::path::PathBuf;

/// 获取 pidof 二进制路径
fn pidof_bin() -> PathBuf {
    // 使用 cargo 的环境变量来定位二进制文件
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.pop(); // 从 pidof 目录到 crates
    path.pop(); // 从 crates 到项目根目录
    path.push("target");
    path.push("debug");
    path.push("pidof");
    path
}

#[test]
fn test_help_option() {
    let output = Command::new(pidof_bin())
        .arg("--help")
        .output()
        .expect("Failed to execute pidof");
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Usage: pidof"));
    assert!(stdout.contains("--single-shot"));
    assert!(stdout.contains("--check-root"));
}

#[test]
fn test_version_option() {
    let output = Command::new(pidof_bin())
        .arg("--version")
        .output()
        .expect("Failed to execute pidof");
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("pidof"));
    assert!(stdout.contains("procps-ng"));
}

#[test]
fn test_find_init_process() {
    // 查找 systemd 或 init (PID 1)
    let output = Command::new(pidof_bin())
        .arg("systemd")
        .output()
        .expect("Failed to execute pidof");
    
    if !output.status.success() {
        // 如果 systemd 不存在，尝试 init
        let output = Command::new(pidof_bin())
            .arg("init")
            .output()
            .expect("Failed to execute pidof");
        
        assert!(output.status.success());
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.contains("1"));
    } else {
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.contains("1"));
    }
}

#[test]
fn test_nonexistent_process() {
    let output = Command::new(pidof_bin())
        .arg("nonexistent_program_xyz_12345")
        .output()
        .expect("Failed to execute pidof");
    
    // 应该返回退出码 1（未找到）
    assert_eq!(output.status.code(), Some(1));
    
    // 输出应该为空
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.trim().is_empty());
}

#[test]
fn test_single_shot_option() {
    let output = Command::new(pidof_bin())
        .args(&["-s", "systemd"])
        .output()
        .expect("Failed to execute pidof");
    
    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let pids: Vec<&str> = stdout.trim().split_whitespace().collect();
        
        // single-shot 应该只返回一个 PID
        assert_eq!(pids.len(), 1);
        assert_eq!(pids[0], "1");
    }
}

#[test]
fn test_quiet_option() {
    let output = Command::new(pidof_bin())
        .args(&["-q", "systemd"])
        .output()
        .expect("Failed to execute pidof");
    
    // quiet 模式应该没有输出
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.is_empty());
    
    // 但退出码应该是 0（找到了）
    assert!(output.status.success());
}

#[test]
fn test_custom_separator() {
    // 查找可能有多个实例的进程
    let output = Command::new(pidof_bin())
        .args(&["-S", ",", "bash"])
        .output()
        .expect("Failed to execute pidof");
    
    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        
        // 如果找到多个，应该用逗号分隔
        if stdout.contains(",") {
            assert!(stdout.contains(","));
            assert!(!stdout.contains(" "));
        }
    }
}

#[test]
fn test_omit_pid_option() {
    // 先找到所有 bash 进程
    let output1 = Command::new(pidof_bin())
        .arg("bash")
        .output()
        .expect("Failed to execute pidof");
    
    if output1.status.success() {
        let stdout1 = String::from_utf8_lossy(&output1.stdout);
        let pids1: Vec<&str> = stdout1.trim().split_whitespace().collect();
        
        if pids1.len() > 1 {
            // 忽略第一个 PID
            let omit_pid = pids1[0];
            
            let output2 = Command::new(pidof_bin())
                .args(&["-o", omit_pid, "bash"])
                .output()
                .expect("Failed to execute pidof");
            
            if output2.status.success() {
                let stdout2 = String::from_utf8_lossy(&output2.stdout);
                
                // 结果中不应该包含被忽略的 PID
                assert!(!stdout2.contains(omit_pid));
            }
        }
    }
}

#[test]
fn test_invalid_option() {
    let output = Command::new(pidof_bin())
        .arg("--invalid-option")
        .output()
        .expect("Failed to execute pidof");
    
    // 应该返回退出码 2（语法错误）
    assert_eq!(output.status.code(), Some(2));
    
    // stderr 应该包含错误消息
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("invalid option") || stderr.contains("unrecognized"));
}

#[test]
fn test_missing_program_name() {
    let output = Command::new(pidof_bin())
        .output()
        .expect("Failed to execute pidof");
    
    // 应该返回退出码 2（语法错误）
    assert_eq!(output.status.code(), Some(2));
    
    // stderr 应该包含使用说明
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Usage") || stderr.contains("required"));
}

#[test]
fn test_multiple_programs() {
    let output = Command::new(pidof_bin())
        .args(&["systemd", "init"])
        .output()
        .expect("Failed to execute pidof");
    
    // 应该找到至少一个（PID 1）
    assert!(output.status.success());
    
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("1"));
}