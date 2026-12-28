use thiserror::Error;

use crate::generators::usecases::errors::GenerateConfigError;

#[derive(Debug, Error)]
pub enum RegenerateServicesRepositoryError {
    #[error("Service with ID: {0} not found")]
    ServiceNotFound(String),
    #[error("Operation requires an agent on {0}, but no agent is assigned")]
    NoAgentAssigned(String),
    #[error("Operation requires a connected agent for {0}, but agent {1} isn't connected")]
    AgentNotConnected(String, String),
    #[error("Failed to generate config for {0} on agent {1}: {2}")]
    FailedToGenerate(String, String, GenerateConfigError),
    #[error("Failed to reload service {0} on agent {1}: {2}")]
    FailedToReloadService(String, String, String),
    #[error("Failed to get agent for service {0}: {1}")]
    FailedToGetAgentForService(String, String),
    #[error("Failed to get service {0}: {1}")]
    FailedToGetService(String, String),
    #[error("Failed to mark service {0} as dirty: {1}")]
    FailedToMarkServiceAsDirty(String, String),
    #[error("Failed to mark service {0} as clean: {1}")]
    FailedToMarkServiceAsClean(String, String),
}
