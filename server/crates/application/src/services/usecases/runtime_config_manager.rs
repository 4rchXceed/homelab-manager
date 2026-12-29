use std::{collections::HashMap, sync::Arc};

use config::runtime::config::ConfigRuntime;

use crate::{
    interactions::repositories::user_context::UserContext,
    services::{
        repositories::services_repository::ServicesRepository,
        usecases::{assign_service::AssignService, unassign_service::UnassignService},
    },
};

pub type Assignment = (String, String); // (service_id, agent_id)

pub struct RuntimeConfigChanges {
    pub services_to_change_agent: Vec<(String, (String, String))>, // (service_id, (old_agent_id, new_agent_id))
    pub services_to_start: Vec<Assignment>,
    pub services_to_stop: Vec<(String, String)>, // (service_id, agent_id)
}

pub struct RuntimeConfigManager {
    services_repo: Arc<dyn ServicesRepository>,
    assign_usecase: Arc<AssignService>,
    unassign_usecase: Arc<UnassignService>,
}

impl RuntimeConfigManager {
    pub fn new(
        services_repo: Arc<dyn ServicesRepository>,
        assign_usecase: Arc<AssignService>,
        unassign_usecase: Arc<UnassignService>,
    ) -> Self {
        Self {
            services_repo,
            assign_usecase,
            unassign_usecase,
        }
    }

    pub async fn calculate_changes(
        &self,
        runtime_config: ConfigRuntime,
    ) -> Result<RuntimeConfigChanges, String> {
        let mut services_to_change_agent = Vec::new();
        let mut services_to_start = Vec::new();
        let mut services_to_stop = Vec::new();

        let all_services = self.services_repo.list_services().await;

        for service in all_services {
            let service_locked = self
                .services_repo
                .get_service(service.clone())
                .await
                .map_err(|e| format!("Failed to get service: {e}"))?
                .ok_or(format!("Service {service} not found??"))?;

            let service = service_locked.lock().await;

            let desired_agent_id = runtime_config.assignments.get(&service.id);

            match desired_agent_id {
                Some(agent_id) => {
                    if let Some(current_agent_id) = &service.agent_host_id
                        && current_agent_id != agent_id
                    {
                        services_to_change_agent.push((
                            service.id.clone(),
                            (current_agent_id.clone(), agent_id.clone()),
                        ));
                    } else if service.agent_host_id.is_none() {
                        services_to_start.push((service.id.clone(), agent_id.clone()));
                    }
                }
                None => {
                    if let Some(current_agent_id) = &service.agent_host_id {
                        services_to_stop.push((service.id.clone(), current_agent_id.clone()));
                    }
                }
            }
        }

        return Ok(RuntimeConfigChanges {
            services_to_change_agent,
            services_to_start,
            services_to_stop,
        });
    }

    pub async fn apply_changes(
        &self,
        changes: RuntimeConfigChanges,
        user_context: Arc<dyn UserContext>,
    ) -> Result<(), String> {
        for (service_id, (_old_agent_id, new_agent_id)) in changes.services_to_change_agent {
            user_context
                .println(&format!(
                    "Assigning service {service_id} to agent {new_agent_id}"
                ))
                .await;

            self.assign_usecase
                .assign_to(
                    service_id.clone(),
                    new_agent_id.clone(),
                    user_context.clone(),
                    false,
                )
                .await?;
        }

        for (service_id, agent_id) in changes.services_to_start {
            user_context
                .println(&format!(
                    "Starting service {service_id} on agent {agent_id}"
                ))
                .await;

            self.assign_usecase
                .assign_to(
                    service_id.clone(),
                    agent_id.clone(),
                    user_context.clone(),
                    true,
                )
                .await?;
        }

        for (service_id, agent_id) in changes.services_to_stop {
            user_context
                .println(&format!(
                    "Stopping service {service_id} on agent {agent_id}"
                ))
                .await;

            self.unassign_usecase
                .stop_and_unassign(service_id.clone(), user_context.clone())
                .await?;
        }

        Ok(())
    }

    pub async fn generate_config(&self) -> Result<ConfigRuntime, String> {
        let mut assignments = HashMap::new();

        let all_services = self.services_repo.list_services().await;

        for service in all_services {
            let service_locked = self
                .services_repo
                .get_service(service.clone())
                .await
                .map_err(|e| format!("Failed to get service: {e}"))?
                .ok_or(format!("Service {service} not found??"))?;

            let service = service_locked.lock().await;

            if let Some(agent_id) = &service.agent_host_id {
                assignments.insert(service.id.clone(), agent_id.clone());
            }
        }

        Ok(ConfigRuntime { assignments })
    }
}
