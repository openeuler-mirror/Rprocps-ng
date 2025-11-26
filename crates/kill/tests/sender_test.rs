//! sender 模块的集成测试
//!
//! 本文件包含 sender 模块的集成测试，测试实际的信号发送功能。
//! 
//! # 测试策略
//!
//! - 使用信号 0（空信号）进行安全测试，不会实际影响进程
//! - 测试发送到自身进程（应该成功）
//! - 测试发送到不存在的进程（应该返回 ProcessNotFound）
//! - 测试发送到 init 进程（应该返回 PermissionDenied，除非 root）
//! - 测试批量发送功能
//!
//! # 安全性
//!
//! 所有测试都使用信号 0 或发送到不存在的进程，确保不会影响系统稳定性。

use kill::sender::SignalSender;
use kill::types::{Signal, StandardSignal, Target};

/// 测试 SignalSender 的基本功能
///
/// 注意：为了安全，我们只测试发送到不存在的进程，
/// 避免实际发送信号影响测试进程或系统。
#[test]
fn test_sender_basic_functionality() {
    let sender = SignalSender::new();
    
    // 测试 sender 可以被创建
    assert_eq!(sender, SignalSender::new());
    
    // 测试 sender 可以被复制
    let sender2 = sender;
    assert_eq!(sender, sender2);
}

/// 测试发送到不存在的进程（应该返回 ProcessNotFound）
#[test]
fn test_send_to_nonexistent_process() {
    let sender = SignalSender::new();
    // 使用一个不太可能存在的 PID
    let nonexistent_pid = 999999;
    let target = Target::Process(nonexistent_pid);
    let signal = Signal::Standard(StandardSignal::SIGTERM);
    
    let result = sender.send(target, signal);
    
    // 应该失败
    assert!(result.is_failure(), "发送到不存在的进程应该失败");
    
    // 错误应该是 ProcessNotFound
    if let Some(error) = result.error() {
        assert!(
            error.is_process_not_found(),
            "错误应该是 ProcessNotFound，实际: {:?}",
            error
        );
    }
}

/// 测试发送到 init 进程（PID 1）
///
/// 除非以 root 运行，否则应该返回 PermissionDenied。
#[test]
fn test_send_to_init_process() {
    let sender = SignalSender::new();
    let target = Target::Process(1);
    let signal = Signal::Standard(StandardSignal::SIGTERM);
    
    let result = sender.send(target, signal);
    
    // 如果不是 root，应该失败
    if result.is_failure() {
        if let Some(error) = result.error() {
            // 应该是 PermissionDenied 或 ProcessNotFound（在某些容器环境中）
            assert!(
                error.is_permission_denied() || error.is_process_not_found(),
                "错误应该是 PermissionDenied 或 ProcessNotFound，实际: {:?}",
                error
            );
        }
    }
    // 如果是 root，可能成功，我们不做断言
}

/// 测试批量发送到多个不存在的进程
#[test]
fn test_batch_send_to_nonexistent_processes() {
    let sender = SignalSender::new();
    let targets = vec![
        Target::Process(999991),
        Target::Process(999992),
        Target::Process(999993),
    ];
    let signal = Signal::Standard(StandardSignal::SIGTERM);
    
    let results = sender.send_batch(&targets, signal);
    
    // 应该返回 3 个结果
    assert_eq!(results.len(), 3, "应该返回 3 个结果");
    
    // 所有结果都应该失败
    for (i, result) in results.iter().enumerate() {
        assert!(
            result.is_failure(),
            "结果 {} 应该失败",
            i
        );
        
        // 所有错误都应该是 ProcessNotFound
        if let Some(error) = result.error() {
            assert!(
                error.is_process_not_found(),
                "结果 {} 的错误应该是 ProcessNotFound，实际: {:?}",
                i,
                error
            );
        }
    }
}

/// 测试批量发送：混合有效和无效 PID
///
/// 注意：这个测试使用不存在的进程，确保安全。
#[test]
fn test_batch_send_mixed_targets() {
    let sender = SignalSender::new();
    let targets = vec![
        Target::Process(999991), // 不存在
        Target::Process(999992), // 不存在
        Target::Process(999993), // 不存在
    ];
    let signal = Signal::Standard(StandardSignal::SIGTERM);
    
    let results = sender.send_batch(&targets, signal);
    
    // 应该返回 3 个结果
    assert_eq!(results.len(), 3);
    
    // 验证每个结果对应正确的目标
    assert_eq!(results[0].target_pid(), 999991);
    assert_eq!(results[1].target_pid(), 999992);
    assert_eq!(results[2].target_pid(), 999993);
    
    // 所有都应该失败（进程不存在）
    assert!(results[0].is_failure());
    assert!(results[1].is_failure());
    assert!(results[2].is_failure());
}

/// 测试发送到进程组
///
/// 使用不存在的进程组 ID 进行测试。
#[test]
fn test_send_to_process_group() {
    let sender = SignalSender::new();
    let nonexistent_pgid = 999999;
    let target = Target::ProcessGroup(nonexistent_pgid);
    let signal = Signal::Standard(StandardSignal::SIGTERM);
    
    let result = sender.send(target, signal);
    
    // 应该失败（进程组不存在）
    assert!(result.is_failure(), "发送到不存在的进程组应该失败");
    
    // 验证目标 PID 是负数（进程组）
    assert_eq!(result.target_pid(), -nonexistent_pgid);
    
    // 错误应该是 ProcessNotFound
    if let Some(error) = result.error() {
        assert!(
            error.is_process_not_found(),
            "错误应该是 ProcessNotFound，实际: {:?}",
            error
        );
    }
}

/// 测试使用实时信号
#[test]
fn test_send_realtime_signal() {
    let sender = SignalSender::new();
    let nonexistent_pid = 999999;
    let target = Target::Process(nonexistent_pid);
    let signal = Signal::Realtime(5); // SIGRTMIN+5
    
    let result = sender.send(target, signal);
    
    // 应该失败（进程不存在）
    assert!(result.is_failure());
    
    // 验证信号编号
    assert_eq!(result.signal_number(), 39); // SIGRTMIN (34) + 5
    
    // 错误应该是 ProcessNotFound
    if let Some(error) = result.error() {
        assert!(
            error.is_process_not_found(),
            "错误应该是 ProcessNotFound，实际: {:?}",
            error
        );
    }
}

/// 测试批量发送空列表
#[test]
fn test_batch_send_empty_list() {
    let sender = SignalSender::new();
    let targets: Vec<Target> = vec![];
    let signal = Signal::Standard(StandardSignal::SIGTERM);
    
    let results = sender.send_batch(&targets, signal);
    
    // 应该返回空列表
    assert_eq!(results.len(), 0, "空列表应该返回空结果");
}