//! Slab 缓存信息解析模块
//!
//! 提供 /proc/slabinfo 文件的解析功能。
//!
//! # 示例
//!
//! ```rust,no_run
//! use libproc::slabinfo::read_slabinfo;
//!
//! let slabs = read_slabinfo().expect("无法读取 slabinfo");
//! for slab in slabs {
//!     println!("{}: {} 个对象", slab.name, slab.num_objs);
//! }
//! ```

use std::fs;
use std::io;
use std::path::Path;

use crate::error::{Error, Result};

/// Slab 缓存信息
///
/// 表示 /proc/slabinfo 中的一行数据，包含单个 slab 缓存的详细信息。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SlabInfo {
    /// 缓存名称
    pub name: String,
    /// 活跃对象数
    pub active_objs: u64,
    /// 对象总数
    pub num_objs: u64,
    /// 对象大小（字节）
    pub obj_size: u64,
    /// 每 slab 对象数
    pub objs_per_slab: u64,
    /// 每 slab 页数
    pub pages_per_slab: u64,
    /// 活跃 slab 数
    pub active_slabs: u64,
    /// slab 总数
    pub num_slabs: u64,
}

/// 读取 /proc/slabinfo 并解析为 SlabInfo 列表
///
/// # 返回值
///
/// 成功时返回 SlabInfo 列表，失败时返回错误。
///
/// # 错误
///
/// - 如果 /proc/slabinfo 不存在或无法读取，返回 I/O 错误
/// - 如果文件格式不符合预期，返回解析错误
///
/// # 示例
///
/// ```rust,no_run
/// use libproc::slabinfo::read_slabinfo;
///
/// match read_slabinfo() {
///     Ok(slabs) => println!("找到 {} 个 slab 缓存", slabs.len()),
///     Err(e) => eprintln!("错误: {}", e),
/// }
/// ```
pub fn read_slabinfo() -> Result<Vec<SlabInfo>> {
    read_slabinfo_from("/proc/slabinfo")
}

/// 从指定路径读取 slabinfo
///
/// 此函数主要用于测试，允许从任意文件读取 slabinfo 格式的数据。
///
/// # 参数
///
/// * `path` - 要读取的文件路径
///
/// # 返回值
///
/// 成功时返回 SlabInfo 列表，失败时返回错误。
pub fn read_slabinfo_from<P: AsRef<Path>>(path: P) -> Result<Vec<SlabInfo>> {
    let content = fs::read_to_string(path.as_ref()).map_err(|e| {
        if e.kind() == io::ErrorKind::PermissionDenied {
            Error::PermissionDenied {
                path: path.as_ref().display().to_string(),
            }
        } else {
            Error::Io(e)
        }
    })?;

    parse_slabinfo(&content)
}

/// 解析 slabinfo 内容
///
/// /proc/slabinfo 格式（版本 2.1）：
/// ```text
/// slabinfo - version: 2.1
/// # name            <active_objs> <num_objs> <objsize> <objperslab> <pagesperslab> : tunables ...
/// kmalloc-8192         123       150      8192        4        8 : tunables    0    0    0 : slabdata     38     38      0
/// ```
fn parse_slabinfo(content: &str) -> Result<Vec<SlabInfo>> {
    let mut slabs = Vec::new();
    let mut lines = content.lines();

    // 跳过版本行
    let version_line = lines.next();
    if let Some(line) = version_line {
        if !line.starts_with("slabinfo - version:") {
            return Err(Error::ParseError {
                field: "version".to_string(),
                message: "无效的 slabinfo 版本头".to_string(),
            });
        }
    } else {
        // 空文件
        return Ok(slabs);
    }

    // 跳过标题行（以 # 开头）
    for line in lines {
        let line = line.trim();

        // 跳过空行和注释行
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        // 解析数据行
        match parse_slab_line(line) {
            Ok(slab) => slabs.push(slab),
            Err(e) => {
                // 跳过无法解析的行，但记录错误
                // 在生产环境中可能需要更严格的处理
                eprintln!("警告: 跳过无法解析的行: {}", e);
            }
        }
    }

    Ok(slabs)
}

/// 解析单行 slab 数据
///
/// 格式：name <active_objs> <num_objs> <objsize> <objperslab> <pagesperslab> : tunables ...
fn parse_slab_line(line: &str) -> Result<SlabInfo> {
    // 分割 tunables 部分
    let main_part = line.split(':').next().unwrap_or(line);
    let parts: Vec<&str> = main_part.split_whitespace().collect();

    if parts.len() < 6 {
        return Err(Error::ParseError {
            field: "slab_line".to_string(),
            message: format!("字段数量不足: 期望至少 6 个，实际 {}", parts.len()),
        });
    }

    let name = parts[0].to_string();

    let active_objs = parse_u64(parts[1], "active_objs")?;
    let num_objs = parse_u64(parts[2], "num_objs")?;
    let obj_size = parse_u64(parts[3], "obj_size")?;
    let objs_per_slab = parse_u64(parts[4], "objs_per_slab")?;
    let pages_per_slab = parse_u64(parts[5], "pages_per_slab")?;

    // 计算 active_slabs 和 num_slabs
    // 这些值在 slabinfo 的 slabdata 部分，但我们需要从 tunables 后面获取
    // 格式: ... : tunables <...> : slabdata <active_slabs> <num_slabs> <...>
    let (active_slabs, num_slabs) = parse_slabdata(line)?;

    Ok(SlabInfo {
        name,
        active_objs,
        num_objs,
        obj_size,
        objs_per_slab,
        pages_per_slab,
        active_slabs,
        num_slabs,
    })
}

/// 解析 slabdata 部分获取 active_slabs 和 num_slabs
fn parse_slabdata(line: &str) -> Result<(u64, u64)> {
    // 查找 "slabdata" 关键字
    if let Some(pos) = line.find("slabdata") {
        let slabdata_part = &line[pos + "slabdata".len()..];
        let parts: Vec<&str> = slabdata_part.split_whitespace().collect();

        if parts.len() >= 2 {
            let active_slabs = parse_u64(parts[0], "active_slabs")?;
            let num_slabs = parse_u64(parts[1], "num_slabs")?;
            return Ok((active_slabs, num_slabs));
        }
    }

    // 如果没有 slabdata 部分，返回 0
    Ok((0, 0))
}

/// 解析 u64 值
fn parse_u64(s: &str, field: &str) -> Result<u64> {
    s.parse::<u64>().map_err(|_| Error::ParseError {
        field: field.to_string(),
        message: format!("无法解析为数字: '{}'", s),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试正常解析
    #[test]
    fn test_parse_slabinfo_normal() {
        let content = r#"slabinfo - version: 2.1
# name            <active_objs> <num_objs> <objsize> <objperslab> <pagesperslab> : tunables <limit> <batchcount> <sharedfactor> : slabdata <active_slabs> <num_slabs> <sharedavail>
kmalloc-8192         123       150      8192        4        8 : tunables    0    0    0 : slabdata     38     40      0
kmalloc-4096         456       500      4096        8        8 : tunables    0    0    0 : slabdata     63     65      0
dentry              1000      1200       192       21        1 : tunables    0    0    0 : slabdata     58     60      0
"#;

        let slabs = parse_slabinfo(content).expect("解析失败");
        assert_eq!(slabs.len(), 3);

        // 验证第一个 slab
        assert_eq!(slabs[0].name, "kmalloc-8192");
        assert_eq!(slabs[0].active_objs, 123);
        assert_eq!(slabs[0].num_objs, 150);
        assert_eq!(slabs[0].obj_size, 8192);
        assert_eq!(slabs[0].objs_per_slab, 4);
        assert_eq!(slabs[0].pages_per_slab, 8);
        assert_eq!(slabs[0].active_slabs, 38);
        assert_eq!(slabs[0].num_slabs, 40);

        // 验证第二个 slab
        assert_eq!(slabs[1].name, "kmalloc-4096");
        assert_eq!(slabs[1].active_objs, 456);
        assert_eq!(slabs[1].num_objs, 500);

        // 验证第三个 slab
        assert_eq!(slabs[2].name, "dentry");
        assert_eq!(slabs[2].active_objs, 1000);
        assert_eq!(slabs[2].num_objs, 1200);
    }

    /// 测试空文件处理
    #[test]
    fn test_parse_slabinfo_empty() {
        let content = "";
        let slabs = parse_slabinfo(content).expect("解析失败");
        assert!(slabs.is_empty());
    }

    /// 测试只有版本头的文件
    #[test]
    fn test_parse_slabinfo_header_only() {
        let content = r#"slabinfo - version: 2.1
# name            <active_objs> <num_objs> <objsize> <objperslab> <pagesperslab> : tunables <limit> <batchcount> <sharedfactor> : slabdata <active_slabs> <num_slabs> <sharedavail>
"#;

        let slabs = parse_slabinfo(content).expect("解析失败");
        assert!(slabs.is_empty());
    }

    /// 测试格式错误处理 - 无效版本头
    #[test]
    fn test_parse_slabinfo_invalid_version() {
        let content = "invalid header\nsome data";
        let result = parse_slabinfo(content);
        assert!(result.is_err());

        if let Err(Error::ParseError { field, .. }) = result {
            assert_eq!(field, "version");
        } else {
            panic!("期望 ParseError");
        }
    }

    /// 测试 SlabInfo 默认值
    #[test]
    fn test_slabinfo_default() {
        let slab = SlabInfo::default();
        assert_eq!(slab.name, "");
        assert_eq!(slab.active_objs, 0);
        assert_eq!(slab.num_objs, 0);
        assert_eq!(slab.obj_size, 0);
        assert_eq!(slab.objs_per_slab, 0);
        assert_eq!(slab.pages_per_slab, 0);
        assert_eq!(slab.active_slabs, 0);
        assert_eq!(slab.num_slabs, 0);
    }

    /// 测试单行解析
    #[test]
    fn test_parse_slab_line() {
        let line =
            "kmalloc-256         100       120       256       16        1 : tunables    0    0    0 : slabdata      8     10      0";
        let slab = parse_slab_line(line).expect("解析失败");

        assert_eq!(slab.name, "kmalloc-256");
        assert_eq!(slab.active_objs, 100);
        assert_eq!(slab.num_objs, 120);
        assert_eq!(slab.obj_size, 256);
        assert_eq!(slab.objs_per_slab, 16);
        assert_eq!(slab.pages_per_slab, 1);
        assert_eq!(slab.active_slabs, 8);
        assert_eq!(slab.num_slabs, 10);
    }

    /// 测试字段数量不足的行
    #[test]
    fn test_parse_slab_line_insufficient_fields() {
        let line = "kmalloc-256 100 120";
        let result = parse_slab_line(line);
        assert!(result.is_err());
    }

    /// 测试无效数字解析
    #[test]
    fn test_parse_slab_line_invalid_number() {
        let line = "kmalloc-256 abc 120 256 16 1 : tunables 0 0 0 : slabdata 8 10 0";
        let result = parse_slab_line(line);
        assert!(result.is_err());
    }

    /// 测试没有 slabdata 部分的行
    #[test]
    fn test_parse_slab_line_no_slabdata() {
        let line = "kmalloc-256 100 120 256 16 1";
        let slab = parse_slab_line(line).expect("解析失败");

        assert_eq!(slab.name, "kmalloc-256");
        assert_eq!(slab.active_slabs, 0);
        assert_eq!(slab.num_slabs, 0);
    }
}
