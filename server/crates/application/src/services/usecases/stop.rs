use std::{sync::Arc, time::Duration};

use domain::agent::protocol::message::{AgentToServerMsg, ServerToAgentMsg};
use log::trace;

use crate::agent::repositories::agents_repository::AgentsRepository;

#[derive(Clone)]
pub struct StopService {
    agents_repository: Arc<dyn AgentsRepository>,
}

impl StopService {
    pub fn new(agents_repository: Arc<dyn AgentsRepository>) -> Self {
        return Self { agents_repository };
    }

    pub async fn stop_service(
        &self,
        agent_id: String,
        service_id: String,
        stop_commands: Vec<String>,
        timeout: usize,
    ) -> Result<(), String> {
        let agent_network = self
            .agents_repository
            .get_agent_net(agent_id.clone())
            .await
            .ok_or(format!(
                "Service with id {service_id} can't be stopped on {agent_id}: agent not found"
            ))?;

        trace!(
            "Stopping service {service_id} with {} commands, and a timeout of {timeout} seconds",
            stop_commands.len()
        );

        let result = agent_network
            .send_pingpong(
                ServerToAgentMsg::RunCommands {
                    service: service_id,
                    commands: stop_commands,
                },
                Duration::from_secs(timeout as u64),
            )
            .await;

        match result {
            Ok(msg) => match msg {
                AgentToServerMsg::RunCommandsResponse {
                    success,
                    error_message,
                } => {
                    if success {
                        trace!("Service stopped successfully!");

                        Ok(())
                    } else {
                        Err(error_message
                            .unwrap_or(String::from("Unknown error while stopping service")))
                    }
                }
                _ => Err(String::from("Unexpected response from agent")),
            },
            Err(e) => Err(e),
        }
    }
}
