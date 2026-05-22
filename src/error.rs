use thiserror::Error;

#[derive(Debug, Error)]
pub enum SearchError {
    #[error("Directory not found: {0}")]
    DirectoryNotFound(String),

    #[error("Pattern cannot be empty")]
    EmptyPattern,

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
