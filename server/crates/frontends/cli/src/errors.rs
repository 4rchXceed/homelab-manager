use thiserror::Error;

#[derive(Debug, Error)]
pub enum CliError {
    #[error("Failed to create CLI's local socket: {0}")]
    LocalSocketCreationError(String),
    #[error("Failed to read from CLI's local socket: {0}")]
    LocalSocketReadError(String),
    #[error("Failed to generate file name for CLI's local socket: {0}")]
    FailedToGenerateFileName(String),
    #[error("Failed to write to CLI's local socket: {0}")]
    LocalSocketWriteError(String),
}
