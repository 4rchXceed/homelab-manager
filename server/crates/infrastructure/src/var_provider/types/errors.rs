use thiserror::Error;

#[derive(Debug, Error)]
pub enum VariableProviderError {
    #[error("Variable: 'string', missing property 'value'")]
    StringVarProviderMissingValue,
    #[error("Variable: 'user_var', error while getting value from db: {0}")]
    UserVarErrorWhileGettingValue(String),
    #[error("Variable: 'user_var', failed to ask user for value: {0}")]
    UserVarFailedToAskUser(String),
    #[error("Variable: 'user_var', failed to save value to db: {0}")]
    UserVarFailedToSaveValue(String),
    #[error("Variable: 'user_var', missing property '{0}'")]
    UserVarPropertyMissing(String),
    // #[error("Variable: 'user_var', failed to get dependencies from db: {0}")]
    // UserVarFailedToGetDependencies(String),
    // #[error("Variable: 'user_var', failed to save dependencies to db: {0}")]
    // UserVarFailedToSaveDependencies(String),
    #[error("Variable: 'ip_var', missing property 'get' or is not a string")]
    IpVarGetRequired,
    #[error("Variable: 'ip_var', failed to get the agent for the service: {0}")]
    IpVarFailedToGetServiceAssignedAgent(String),
    #[error(
        "Variable: 'ip_var', service: '{0}' not found. Please ensure that the service with 'get' property exists in the config"
    )]
    IpVarServiceNotFound(String),
    #[error(
        "Variable: 'ip_var', missing property 'default_ip' when 'required' is set to false for service: '{0}'"
    )]
    IpVarDefaultIpRequiredIfNotRequired(String),
    #[error(
        "Variable: 'ip_var', agent is not assigned to the service: '{0}'. Please ensure that the service is currently running in an agent (running => assigned). If you want to avoid this error, you can set 'required' to false and provide a 'default_ip' value."
    )]
    IpVarAgentNotAssigned(String),
    #[error("Variable: 'ip_var', agent with id: '{0}' not found.")]
    AgentNotFound(String),
}
