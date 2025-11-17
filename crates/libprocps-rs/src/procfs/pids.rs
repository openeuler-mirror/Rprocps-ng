use crate::errors::{Error, Result};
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
}