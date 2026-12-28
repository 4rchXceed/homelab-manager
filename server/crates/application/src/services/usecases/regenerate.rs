use std::sync::Arc;

use domain::services::config_file::ConfigFile;
use log::trace;

use crate::{
    agent::repositories::agents_repository::AgentsRepository,
    database::repositories::services_db::ServicesDb,
    generators::usecases::generate::GenerateConfig,
    interactions::repositories::user_context::UserContext,
    net::repositories::agent_connection::AgentConnection,
    services::{
        repositories::services_repository::ServicesRepository,
        usecases::{errors::RegenerateServicesRepositoryError, reload::ReloadService},
    },
};

#[derive(Clone)]
pub struct RegenerateService {
    services_repo: Arc<dyn ServicesRepository>,
    services_db: Arc<dyn ServicesDb>,
    agents: Arc<dyn AgentsRepository>,
    generate: GenerateConfig,
    reload_service: ReloadService,
}

impl RegenerateService {
    pub fn new(
        services_repo: Arc<dyn ServicesRepository>,
        services_db: Arc<dyn ServicesDb>,
        agents: Arc<dyn AgentsRepository>,
        generate: GenerateConfig,
        reload_service: ReloadService,
    ) -> Self {
        return Self {
            services_repo,
            services_db,
            agents,
            generate,
            reload_service,
        };
    }
}

impl RegenerateService {
    pub async fn regenerate(
        &self,
        service_id: String,
        user_context: Arc<dyn UserContext>,
    ) -> Result<(), RegenerateServicesRepositoryError> {
        let result = self.regenerate_internal(&service_id, &user_context).await;

        match result {
            Ok(_) => {
                trace!("Service {service_id} regenerated successfully!");

                self.services_db
                    .set_service_dirty(service_id.clone(), false)
                    .await
                    .map_err(|e| {
                        RegenerateServicesRepositoryError::FailedToMarkServiceAsClean(
                            service_id.clone(),
                            e,
                        )
                    })?;

                Ok(())
            }
            Err(e) => {
                trace!(
                    "Failed to regenerate service {service_id}: {e}... marking service as dirty"
                );

                self.services_db
                    .set_service_dirty(service_id.clone(), true)
                    .await
                    .map_err(|e| {
                        RegenerateServicesRepositoryError::FailedToMarkServiceAsDirty(
                            service_id.clone(),
                            e,
                        )
                    })?;

                Err(e)
            }
        }
    }

    async fn regenerate_internal(
        &self,
        service_id: &String,
        user_context: &Arc<dyn UserContext>,
    ) -> Result<(), RegenerateServicesRepositoryError> {
        trace!("Regenerating service {service_id}");

        let agent_id = self
            .services_repo
            .get_assigned_agent(service_id.clone())
            .await
            .map_err(|e| {
                RegenerateServicesRepositoryError::FailedToGetAgentForService(service_id.clone(), e)
            })?
            .ok_or(RegenerateServicesRepositoryError::NoAgentAssigned(
                service_id.clone(),
            ))?;

        let service_found = self
            .services_repo
            .get_service(service_id.clone())
            .await
            .map_err(|e| {
                RegenerateServicesRepositoryError::FailedToGetService(service_id.clone(), e)
            })?
            .ok_or(RegenerateServicesRepositoryError::ServiceNotFound(
                service_id.clone(),
            ))?;

        let net_agent = self.agents.get_agent_net(agent_id.clone()).await.ok_or(
            RegenerateServicesRepositoryError::AgentNotConnected(
                service_id.clone(),
                agent_id.clone(),
            ),
        )?;

        for config_file in &service_found.lock().await.config_files {
            self.regenerate_one_config_file(
                &service_id,
                &agent_id,
                &net_agent,
                config_file,
                &user_context,
            )
            .await?;
        }

        return Ok(());
    }

    async fn regenerate_one_config_file(
        &self,
        service_id: &String,
        agent_id: &String,
        net_agent: &Arc<dyn AgentConnection>,
        config_file: &ConfigFile,
        user_context: &Arc<dyn UserContext>,
    ) -> Result<(), RegenerateServicesRepositoryError> {
        trace!("Regenerating config file: {}", config_file.path);

        let mut already_copied_sample = false;

        for generator in &config_file.service_generators {
            trace!(
                "Running generator {} for config file: {}",
                generator.base, config_file.path
            );

            let generate_result = self
                .generate
                .generate(
                    &mut already_copied_sample,
                    config_file.path.clone(),
                    generator,
                    net_agent.clone(),
                    service_id.clone(),
                    user_context.clone(),
                )
                .await;

            if let Err(e) = generate_result {
                trace!(
                    "Failed to generate config file: {} with error: {}",
                    config_file.path, e
                );

                // Stop the entire operation, so the user is forced to fix the issue before continuing
                return Err(RegenerateServicesRepositoryError::FailedToGenerate(
                    service_id.clone(),
                    agent_id.clone(),
                    e,
                ));
            }
        }

        if config_file.service_generators.len() > 0 && config_file.commands_when_updated.len() > 0 {
            trace!("Service requires reload...");

            let reload_result = self
                .reload_service
                .reload_service(
                    service_id.clone(),
                    net_agent.clone(),
                    config_file.commands_when_updated.clone(),
                    config_file.reload_timeout,
                )
                .await;

            if let Err(error) = reload_result {
                return Err(RegenerateServicesRepositoryError::FailedToReloadService(
                    service_id.clone(),
                    agent_id.clone(),
                    error,
                ));
            }
        }

        return Ok(());
    }
}
