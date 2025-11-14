#[derive(Debug)]
pub enum Error {
    NotImplemented,
    Io,
    Parse,
}

pub type Result<T> = std::result::Result<T, Error>;
