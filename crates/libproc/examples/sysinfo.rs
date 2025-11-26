//! 演示如何使用 V2 API 的 SysInfo 获取系统内存信息

use libproc::SysInfo;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== libproc V2 SysInfo 示例 ===\n");

    // 创建系统信息源
    let sysinfo = SysInfo::new();

    // 获取内存信息
    println!("读取内存信息...");
    let meminfo = sysinfo.meminfo()?;

    // 显示基本内存信息
    println!("\n【基本内存信息】");
    println!(
        "总内存:       {:>12} KiB ({:>8.2} GiB)",
        meminfo.mem_total,
        meminfo.mem_total as f64 / 1024.0 / 1024.0
    );
    println!(
        "空闲内存:     {:>12} KiB ({:>8.2} GiB)",
        meminfo.mem_free,
        meminfo.mem_free as f64 / 1024.0 / 1024.0
    );
    println!(
        "可用内存:     {:>12} KiB ({:>8.2} GiB)",
        meminfo.mem_available,
        meminfo.mem_available as f64 / 1024.0 / 1024.0
    );
    println!(
        "缓冲区:       {:>12} KiB ({:>8.2} GiB)",
        meminfo.buffers,
        meminfo.buffers as f64 / 1024.0 / 1024.0
    );
    println!(
        "缓存:         {:>12} KiB ({:>8.2} GiB)",
        meminfo.cached,
        meminfo.cached as f64 / 1024.0 / 1024.0
    );
    println!(
        "共享内存:     {:>12} KiB ({:>8.2} GiB)",
        meminfo.shmem,
        meminfo.shmem as f64 / 1024.0 / 1024.0
    );

    // 显示交换空间信息
    println!("\n【交换空间】");
    println!(
        "总交换空间:   {:>12} KiB ({:>8.2} GiB)",
        meminfo.swap_total,
        meminfo.swap_total as f64 / 1024.0 / 1024.0
    );
    println!(
        "空闲交换空间: {:>12} KiB ({:>8.2} GiB)",
        meminfo.swap_free,
        meminfo.swap_free as f64 / 1024.0 / 1024.0
    );
    println!(
        "已用交换空间: {:>12} KiB ({:>8.2} GiB)",
        meminfo.swap_total.saturating_sub(meminfo.swap_free),
        (meminfo.swap_total.saturating_sub(meminfo.swap_free)) as f64 / 1024.0 / 1024.0
    );

    // 显示提交内存信息
    println!("\n【提交内存】");
    println!(
        "提交限制:     {:>12} KiB ({:>8.2} GiB)",
        meminfo.commit_limit,
        meminfo.commit_limit as f64 / 1024.0 / 1024.0
    );
    println!(
        "已提交:       {:>12} KiB ({:>8.2} GiB)",
        meminfo.committed_as,
        meminfo.committed_as as f64 / 1024.0 / 1024.0
    );

    // 显示活跃/非活跃内存
    println!("\n【活跃/非活跃内存】");
    println!(
        "活跃内存:     {:>12} KiB ({:>8.2} GiB)",
        meminfo.active,
        meminfo.active as f64 / 1024.0 / 1024.0
    );
    println!(
        "非活跃内存:   {:>12} KiB ({:>8.2} GiB)",
        meminfo.inactive,
        meminfo.inactive as f64 / 1024.0 / 1024.0
    );

    // 显示大页信息（如果有）
    if meminfo.hugepages_total > 0 {
        println!("\n【大页】");
        println!("大页总数:     {:>12}", meminfo.hugepages_total);
        println!("大页空闲:     {:>12}", meminfo.hugepages_free);
        println!("大页大小:     {:>12} KiB", meminfo.hugepagesize);
    }

    // 显示 High/Low 内存（32位系统）
    if meminfo.high_total > 0 || meminfo.low_total > 0 {
        println!("\n【High/Low 内存】");
        println!("High 总内存:  {:>12} KiB", meminfo.high_total);
        println!("High 空闲:    {:>12} KiB", meminfo.high_free);
        println!("Low 总内存:   {:>12} KiB", meminfo.low_total);
        println!("Low 空闲:     {:>12} KiB", meminfo.low_free);
    }

    // 测试缓存功能
    println!("\n【缓存测试】");
    println!("第一次读取完成，数据已缓存");
    println!(
        "缓存状态: {}",
        if sysinfo.has_cache() {
            "有缓存"
        } else {
            "无缓存"
        }
    );

    // 第二次读取（使用缓存）
    let meminfo2 = sysinfo.meminfo()?;
    println!("第二次读取（使用缓存）");
    println!(
        "总内存一致性检查: {}",
        if meminfo.mem_total == meminfo2.mem_total {
            "✓ 通过"
        } else {
            "✗ 失败"
        }
    );

    // 清除缓存
    sysinfo.clear_cache();
    println!("缓存已清除");
    println!(
        "缓存状态: {}",
        if sysinfo.has_cache() {
            "有缓存"
        } else {
            "无缓存"
        }
    );

    // 第三次读取（重新读取）
    let meminfo3 = sysinfo.meminfo()?;
    println!("第三次读取（重新读取文件）");
    println!(
        "缓存状态: {}",
        if sysinfo.has_cache() {
            "有缓存"
        } else {
            "无缓存"
        }
    );
    println!("总内存: {} KiB", meminfo3.mem_total);

    println!("\n=== 示例完成 ===");

    Ok(())
}
