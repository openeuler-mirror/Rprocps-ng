static HZ: std::sync::OnceLock<f64> = std::sync::OnceLock::new();

pub fn hz() -> f64 {
    *HZ.get_or_init(|| {
        let mut v = unsafe { libc::sysconf(libc::_SC_CLK_TCK) } as f64;
        if v <= 0.0 {
            v = 100.0;
        }
        if v < 10.0 {
            v = 100.0;
        }
        v
    })
}

pub fn pagesize() -> usize {
    unsafe {
        let ps = libc::sysconf(libc::_SC_PAGESIZE);
        if ps <= 0 {
            4096
        } else {
            ps as usize
        }
    }
}
