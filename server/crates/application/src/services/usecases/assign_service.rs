use std::sync::Arc;

use log::trace;

use crate::{
    database::repositories::services_db::ServicesDb,
    interactions::repositories::user_context::UserContext,
    services::{
        repositories::services_repository::ServicesRepository,
        usecases::{regenerate::RegenerateService, stop::StopService},
    },
};

pub struct AssignService {
    services_repo: Arc<dyn ServicesRepository>,
    services_db: Arc<dyn ServicesDb>,
    generate: RegenerateService,
    stop: StopService,
}

impl AssignService {
    pub fn new(
        services_repo: Arc<dyn ServicesRepository>,
        services_db: Arc<dyn ServicesDb>,
        generate: RegenerateService,
        stop: StopService,
    ) -> Self {
        return Self {
            services_repo,
            services_db,
            generate,
            stop,
        };
    }

    pub async fn assign_to(
        &self,
        service_id: String,
        agent_id: String,
        user_context: Arc<dyn UserContext>,
    ) -> Result<(), String> {
        let (old_agent_id, stop_commands, stop_timeout) = {
            trace!("Assigning service {service_id} to agent {agent_id}");
            let service = self
                .services_repo
                .get_service(service_id.clone())
                .await
                .map_err(|e| format!("Failed to get service: {}", e))?
                .ok_or(format!("Service with ID: {} not found", service_id.clone()))?;

            let mut service = service.lock().await;

            let old_host = service.agent_host_id.clone();

            if let Some(host) = &service.agent_host_id
                && *host == agent_id
            {
                let msg = format!(
                    "Service {service_id} is already assigned to agent {agent_id}... no action needed"
                );

                trace!("{msg}");
                user_context.println(&msg).await;

                return Ok(());
            }

            self.services_db
                .update_agent_for(service.id.clone(), agent_id.clone())
                .await
                .map_err(|e| format!("Failed to ensure service into db: {}", e))?;

            service.agent_host_id = Some(agent_id.clone());

            (
                old_host,
                service.stop_commands.clone(),
                service.stop_timeout,
            )
        };

        self.generate
            .regenerate(service_id.clone(), user_context)
            .await
            .map_err(|e| format!("Failed to regenerate service: {}", e))?;

        if let Some(old) = old_agent_id {
            self.stop
                .stop_service(service_id, old, stop_commands, stop_timeout)
                .await
                .map_err(|e| format!("Failed to stop service: {}", e))?;
        }

        return Ok(());
    }
}
