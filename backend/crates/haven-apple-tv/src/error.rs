use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Apple media discovery failed: {0}")]
    Discovery(String),
    #[error("Apple media credentials are invalid: {0}")]
    Credentials(String),
    #[error("Apple media pairing failed: {0}")]
    Pairing(String),
    #[error("Apple media protocol failed: {0}")]
    Protocol(String),
    #[error("Apple media connection failed: {0}")]
    Connection(#[from] std::io::Error),
    #[error("Apple media storage failed: {0}")]
    Storage(String),
}

pub type Result<T> = std::result::Result<T, Error>;
