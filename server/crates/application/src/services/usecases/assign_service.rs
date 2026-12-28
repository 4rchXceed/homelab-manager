use std::sync::Arc;

use log::trace;

use crate::{
    database::repositories::services_db::ServicesDb,
    interactions::repositories::user_context::UserContext,
    services::{
        repositories::services_repository::ServicesRepository,
        usecases::{regenerate::RegenerateService, start::StartService, stop::StopService},
    },
    var_provider::usecases::update_dependants::UpdateDependants,
};

pub struct AssignService {
    services_repo: Arc<dyn ServicesRepository>,
    services_db: Arc<dyn ServicesDb>,
    generate: RegenerateService,
    stop: StopService,
    start: StartService,
    update_dependants: UpdateDependants,
}

impl AssignService {
    pub fn new(
        services_repo: Arc<dyn ServicesRepository>,
        services_db: Arc<dyn ServicesDb>,
        generate: RegenerateService,
        stop: StopService,
        start: StartService,
        update_dependants: UpdateDependants,
    ) -> Self {
        return Self {
            services_repo,
            services_db,
            generate,
            stop,
            start,
            update_dependants,
        };
    }

    pub async fn assign_to(
        &self,
        service_id: String,
        agent_id: String,
        user_context: Arc<dyn UserContext>,
        force: bool,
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

            user_context
                .println(&format!(
                    "Changing agent for service {service_id}: {} -> {}",
                    old_host.clone().unwrap_or(String::from("None")),
                    agent_id.clone()
                ))
                .await;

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
                .update_agent_for(service.id.clone(), Some(agent_id.clone()))
                .await
                .map_err(|e| format!("Failed to ensure service into db: {}", e))?;

            service.agent_host_id = Some(agent_id.clone());

            (
                old_host,
                service.stop_commands.clone(),
                service.stop_timeout,
            )
        };

        if old_agent_id.is_some() && !force {
            if self
                .services_db
                .is_service_dirty(service_id.clone())
                .await
                .map_err(|e| format!("Failed to check if service {service_id} is dirty: {e}"))?
            {
                user_context.error_print("The service {service_id} has a half-generated configuration, this will probably cause problems.").await;
                user_context.error_print("You can do two things:").await;
                user_context
                    .error_print("- Fix and regenerate the configuration with service:regenerate {service_id}")
                    .await;
                user_context
                    .error_print("- Or use a force flag if the command you used supports it (not recommended as it may prevent the old agent from stopping the service properly)").await;

                return Err(format!(
                    "Service {service_id} has a half-generated configuration, please fix it before reassigning it to another agent"
                ));
            }
        }

        self.generate
            .regenerate(service_id.clone(), user_context.clone())
            .await
            .map_err(|e| format!("Failed to regenerate service: {}", e))?;

        self.start
            .start_service(service_id.clone())
            .await
            .map_err(|e| format!("Failed to start service: {}", e))?;

        if let Some(old_agent) = old_agent_id {
            self.stop
                .stop_service(old_agent, service_id.clone(), stop_commands, stop_timeout)
                .await
                .map_err(|e| format!("Failed to stop service: {}", e))?;
        }

        user_context
            .println(&format!(
                "Service {service_id} has been assigned to agent {agent_id} now updating its dependants if any..."
            ))
            .await;

        self.update_dependants
            .update_when_assignment_change(service_id, user_context)
            .await?;

        return Ok(());
    }
}
