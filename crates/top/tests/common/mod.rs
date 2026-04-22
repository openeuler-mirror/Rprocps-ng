use compat_test::Comparator;
use regex::Regex;

/// 清理动态数据以进行结构比较
pub fn sanitize_top_output(output: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    
    for line in output.lines() {
        let mut s = line.trim_end().to_string();
        
        if s.starts_with("top -") {
            s = Regex::new(r"top - .*? up .*?,\s+.*? users?,\s+load average: .*")
                .unwrap()
                .replace(&s, "top - [TIME] up [UPTIME], [USER] users, load average: [LOAD]")
                .to_string();
        } else if s.starts_with("Tasks:") || s.starts_with("Threads:") {
            s = Regex::new(r"(Tasks|Threads):\s*\d+\s*total,\s*\d+\s*running,\s*\d+\s*sleeping,\s*\d+\s*stopped,\s*\d+\s*zombie")
                .unwrap()
                .replace(&s, "$1: [TOTAL] total, [RUN] running, [SLP] sleeping, [STP] stopped, [ZMB] zombie")
                .to_string();
        } else if s.starts_with("%Cpu") {
            s = Regex::new(r"%Cpu.*:\s*[\d.]+\s*us,\s*[\d.]+\s*sy,\s*[\d.]+\s*ni,\s*[\d.]+\s*id,\s*[\d.]+\s*wa,\s*[\d.]+\s*hi,\s*[\d.]+\s*si,\s*[\d.]+\s*st")
                .unwrap()
                .replace(&s, "%Cpu(s): [US] us, [SY] sy, [NI] ni, [ID] id, [WA] wa, [HI] hi, [SI] si, [ST] st")
                .to_string();
        } else if s.starts_with("MiB Mem") || s.starts_with("KiB Mem") || s.starts_with("GiB Mem") {
            // 保留前面的单位 (KiB, MiB, GiB)
            s = Regex::new(r"([KMG]iB) Mem :\s*[\d.]+\s*total,\s*[\d.]+\s*free,\s*[\d.]+\s*used,\s*[\d.]+\s*buff/cache")
                .unwrap()
                .replace(&s, "$1 Mem : [TOT] total, [FRE] free, [USD] used, [BUF] buff/cache")
                .to_string();
        } else if s.starts_with("MiB Swap") || s.starts_with("KiB Swap") || s.starts_with("GiB Swap") {
            // 系统 top 在某些带 -1 参数的情况下会隐藏 Swap 行，
            // 为了比较结构的稳定性，我们忽略 Swap 行的比较
            continue;
        } else if s.is_empty() {
            // 空行保留
        } else if s.trim().starts_with("PID") {
            // 列头行，需要保留。去除多余的空格，避免宽度导致的差异
            s = s.split_whitespace().collect::<Vec<_>>().join(" ");
        } else {
            // 进程行跳过
            continue;
        }
        
        lines.push(s);
    }
    
    lines.join("\n")
}

/// 运行系统和我们的实现并比较输出结构
pub fn compare_top_structure(test_name: &str, args: &[&str]) {
    let comparator = Comparator::new("top");
    if !comparator.has_system_command() {
        println!("跳过测试: 系统没有 top 命令");
        return;
    }
    
    let our = std::process::Command::new(env!("CARGO_BIN_EXE_top"))
        .args(args)
        .output()
        .expect("Failed to execute our top");
    
    let system = std::process::Command::new("top")
        .args(args)
        .output()
        .expect("Failed to execute system top");
        
    assert_eq!(our.status.code(), system.status.code(), "Exit codes mismatch for {}", test_name);
    
    let our_stdout = String::from_utf8_lossy(&our.stdout);
    let system_stdout = String::from_utf8_lossy(&system.stdout);
    
    let our_sanitized = sanitize_top_output(&our_stdout);
    let system_sanitized = sanitize_top_output(&system_stdout);
    
    if our_sanitized != system_sanitized {
        println!("--- System Top (Sanitized) ---");
        println!("{}", system_sanitized);
        println!("--- Our Top (Sanitized) ---");
        println!("{}", our_sanitized);
        panic!("{} failed: Output structure mismatch", test_name);
    }
}
