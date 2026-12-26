use cli::errors::CliError;
use config::errors::ConfigLoadError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DaemonStartupError {
    #[error("Failed to initialize dependencies: {0}")]
    FailedToInitializeDependencies(String),
    #[error(
        "Failed to load configuration: {0}. The daemon will not start without a valid general configuration. Note: only the general configuration is required to start the daemon, but the other configurations still need to be valid syntax-wise."
    )]
    FailedToLoadConfig(#[from] ConfigLoadError),
    #[error("Failed to initialize logger: {0}")]
    FailedToInitLogger(String),
    #[error(
        "Failed to initialize database connection (or failed to create the database if it doesn't exist): {0}"
    )]
    FailedToInitDatabaseConnection(String),
    #[error("Failed to ensure (sync with the Database) agents: {0}")]
    FailedToEnsureAgents(String),
    #[error("Failed to ensure (sync with the Database) services: {0}")]
    FailedToEnsureServices(String),
    #[error("Failed to reload generator config repository: {0}")]
    FailedToReloadGeneratorConfigRepo(String),
    #[error("Failed to start the 'rclone' file server: {0}")]
    FailedToStartFileServer(String),
    #[error("Failed to start the server where the agents will connect to: {0}")]
    FailedToStartServer(String),
    #[error("Failed to wait for 'rclone' file server: {0}")]
    FailedToWaitForFileServerStartup(String),
    #[error("Failed to start the CLI server: {0}")]
    FailedToStartCliServer(#[from] CliError),
    #[error("Failed to load last configuration from the database: {0}")]
    FailedToLoadLastConfigFromDb(String),
}

#[derive(Debug, Error)]
pub enum DaemonFatalError {}
