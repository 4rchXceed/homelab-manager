use domain::agent::protocol::message::{AgentToServerMsg, GeneratorMode, ServerToAgentMsg};
use serde::{Deserialize, Serialize};
use turso::core::alloc::Vec;

#[derive(Serialize)]
pub struct ToAgentMessage {
    pub id: String,
    pub content: ToAgentMessageContent,
}

impl ToAgentMessage {
    pub fn from_domain_msg(id: String, content: ServerToAgentMsg) -> Self {
        return Self {
            id: id,
            content: match content {
                ServerToAgentMsg::GenerateConfig {
                    commands,
                    generator_mode,
                    service,
                    image,
                } => ToAgentMessageContent::GenerateConfig(
                    commands,
                    match generator_mode {
                        GeneratorMode::Sandboxed => true,
                        GeneratorMode::Unsandboxed => false,
                    },
                    service,
                    image,
                ),
                ServerToAgentMsg::RunCommands { service, commands } => {
                    ToAgentMessageContent::RunCommands(commands, service)
                }
                ServerToAgentMsg::CopySampleFile { service, file } => {
                    ToAgentMessageContent::CopySample(service, file)
                }
                ServerToAgentMsg::SyncServicesFolder => ToAgentMessageContent::SyncServicesFolder,
                ServerToAgentMsg::Void => ToAgentMessageContent::Void,
                ServerToAgentMsg::Ping => ToAgentMessageContent::Ping,
            },
        };
    }
}

#[derive(Deserialize)]
pub struct FromAgentMessage {
    pub id: String,
    pub content: FromAgentMessageContent,
}

impl FromAgentMessage {
    pub fn to_domain_msg(&self) -> AgentToServerMsg {
        return match &self.content {
            FromAgentMessageContent::Void => AgentToServerMsg::Void,
            FromAgentMessageContent::GenerateConfigResponse(success, error_message) => {
                AgentToServerMsg::GenerateConfigResponse {
                    success: *success,
                    error_message: error_message.clone(),
                }
            }
            FromAgentMessageContent::RunCommandsResponse(success, error_message) => {
                AgentToServerMsg::RunCommandsResponse {
                    success: *success,
                    error_message: error_message.clone(),
                }
            }
            FromAgentMessageContent::CopySampleResponse(success, error_message) => {
                AgentToServerMsg::CopySampleResponse {
                    success: *success,
                    error_message: error_message.clone(),
                }
            }
            FromAgentMessageContent::SyncServicesFolderResponse(success, error_message) => {
                AgentToServerMsg::SyncServicesFolderResponse {
                    success: *success,
                    error_message: error_message.clone(),
                }
            }
            FromAgentMessageContent::Pong => AgentToServerMsg::Pong,
        };
    }
}

#[derive(Serialize)]
pub enum ToAgentMessageContent {
    GenerateConfig(Vec<String>, bool, String, Option<String>),
    RunCommands(Vec<String>, String),
    CopySample(String, String),
    SyncServicesFolder,
    Void,
    Ping,
}

#[derive(Deserialize)]
pub enum FromAgentMessageContent {
    GenerateConfigResponse(bool, Option<String>),
    RunCommandsResponse(bool, Option<String>),
    CopySampleResponse(bool, Option<String>),
    SyncServicesFolderResponse(bool, Option<String>),
    Void,
    Pong,
}
