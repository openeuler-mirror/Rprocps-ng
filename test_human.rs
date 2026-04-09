fn format_human_value_float(value: f64, suffix: &str) -> String {
    if value < 10.0 {
        format!("{:.1}{}", value, suffix)
    } else {
        format!("{:.0}{}", value.floor(), suffix)
    }
}

fn format_human_value_int(bytes: u64, divisor: u64, suffix: &str) -> String {
    let value_times_100 = (bytes as u128 * 100) / (divisor as u128);
    if value_times_100 < 1000 {
        let mut rounded_times_10 = (value_times_100 + 5) / 10;
        // Wait, what if float rounding rounds to even? 
        // e.g., 1.25 -> 1.2 or 1.3? Rust {:.1} for 1.25 is 1.2, 1.35 is 1.4
        format!("{}.{}{}", rounded_times_10 / 10, rounded_times_10 % 10, suffix)
    } else {
        format!("{}{}", bytes / divisor, suffix)
    }
}

fn main() {
    for bytes in [9950, 9949, 1024, 1536, 10000, 15360, 9999, 1000] {
        let f = format_human_value_float(bytes as f64 / 1000.0, "K");
        let i = format_human_value_int(bytes, 1000, "K");
        println!("{} -> f: {}, i: {}", bytes, f, i);
    }
}
