//! 文件访问便捷封装（对应上游 `fileutils.*` 的现代化替代）

use std::io;

pub fn read_to_string(path: &str) -> io::Result<String> {
    std::fs::read_to_string(path)
}
