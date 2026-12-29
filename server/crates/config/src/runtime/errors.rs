use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigRuntimeError {
    #[error("Failed to read the runtime configuration file: {0}")]
    FileReadError(String),
    #[error("Failed to parse the runtime configuration file (yaml): {0}")]
    YamlParseError(String),
    #[error("No document found in the runtime configuration file (is it empty?")]
    NoDocumentFound,
    #[error("The runtime configuration file is not a key-value dictionary (yaml)")]
    YamlIsNotAKeyValueDict,
    #[error(
        "The 'assignments' section is missing in the runtime configuration file (key: 'assignments')"
    )]
    NoAssignmentsSection,
    #[error("Assignment section is not a key-value dictionary (key: 'assignments')")]
    AssignmentsIsNotAKeyValueDict,
    #[error("One of the keys in the 'assignments' section is not a string")]
    AssignmentsOneKeyIsNotString,
    #[error("One of the keys in the 'assignments' section is not a string")]
    AssignmentsOneValueIsNotString,
    #[error("Failed to write the runtime configuration file (yaml): {0}")]
    FailedToWriteYaml(String),
    #[error("Failed to write the runtime configuration file: {0}")]
    FileWriteError(String),
}
