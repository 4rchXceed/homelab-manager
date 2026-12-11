use std::sync::Arc;

use log::{error, trace};

use crate::{
    database::repositories::services_db::ServicesDb,
    interactions::repositories::user_context::UserContext,
    services::{
        repositories::services_repository::ServicesRepository,
        usecases::regenerate::RegenerateService,
    },
};

pub struct AssignService {
    services_repo: Arc<dyn ServicesRepository>,
    services_db: Arc<dyn ServicesDb>,
    generate: RegenerateService,
}

impl AssignService {
    pub fn new(
        services_repo: Arc<dyn ServicesRepository>,
        services_db: Arc<dyn ServicesDb>,
        generate: RegenerateService,
    ) -> Self {
        return Self {
            services_repo,
            services_db,
            generate,
        };
    }

    pub async fn assign_to(
        &self,
        service_id: String,
        agent_id: String,
        user_context: Arc<dyn UserContext>,
    ) -> Result<(), String> {
        {
            trace!("Assigning service {service_id} to agent {agent_id}");
            let service = self
                .services_repo
                .get_service(service_id.clone())
                .await
                .map_err(|e| format!("Failed to get service: {}", e))?
                .ok_or(format!("Service with ID: {} not found", service_id.clone()))?;

            let mut service = service.lock().await;

            self.services_db
                .update_agent_for(service.id.clone(), agent_id.clone())
                .await
                .map_err(|e| format!("Failed to ensure service into db: {}", e))?;

            service.agent_host_id = Some(agent_id.clone());
        }

        self.generate
            .regenerate(service_id.clone(), user_context)
            .await
            .map_err(|e| format!("Failed to regenerate service: {}", e))?;

        error!("TODO: Implement service stop");

        return Ok(());
    }
}
