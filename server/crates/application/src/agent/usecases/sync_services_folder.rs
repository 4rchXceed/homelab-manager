use std::{sync::Arc, time::Duration};

use consts::DEFAULT_SERVICES_FOLDER_SYNC_TIMEOUT_SECS;
use domain::agent::protocol::message::{AgentToServerMsg, ServerToAgentMsg};

use crate::{
    agent::repositories::agents_repository::AgentsRepository,
    interactions::repositories::user_context::UserContext,
};

pub struct ServicesFolderSync {
    agents_repository: Arc<dyn AgentsRepository>,
}

impl ServicesFolderSync {
    pub fn new(agents_repository: Arc<dyn AgentsRepository>) -> Self {
        Self { agents_repository }
    }

    pub async fn sync_for_all_agents(
        &self,
        timeout: Option<Duration>,
        user_context: Arc<dyn UserContext>,
    ) -> Result<(), String> {
        let agent_ids = self
            .agents_repository
            .get_all_agents()
            .await
            .map_err(|e| format!("Failed to get all agent ids: {e}"))?;

        for agent_id in agent_ids {
            user_context
                .println(&format!("Syncing folder for agent: {agent_id}..."))
                .await;

            let result = self.sync_services_folder(agent_id.clone(), timeout).await;

            if let Err(e) = result {
                user_context
                    .error_print(&format!(
                        "Failed to sync services folder for agent {agent_id}: {e}"
                    ))
                    .await;
            } else {
                user_context
                    .println(&format!(
                        "Successfully synced services folder for agent {agent_id}"
                    ))
                    .await;
            }
        }

        Ok(())
    }

    pub async fn sync_services_folder(
        &self,
        agent_id: String,
        timeout: Option<Duration>,
    ) -> Result<(), String> {
        let agent_net = self
            .agents_repository
            .get_agent_net(agent_id.clone())
            .await
            .ok_or(format!("Agent {agent_id} not found!"))?;

        let result = agent_net
            .send_pingpong(
                ServerToAgentMsg::SyncServicesFolder,
                timeout.unwrap_or(DEFAULT_SERVICES_FOLDER_SYNC_TIMEOUT_SECS),
            )
            .await
            .map_err(|e| format!("Failed to send the command to sync the services_folder to agent {agent_id}: {e}"))?;

        match result {
            AgentToServerMsg::SyncServicesFolderResponse {
                success,
                error_message,
            } => {
                if success {
                    Ok(())
                } else {
                    Err(format!(
                        "Agent failed to sync services folder: {}",
                        error_message.unwrap_or(String::from("Unknown error"))
                    ))
                }
            }
            _ => Err(format!(
                "Unexpected response from agent {agent_id} when syncing services folder"
            )),
        }
    }
}
