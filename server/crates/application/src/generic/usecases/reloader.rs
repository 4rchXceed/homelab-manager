use std::{collections::HashMap, sync::Arc};

use config::config::Config;

use crate::{
    agent::repositories::agents_repository::AgentsRepository,
    database::repositories::config_db::ConfigDb,
    generic::repositories::reloadable::Reloadable,
    interactions::repositories::user_context::UserContext,
    services::{
        repositories::services_repository::ServicesRepository,
        usecases::{regenerate::RegenerateService, unassign_service::UnassignService},
    },
    var_provider::usecases::update_dependants::UpdateDependants,
};

#[derive(Clone)]
pub struct ConfigReloader {
    reloadables: Vec<Arc<dyn Reloadable>>,
    config_db: Arc<dyn ConfigDb>,
    regenerate_service: RegenerateService,
    agents_repo: Arc<dyn AgentsRepository>,
    services_repo: Arc<dyn ServicesRepository>,
    update_dependants: UpdateDependants,
    unassign_service: UnassignService,
}

impl ConfigReloader {
    pub fn new(
        reloadables: Vec<Arc<dyn Reloadable>>,
        config_db: Arc<dyn ConfigDb>,
        regenerate_service: RegenerateService,
        agents_repo: Arc<dyn AgentsRepository>,
        services_repo: Arc<dyn ServicesRepository>,
        update_dependants: UpdateDependants,
        unassign_service: UnassignService,
    ) -> Self {
        Self {
            reloadables,
            config_db,
            regenerate_service,
            agents_repo,
            services_repo,
            update_dependants,
            unassign_service,
        }
    }

    pub async fn reload(
        &self,
        new_config: Config,
        new_config_raw: String,
        user_context: Arc<dyn UserContext>,
    ) -> Result<(), String> {
        // Reload the changes in the runtime
        for reloadable in self.reloadables.iter() {
            reloadable.reload(&new_config, user_context.clone()).await?;
        }

        // ... and then apply the changes
        let changes = self.config_db.compare_configs(&new_config).await?;

        if changes.general_config_changed {
            user_context.println("Warning: You reloaded the 'general' section of the config file, but hot-reloading the general section IS NOT SUPPORTED! Please restart the server to reload it...").await;
        }

        let mut services_to_reload = Vec::new();

        services_to_reload.extend(changes.dirty_services);

        let generators_per_service: HashMap<String, Vec<String>> = new_config
            .services_config
            .iter()
            .map(|(id, s)| {
                (
                    id.clone(),
                    s.config_files
                        .iter()
                        .flat_map(|cf| -> Vec<String> {
                            cf.generators_config
                                .iter()
                                .map(|gc| gc.generator_id.clone())
                                .collect()
                        })
                        .collect(),
                )
            })
            .collect();

        for (service_id, generators) in generators_per_service.iter() {
            let dirty = generators
                .iter()
                .any(|g| changes.dirty_generators.contains(g));

            if dirty {
                services_to_reload.push(service_id.clone());
            }
        }

        let mut reloaded_services = Vec::new();

        for dirty_service in services_to_reload.iter() {
            if !reloaded_services.contains(dirty_service) {
                user_context
                    .println(&format!(
                        "Reloading service '{}' due to config changes...",
                        dirty_service
                    ))
                    .await;

                let service = self
                    .services_repo
                    .get_service(dirty_service.clone())
                    .await
                    .map_err(|e| format!("Failed to get service: {e}"))?
                    .ok_or(format!("Service {dirty_service} not found??"))?;

                let has_agent = {
                    let service = service.lock().await;

                    service.agent_host_id.is_some()
                };

                if has_agent {
                    // Do NOT fail the whole reload if one service fails to regenerate (so a single agent doesn't block the whole reload)
                    self.regenerate_service
                        .regenerate(dirty_service.clone(), user_context.clone())
                        .await
                        .map_err(|e| format!("Failed to reload service {dirty_service}: {e}"))?;
                //
                //                     if let Err(e) = result {
                //                         user_context
                //                             .error_print(&format!(
                //                                 "Failed to reload service {dirty_service}: {e} !!!"
                //                             ))
                //                             .await;
                //                     }
                } else {
                    user_context.println(&format!("No need to reload service {dirty_service} because it has no agent assigned.")).await;
                }

                self.update_dependants
                    .update_when_config_change(dirty_service.clone(), user_context.clone())
                    .await?;

                reloaded_services.push(dirty_service.clone());
            }
        }

        for agent_id in changes.removed_agents.iter() {
            user_context.println("!!!! Warning: The server cannot hot-reload removing agents, but for Database reasons, the agent will still be removed from the database.").await;
            user_context.println("!!!! Warning: But the program doesn't have a good enough system to disconnect agents, so consider the server in an UNSTABLE state and restart the daemon.").await;

            self.agents_repo
                .disable_agent(agent_id.clone())
                .await
                .map_err(|e| format!("Failed to disable agent {agent_id}: {e}"))?;
        }

        for service_id in changes.removed_services.iter() {
            user_context
                .println(&format!("Disabling service: {service_id}"))
                .await;

            self.update_dependants
                .update_when_config_change(service_id.clone(), user_context.clone())
                .await?;

            let service = self
                .services_repo
                .get_service(service_id.clone())
                .await
                .map_err(|e| format!("Failed to get service: {e}"))?
                .ok_or(format!("Service {service_id} not found??"))?;

            let agent_id = {
                let service = service.lock().await;

                service.agent_host_id.clone()
            };

            if let Some(agent_id) = agent_id {
                user_context
                    .println(&format!("Stopping service {service_id} on agent {agent_id} because it has been deleted..."))
                    .await;

                // UNASSIGN in order for the dependant system to work properly
                let result = self
                    .unassign_service
                    .stop_and_unassign(service_id.clone(), user_context.clone())
                    .await;

                if let Err(e) = result {
                    user_context
                        .error_print(&format!(
                            "Failed to stop service {service_id} on agent {agent_id}: {e} !!!"
                        ))
                        .await;
                }

                self.update_dependants
                    .update_when_assignment_change(service_id.clone(), user_context.clone())
                    .await?;
            }

            self.services_repo
                .disable_service(service_id.clone())
                .await
                .map_err(|e| format!("Failed to disable service {service_id}: {e}"))?;
        }

        self.config_db
            .update_config(&new_config, new_config_raw)
            .await?;

        Ok(())
    }
}
