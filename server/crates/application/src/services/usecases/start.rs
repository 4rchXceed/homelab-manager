use std::sync::Arc;
use std::time::Duration;

use domain::agent::protocol::message::{AgentToServerMsg, ServerToAgentMsg};
use log::trace;

use crate::{
    agent::repositories::agents_repository::AgentsRepository,
    services::repositories::services_repository::ServicesRepository,
};

#[derive(Clone)]
pub struct StartService {
    services_repo: Arc<dyn ServicesRepository>,
    agent_repo: Arc<dyn AgentsRepository>,
}

impl StartService {
    pub fn new(
        services_repo: Arc<dyn ServicesRepository>,
        agent_repo: Arc<dyn AgentsRepository>,
    ) -> Self {
        Self {
            agent_repo,
            services_repo,
        }
    }

    pub async fn start_service(&self, service_id: String) -> Result<(), String> {
        let service = self
            .services_repo
            .get_service(service_id.clone())
            .await
            .map_err(|e| format!("Failed to get service: {e}"))?
            .ok_or(format!("Service {service_id} not found!"))?;

        let (commands, timeout, agent_host_id) = {
            let service = service.lock().await;
            (
                service.start_commands.clone(),
                service.start_timeout,
                service.agent_host_id.clone(),
            )
        };

        let agent_host_id = agent_host_id.ok_or(format!(
            "Service {service_id} is not assigned to any agent!"
        ))?;

        trace!(
            "Starting service {service_id} with {} commands, and a timeout of {timeout} seconds",
            commands.len()
        );

        let net_agent = self
            .agent_repo
            .get_agent_net(agent_host_id.clone())
            .await
            .ok_or(format!("Agent {agent_host_id} not found!"))?;

        let result = net_agent
            .send_pingpong(
                ServerToAgentMsg::RunCommands {
                    service: service_id,
                    commands: commands,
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
                        trace!("Service reloaded successfully!");
                        Ok(())
                    } else {
                        Err(error_message
                            .unwrap_or(String::from("Unknown error while reloading service")))
                    }
                }
                _ => Err(String::from("Unexpected response from agent")),
            },
            Err(e) => Err(e),
        }
    }
}
