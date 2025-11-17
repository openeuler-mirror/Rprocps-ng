use crate::errors::{Error, Result};
use crate::compat;
use std::path::PathBuf;

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Process {
    pub pid: i32,
}

pub fn list_pids() -> Result<Vec<i32>> {
    let rd = std::fs::read_dir("/proc").map_err(|_| Error::Io)?;
    let mut v: Vec<i32> = Vec::new();
    for ent in rd {
        let ent = ent.map_err(|_| Error::Io)?;
        let ft = ent.file_type().map_err(|_| Error::Io)?;
        if !ft.is_dir() { continue; }
        let name = ent.file_name();
        let s = name.to_string_lossy();
        if let Some(pid) = parse_pid_name(&s) { v.push(pid); }
    }
    v.sort_unstable();
    Ok(v)
}

pub fn processes() -> Result<Vec<Process>> {
    let pids = list_pids()?;
    Ok(pids.into_iter().map(|pid| Process { pid }).collect())
}

impl Process {
    fn base(&self) -> PathBuf { PathBuf::from(format!("/proc/{}", self.pid)) }

    pub fn read_comm(&self) -> Result<String> {
        let s = std::fs::read_to_string(self.base().join("comm")).map_err(|_| Error::Io)?;
        Ok(parse_comm_str(&s))
    }

    pub fn read_stat(&self) -> Result<String> {
        let s = std::fs::read_to_string(self.base().join("stat")).map_err(|_| Error::Io)?;
        Ok(s)
    }

    pub fn read_status(&self) -> Result<String> {
        let s = std::fs::read_to_string(self.base().join("status")).map_err(|_| Error::Io)?;
        Ok(s)
    }

    pub fn read_cmdline(&self) -> Result<Vec<String>> {
        let b = std::fs::read(self.base().join("cmdline")).map_err(|_| Error::Io)?;
        Ok(parse_cmdline_bytes(&b))
    }
}

pub fn parse_cmdline_bytes(b: &[u8]) -> Vec<String> {
    if b.is_empty() { return Vec::new(); }
    let mut parts: Vec<String> = Vec::new();
    let mut start: usize = 0;
    for i in 0..b.len() {
        if b[i] == 0 {
            if i > start {
                parts.push(String::from_utf8_lossy(&b[start..i]).to_string());
            }
            start = i + 1;
        }
    }
    if start < b.len() {
        parts.push(String::from_utf8_lossy(&b[start..]).to_string());
    }
    parts
}

pub fn parse_comm_str(s: &str) -> String {
    s.trim_end_matches('\n').to_string()
}

pub fn parse_pid_name(s: &str) -> Option<i32> {
    match s.parse::<i32>() { Ok(pid) => Some(pid), Err(_) => None }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PidItem {
    Pid,
    TtyNr,
    UtimeTicks,
    StimeTicks,
    StarttimeTicks,
    Comm,
    Cmdline,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FetchType {
    Next,
}

#[derive(Clone, Debug, Default)]
pub struct PidsInfo {
    pub items: Vec<PidItem>,
    pub pids: Vec<i32>,
    pub idx: usize,
}

#[derive(Clone, Debug, Default)]
pub struct PidsStack {
    pub pid: i32,
    pub tty_nr: Option<i32>,
    pub utime_ticks: Option<u64>,
    pub stime_ticks: Option<u64>,
    pub starttime_ticks: Option<u64>,
    pub comm: Option<String>,
    pub cmdline: Option<Vec<String>>,
    pub time_fmt: Option<String>,
    pub tty_name: Option<String>,
}

pub fn pids_new(items: &[PidItem]) -> PidsInfo {
    let pids = match list_pids() { Ok(v) => v, Err(_) => Vec::new() };
    PidsInfo { items: items.to_vec(), pids, idx: 0 }
}

pub fn pids_get(info: &mut PidsInfo, fetch: FetchType) -> Option<PidsStack> {
    match fetch {
        FetchType::Next => {
            if info.idx >= info.pids.len() { return None; }
            let pid = info.pids[info.idx];
            info.idx += 1;
            let mut st = PidsStack { pid, ..Default::default() };
            let need_stat = info.items.iter().any(|i| matches!(i, PidItem::TtyNr | PidItem::UtimeTicks | PidItem::StimeTicks | PidItem::StarttimeTicks));
            if need_stat {
                if let Ok(si) = read_proc_stat(pid) {
                    if info.items.iter().any(|i| matches!(i, PidItem::TtyNr)) { st.tty_nr = Some(si.tty_nr); }
                    if info.items.iter().any(|i| matches!(i, PidItem::UtimeTicks)) { st.utime_ticks = Some(si.utime_ticks); }
                    if info.items.iter().any(|i| matches!(i, PidItem::StimeTicks)) { st.stime_ticks = Some(si.stime_ticks); }
                    if info.items.iter().any(|i| matches!(i, PidItem::StarttimeTicks)) { st.starttime_ticks = Some(si.starttime_ticks); }
                    if info.items.iter().any(|i| matches!(i, PidItem::UtimeTicks | PidItem::StimeTicks)) {
                        let ut = st.utime_ticks.unwrap_or(0);
                        let stt = st.stime_ticks.unwrap_or(0);
                        st.time_fmt = Some(compat::format_cputime_ticks(ut, stt));
                    }
                    if info.items.iter().any(|i| matches!(i, PidItem::TtyNr)) {
                        if let Ok(name) = read_proc_tty_name(pid) { st.tty_name = name; }
                    }
                }
            }
            if info.items.iter().any(|i| matches!(i, PidItem::Comm)) {
                if let Ok(c) = read_proc_comm(pid) { st.comm = Some(c); }
            }
            if info.items.iter().any(|i| matches!(i, PidItem::Cmdline)) {
                if let Ok(v) = read_proc_cmdline(pid) { st.cmdline = Some(v); }
            }
            if info.items.iter().any(|i| matches!(i, PidItem::Pid)) {
                let _ = st.pid;
            }
            Some(st)
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct StatInfo {
    pub tty_nr: i32,
    pub utime_ticks: u64,
    pub stime_ticks: u64,
    pub starttime_ticks: u64,
}

pub fn read_proc_stat(pid: i32) -> Result<StatInfo> {
    let s = std::fs::read_to_string(format!("/proc/{}/stat", pid)).map_err(|_| Error::Io)?;
    parse_stat_str(&s)
}

pub fn parse_stat_str(s: &str) -> Result<StatInfo> {
    let close = match s.rfind(')') { Some(i) => i, None => return Err(Error::Parse) };
    let rest = s[close + 1..].trim_start();
    let toks: Vec<&str> = rest.split_whitespace().collect();
    if toks.len() < 20 { return Err(Error::Parse); }
    let tty_nr = toks[4].parse::<i32>().map_err(|_| Error::Parse)?;
    let utime_ticks = toks[11].parse::<u64>().map_err(|_| Error::Parse)?;
    let stime_ticks = toks[12].parse::<u64>().map_err(|_| Error::Parse)?;
    let starttime_ticks = toks[19].parse::<u64>().map_err(|_| Error::Parse)?;
    Ok(StatInfo { tty_nr, utime_ticks, stime_ticks, starttime_ticks })
}

pub fn read_proc_status(pid: i32) -> Result<String> {
    let s = std::fs::read_to_string(format!("/proc/{}/status", pid)).map_err(|_| Error::Io)?;
    Ok(s)
}

pub fn read_proc_statm(pid: i32) -> Result<String> {
    let s = std::fs::read_to_string(format!("/proc/{}/statm", pid)).map_err(|_| Error::Io)?;
    Ok(s)
}

pub fn read_proc_cmdline(pid: i32) -> Result<Vec<String>> {
    let b = std::fs::read(format!("/proc/{}/cmdline", pid)).map_err(|_| Error::Io)?;
    Ok(parse_cmdline_bytes(&b))
}

pub fn read_proc_comm(pid: i32) -> Result<String> {
    let s = std::fs::read_to_string(format!("/proc/{}/comm", pid)).map_err(|_| Error::Io)?;
    Ok(parse_comm_str(&s))
}

pub fn read_proc_tty_name(pid: i32) -> Result<Option<String>> {
    let link = format!("/proc/{}/fd/0", pid);
    match std::fs::read_link(&link) {
        Ok(p) => {
            let s = p.to_string_lossy();
            if s.starts_with("/dev/") { Ok(Some(s.to_string())) } else { Ok(None) }
        }
        Err(_) => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_cmdline_basic() {
        let b = b"/usr/bin/bash\0-c\0echo hello\0";
        let v = parse_cmdline_bytes(b);
        assert_eq!(v, vec!["/usr/bin/bash", "-c", "echo hello"]);
    }

    #[test]
    fn parse_cmdline_empty() {
        let b: &[u8] = b"";
        let v = parse_cmdline_bytes(b);
        assert!(v.is_empty());
    }

    #[test]
    fn parse_cmdline_no_trailing_nul() {
        let b = b"python3\0script.py";
        let v = parse_cmdline_bytes(b);
        assert_eq!(v, vec!["python3", "script.py"]);
    }

    #[test]
    fn parse_cmdline_consecutive_nuls() {
        let b = b"bash\0\0\0-c\0\0echo\0\0";
        let v = parse_cmdline_bytes(b);
        assert_eq!(v, vec!["bash", "-c", "echo"]);
    }

    #[test]
    fn parse_comm_trim_newline() {
        let s = "nginx\n";
        let t = parse_comm_str(s);
        assert_eq!(t, "nginx");
    }

    #[test]
    fn parse_pid_name_valid_and_invalid() {
        assert_eq!(parse_pid_name("123"), Some(123));
        assert_eq!(parse_pid_name("self"), None);
        assert_eq!(parse_pid_name("thread-self"), None);
        assert_eq!(parse_pid_name("010"), Some(10));
    }

    #[test]
    fn parse_stat_str_basic() {
        let s = "1 (my (prog)) S 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22";
        let si = parse_stat_str(s).unwrap();
        assert_eq!(si.tty_nr, 7);
        assert_eq!(si.utime_ticks, 14);
        assert_eq!(si.stime_ticks, 15);
        assert_eq!(si.starttime_ticks, 22);
    }

    #[test]
    fn parse_stat_str_error_on_short() {
        let s = "1 (bash) S 4 5 6";
        let e = parse_stat_str(s).unwrap_err();
        match e { Error::Parse => {}, _ => panic!() }
    }
}