use crate::errors::{Error, Result};
use std::io::BufRead;

pub fn read_btime() -> Result<u64> {
    let file = std::fs::File::open("/proc/stat").map_err(|_| Error::Io)?;
    let reader = std::io::BufReader::new(file);
    parse_btime_reader(reader)
}

pub fn parse_btime_reader<R: BufRead>(reader: R) -> Result<u64> {
    for line in reader.lines() {
        let line = line.map_err(|_| Error::Io)?;
        if let Some(rest) = line.strip_prefix("btime ") {
            let v = rest.trim().parse::<u64>().map_err(|_| Error::Parse)?;
            return Ok(v);
        }
    }
    Err(Error::Parse)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_btime_ok() {
        let s = "cpu 0\nctxt 1\nbtime 1720000000\n";
        let cur = std::io::Cursor::new(s);
        let v = parse_btime_reader(cur).unwrap();
        assert_eq!(v, 1720000000);
    }

    #[test]
    fn parse_btime_err() {
        let s = "cpu 0\nctxt 1\n";
        let cur = std::io::Cursor::new(s);
        let e = parse_btime_reader(cur).unwrap_err();
        match e { Error::Parse => {}, _ => panic!() }
    }
}