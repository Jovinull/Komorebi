use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("inference: {0}")]
    Inference(String),
    #[error("model: {0}")]
    Model(String),
    #[error("session not found: {0}")]
    SessionNotFound(String),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

// Serialize as a string at the IPC boundary so the frontend receives a
// plain `Error` object with a `.message` — no enum round-tripping.
impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.to_string().as_ref())
    }
}

pub type Result<T> = std::result::Result<T, Error>;
