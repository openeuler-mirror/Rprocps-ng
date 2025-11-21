//! 文件访问便捷封装（对应上游 `fileutils.*` 的现代化替代）

use libproc::errors::{Error, Result};

pub fn read_to_string(path: &str) -> Result<String> {
    std::fs::read_to_string(path).map_err(|e| Error::IoPath {
        source: e,
        path: path.to_string(),
    })
}

