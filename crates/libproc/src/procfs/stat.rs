use crate::errors::{Error, Result};
use std::io::BufRead;

pub fn read_btime() -> Result<u64> {
    let path = "/proc/stat";
    let file = std::fs::File::open(path).map_err(|e| Error::IoPath {
        source: e,
        path: path.to_string(),
    })?;
    let reader = std::io::BufReader::new(file);
    parse_btime_reader(reader)
}

pub fn parse_btime_reader<R: BufRead>(reader: R) -> Result<u64> {
    for line in reader.lines() {
        let line = line.map_err(|_| Error::Io)?;
        if let Some(rest) = line.strip_prefix("btime ") {
            let v = rest.trim().parse::<u64>().map_err(|e| Error::ParseField {
                field: "btime".to_string(),
                message: Some(e.to_string()),
            })?;
            return Ok(v);
        }
    }
    Err(Error::ParseField {
        field: "btime".to_string(),
        message: None,
    })
}
