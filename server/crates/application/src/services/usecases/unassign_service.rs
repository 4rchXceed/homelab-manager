use std::sync::Arc;

use crate::{
    database::repositories::services_db::ServicesDb,
    interactions::repositories::user_context::UserContext,
    services::{
        repositories::services_repository::ServicesRepository, usecases::stop::StopService,
    },
    var_provider::usecases::update_dependants::UpdateDependants,
};

#[derive(Clone)]
pub struct UnassignService {
    services_repo: Arc<dyn ServicesRepository>,
    services_db: Arc<dyn ServicesDb>,
    stop: StopService,
    update_dependants: UpdateDependants,
}

impl UnassignService {
    pub fn new(
        services_repo: Arc<dyn ServicesRepository>,
        services_db: Arc<dyn ServicesDb>,
        stop: StopService,
        update_dependants: UpdateDependants,
    ) -> Self {
        return Self {
            services_repo,
            services_db,
            stop,
            update_dependants,
        };
    }

    pub async fn stop_and_unassign(
        &self,
        service_id: String,
        user_context: Arc<dyn UserContext>,
    ) -> Result<(), String> {
        let (old_agent_id, stop_commands, stop_timeout) = {
            let service = self
                .services_repo
                .get_service(service_id.clone())
                .await
                .map_err(|e| format!("Failed to get service: {}", e))?
                .ok_or(format!("Service with ID: {} not found", service_id.clone()))?;

            let mut service = service.lock().await;

            let old_agent_id = match &service.agent_host_id {
                Some(old_agent_id) => old_agent_id.clone(),
                None => {
                    return Err(format!(
                        "Service {service_id} is not assigned to any agent, cannot unassign."
                    ));
                }
            };

            user_context
                .println(&format!(
                    "Changing agent for service {service_id}: {old_agent_id} -> None + stopping service"
                ))
                .await;

            self.services_db
                .update_agent_for(service.id.clone(), None)
                .await
                .map_err(|e| format!("Failed to ensure service into db: {}", e))?;

            service.agent_host_id = None;

            (
                old_agent_id,
                service.stop_commands.clone(),
                service.stop_timeout,
            )
        };

        self.stop
            .stop_service(
                old_agent_id.clone(),
                service_id.clone(),
                stop_commands,
                stop_timeout,
            )
            .await
            .map_err(|e| format!("Failed to stop service: {}", e))?;

        user_context
            .println(&format!(
                "Service {service_id} has been unassigned from agent {old_agent_id} now updating its dependants if any..."
            ))
            .await;

        self.update_dependants
            .update_when_assignment_change(service_id, user_context)
            .await?;

        return Ok(());
    }
}
