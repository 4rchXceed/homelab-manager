#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GeneratorMode {
    Sandboxed,
    Unsandboxed,
}

#[derive(Debug, Clone)]
pub enum ServerToAgentMsg {
    GenerateConfig {
        commands: Vec<String>,
        generator_mode: GeneratorMode,
        service: String,
        image: Option<String>,
    },
    RunCommands {
        service: String,
        commands: Vec<String>,
    },
    CopySampleFile {
        service: String,
        file: String,
    },
    SyncServicesFolder,
    Void,
    Ping,
}

#[derive(Debug, Clone)]
pub enum AgentToServerMsg {
    GenerateConfigResponse {
        success: bool,
        error_message: Option<String>,
    },
    RunCommandsResponse {
        success: bool,
        error_message: Option<String>,
    },
    CopySampleResponse {
        success: bool,
        error_message: Option<String>,
    },
    SyncServicesFolderResponse {
        success: bool,
        error_message: Option<String>,
    },
    Void,
    Pong,
}
