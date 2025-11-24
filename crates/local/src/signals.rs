//! 信号名与映射的最小集（对应 `signals.*`）

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sig {
    Int,
    Term,
    Hup,
}

pub fn to_code(sig: Sig) -> i32 {
    match sig {
        Sig::Int => libc::SIGINT,
        Sig::Term => libc::SIGTERM,
        Sig::Hup => libc::SIGHUP,
    }
}

