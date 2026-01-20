//! pwdx 数据类型定义

/// 查询结果
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub enum CwdResult {
    /// 成功获取工作目录
    Success { pid: i32, cwd: String },

    /// 进程不存在
    NotFound { pid: i32 },

    /// 权限不足
    PermissionDenied { pid: i32 },

    /// 其他错误
    Error { pid: i32, message: String },
}

#[allow(dead_code)]
impl CwdResult {
    /// 获取 PID
    pub fn pid(&self) -> i32 {
        match self {
            Self::Success { pid, .. } => *pid,
            Self::NotFound { pid } => *pid,
            Self::PermissionDenied { pid } => *pid,
            Self::Error { pid, .. } => *pid,
        }
    }

    /// 是否成功
    pub fn is_success(&self) -> bool {
        matches!(self, Self::Success { .. })
    }
}
