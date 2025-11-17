use crate::errors::{Error, Result};
use std::io::BufRead;

pub fn read_btime() -> Result<u64> {
    let file = std::fs::File::open("/proc/stat").map_err(|_| Error::Io)?;
    let reader = std::io::BufReader::new(file);
    for line in reader.lines() {
        let line = line.map_err(|_| Error::Io)?;
        if let Some(rest) = line.strip_prefix("btime ") {
            let v = rest.trim().parse::<u64>().map_err(|_| Error::Parse)?;
            return Ok(v);
        }
    }
    Err(Error::Parse)
}