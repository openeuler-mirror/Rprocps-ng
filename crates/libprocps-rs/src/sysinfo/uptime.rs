use crate::errors::{Error, Result};

#[derive(Clone, Debug, Default)]
pub struct Uptime {
    pub uptime_secs: f64,
    pub idle_secs: f64,
}

pub fn read_uptime() -> Result<Uptime> {
    let s = std::fs::read_to_string("/proc/uptime").map_err(|_| Error::Io)?;
    parse_uptime_str(&s)
}

pub fn read_container_uptime() -> Result<f64> {
    let mut hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) } as f64;
    if hz <= 0.0 { hz = 100.0; }
    if hz < 10.0 { hz = 100.0; }
    let stat = std::fs::read_to_string("/proc/1/stat").map_err(|_| Error::Io)?;
    let close = match stat.rfind(')') { Some(i) => i, None => return Err(Error::Parse) };
    let rest = stat[close + 1..].trim_start();
    let toks: Vec<&str> = rest.split_whitespace().collect();
    if toks.len() < 20 { return Err(Error::Parse); }
    let starttime_ticks = toks[19].parse::<u64>().map_err(|_| Error::Parse)?;
    let start_secs = (starttime_ticks as f64) / hz;
    let up = read_uptime()?;
    let elapsed = up.uptime_secs - start_secs;
    if elapsed < 0.0 { return Ok(0.0); }
    Ok(elapsed)
}

#[derive(Clone, Debug, Default)]
pub struct LoadAvg {
    pub av1: f64,
    pub av5: f64,
    pub av15: f64,
}

pub fn read_loadavg() -> Result<LoadAvg> {
    let s = std::fs::read_to_string("/proc/loadavg").map_err(|_| Error::Io)?;
    parse_loadavg_str(&s)
}

pub fn parse_uptime_str(s: &str) -> Result<Uptime> {
    let mut it = s.split_whitespace();
    let up = it.next().ok_or(Error::Parse)?;
    let id = it.next().ok_or(Error::Parse)?;
    let uptime_secs = up.parse::<f64>().map_err(|_| Error::Parse)?;
    let idle_secs = id.parse::<f64>().map_err(|_| Error::Parse)?;
    Ok(Uptime { uptime_secs, idle_secs })
}

pub fn parse_loadavg_str(s: &str) -> Result<LoadAvg> {
    let mut it = s.split_whitespace();
    let av1 = it.next().ok_or(Error::Parse)?.parse::<f64>().map_err(|_| Error::Parse)?;
    let av5 = it.next().ok_or(Error::Parse)?.parse::<f64>().map_err(|_| Error::Parse)?;
    let av15 = it.next().ok_or(Error::Parse)?.parse::<f64>().map_err(|_| Error::Parse)?;
    Ok(LoadAvg { av1, av5, av15 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_uptime() {
        let s = "123.45 67.89\n";
        let u = parse_uptime_str(s).unwrap();
        assert!((u.uptime_secs - 123.45).abs() < 1e-9);
        assert!((u.idle_secs - 67.89).abs() < 1e-9);
    }

    #[test]
    fn parse_loadavg() {
        let s = "0.10 0.20 0.30 2/100 12345\n";
        let l = parse_loadavg_str(s).unwrap();
        assert!((l.av1 - 0.10).abs() < 1e-9);
        assert!((l.av5 - 0.20).abs() < 1e-9);
        assert!((l.av15 - 0.30).abs() < 1e-9);
    }
}