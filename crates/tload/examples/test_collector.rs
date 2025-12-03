use tload::collector::LoadCollector;

fn main() {
    println!("=== 测试 tload LoadCollector ===\n");

    // 测试 1: 创建收集器
    println!("1. 创建负载收集器:");
    let collector = LoadCollector::new();
    println!("   ✓ 收集器创建成功\n");

    // 测试 2: 收集系统负载
    println!("2. 收集系统负载:");
    match collector.collect() {
        Ok(load) => {
            println!("   ✓ 收集成功:");
            println!("     - 1分钟负载:  {:.2}", load.one_min);
            println!("     - 5分钟负载:  {:.2}", load.five_min);
            println!("     - 15分钟负载: {:.2}", load.fifteen_min);
            println!("     - 采集时间:   {:?}", load.timestamp);
        }
        Err(e) => {
            println!("   ✗ 收集失败: {}", e);
        }
    }

    // 测试 3: 多次收集
    println!("\n3. 连续收集3次:");
    for i in 1..=3 {
        match collector.collect() {
            Ok(load) => {
                println!(
                    "   第{}次: {:.2} {:.2} {:.2}",
                    i, load.one_min, load.five_min, load.fifteen_min
                );
            }
            Err(e) => {
                println!("   第{}次失败: {}", i, e);
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }

    // 测试 4: 测试无效路径
    println!("\n4. 测试无效路径:");
    let invalid_collector = LoadCollector::with_path("/nonexistent/loadavg");
    match invalid_collector.collect() {
        Ok(_) => println!("   ✗ 应该失败但成功了"),
        Err(e) => println!("   ✓ 正确处理错误: {}", e),
    }

    println!("\n=== 测试完成 ===");
}
