use application::database::repositories::user_vars_db::UserVarsDb;
use application::interactions::repositories::user_context::UserContext;
use application::services::repositories::services_repository::ServicesRepository;
use application::{
    database::repositories::ip_updates_db::IpUpdatesDb,
    generic::repositories::reloadable::Reloadable,
};
use config::config::Config;
use config::service::config::ServiceConfig;
use std::collections::HashMap;
use std::sync::Arc;

use application::database::repositories::services_db::ServicesDb;
use application::generators::usecases::errors::GenerateConfigError;
use async_trait::async_trait;
use domain::services::service::Service;
use log::trace;
use thiserror::Error;
use tokio::sync::{Mutex, RwLock};
use turso::core::alloc::Vec;

#[derive(Debug, Error)]
pub enum ServicesRepositoryError {
    #[error("Service with ID: {0} not found")]
    ServiceNotFound(String),
    #[error("Operation requires an agent on {0}, but no agent is assigned")]
    NoAgentAssigned(String),
    #[error("Operation requires a connected agent for {0}, but agent {1} isn't connected")]
    AgentNotConnected(String, String),
    #[error("Failed to generate config for {0} on agent {1}: {2}")]
    FailedToGenerate(String, String, GenerateConfigError),
    #[error("Failed to reload service {0} on agent {1}: {2}")]
    FailedToReloadService(String, String, String),
}

pub struct InMemoryServicesRepository {
    services: Arc<RwLock<HashMap<String, Arc<Mutex<Service>>>>>,
    services_db: Arc<dyn ServicesDb>,
    user_vars_db: Arc<dyn UserVarsDb>,
    ip_updates_db: Arc<dyn IpUpdatesDb>,
}

impl InMemoryServicesRepository {
    pub fn new(
        services_db: Arc<dyn ServicesDb>,
        user_vars_db: Arc<dyn UserVarsDb>,
        ip_updates_db: Arc<dyn IpUpdatesDb>,
    ) -> Self {
        return Self {
            services: Arc::new(RwLock::new(HashMap::new())),
            services_db: services_db,
            user_vars_db: user_vars_db,
            ip_updates_db: ip_updates_db,
        };
    }

    pub async fn reload_vars_deps(&self) -> Result<(), String> {
        let services = self.services.read().await;

        // Update the user vars & ip vars
        let mut real_user_vars_dependency_map: HashMap<String, Vec<String>> = HashMap::new();
        let mut real_ip_vars_dependency_map: HashMap<String, Vec<String>> = HashMap::new();

        // Exceptionally more than 4 nested indentation levels, but it's way easier like this

        trace!("Updating the dep map for user vars...");
        // Service
        for (_, service) in services.iter() {
            let service = service.lock().await;

            // Config file
            for config_file in service.config_files.iter() {
                // Generator
                for generator in config_file.service_generators.iter() {
                    // Variables
                    for var in generator.arguments.iter() {
                        // Check the type and id
                        if let Some(var_type) = var["type"].as_str() {
                            if var_type == "user_var" {
                                if let Some(id) = var["id"].as_str() {
                                    if let Some(val) = real_user_vars_dependency_map.get_mut(id) {
                                        // Add the service to the already-here list
                                        val.push(service.id.clone());
                                    } else {
                                        // Create a new entry in the dependency map
                                        real_user_vars_dependency_map
                                            .insert(id.to_string(), vec![service.id.clone()]);
                                    }
                                }
                            }

                            if var_type == "ip_var" {
                                if let Some(service_id) = var["get"].as_str() {
                                    if let Some(val) =
                                        real_ip_vars_dependency_map.get_mut(service_id)
                                    {
                                        // Add the service to the already-here list
                                        val.push(service.id.clone());
                                    } else {
                                        // Create a new entry in the dependency map
                                        real_ip_vars_dependency_map.insert(
                                            service_id.to_string(),
                                            vec![service.id.clone()],
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Check the updates
        for (var_id, services_dependent) in real_user_vars_dependency_map.iter() {
            trace!(
                "Saving deps list for variable: {var_id}: {:?}",
                services_dependent
            );

            self.user_vars_db
                .save_dependencies(var_id.clone(), services_dependent.clone())
                .await
                .map_err(|e| format!("Failed to save new dep map for variable {var_id}: {e}"))?;
        }

        for (service_trigger, services_dependent) in real_ip_vars_dependency_map.iter() {
            trace!("Saving deps list for ip deps: {service_trigger}");

            self.ip_updates_db
                .save_dependencies(service_trigger.clone(), services_dependent.clone())
                .await
                .map_err(|e| {
                    format!("Failed to save new dep map for trigger service {service_trigger}: {e}")
                })?;
        }

        trace!("Updated user vars deps!");

        return Ok(());
    }
}

#[async_trait]
impl ServicesRepository for InMemoryServicesRepository {
    async fn list_services(&self) -> Vec<String> {
        let services = self.services.read().await;

        let service_ids = services.keys().cloned().collect::<Vec<String>>();

        return service_ids;
    }

    async fn ensure_services(
        &self,
        services: HashMap<String, ServiceConfig>,
    ) -> Result<(), String> {
        let mut services_write = self.services.write().await;

        for (service_id_str, service) in services {
            let service = self
                .services_db
                .ensure_service(service)
                .await
                .map_err(|e| format!("Failed to ensure service into db: {}", e))?;

            services_write.insert(service_id_str, Arc::new(Mutex::new(service)));
        }

        return Ok(());
    }

    async fn get_assigned_agent(&self, service_id: String) -> Result<Option<String>, String> {
        let service_found = self
            .get_service(service_id.clone())
            .await?
            .ok_or(format!("Service with ID: {} not found", service_id.clone()))?;

        let service_found = service_found.lock().await;

        return Ok(service_found.agent_host_id.clone());
    }

    async fn get_service(&self, service_id: String) -> Result<Option<Arc<Mutex<Service>>>, String> {
        let services = self.services.read().await;

        let service_found = services
            .iter()
            .find(|(id, _)| *id == &service_id)
            .map(|(_, s)| s.clone());

        return Ok(service_found);
    }

    async fn disable_service(&self, service_id: String) -> Result<(), String> {
        trace!("Disabling service: {} in memory and db", service_id);

        self.services_db
            .disable_service(service_id.clone())
            .await
            .map_err(|e| format!("Failed to disable service in db: {}", e))?;

        self.services.write().await.remove(&service_id);

        return Ok(());
    }
}

#[async_trait]
impl Reloadable for InMemoryServicesRepository {
    async fn reload(
        &self,
        config: &Config,
        user_context: Arc<dyn UserContext>,
    ) -> Result<(), String> {
        let services_config = config.services_config.clone();

        for (service_id, service_config) in services_config {
            let service = self
                .services_db
                .ensure_service(service_config)
                .await
                .map_err(|e| format!("Failed to ensure service into db: {}", e))?;

            if let Some(service_mutex) = self.services.write().await.get_mut(&service_id) {
                let mut service_locked = service_mutex.lock().await;

                *service_locked = service;
            } else {
                self.services
                    .write()
                    .await
                    .insert(service_id.clone(), Arc::new(Mutex::new(service)));
            }
        }
        // Useless: it'll be done by the cleanup
        //         let keys = {
        //             let services = self.services.read().await;
        //             services.keys().cloned().collect::<Vec<String>>()
        //         };

        //         for service_id in keys {
        //             if !config.services_config.contains_key(&service_id) {
        //                 let agent_id = self
        //                     .get_assigned_agent(service_id.clone())
        //                     .await
        //                     .map_err(|e| {
        //                         format!("Failed to get assigned agent for service {service_id}: {e}")
        //                     })?;
        //
        //                 if let Some(agent_id) = agent_id {
        //                     user_context
        //                         .println(&format!(
        //                             "Stopping service {service_id} on agent {agent_id} because it has been deleted..."
        //                         ))
        //                         .await;
        //
        //                     let service = self
        //                         .get_service(service_id.clone())
        //                         .await
        //                         .map_err(|e| format!("Failed to get service: {e}"))?
        //                         .ok_or(format!("Service {service_id} not found??"))?;
        //
        //                     let (stop_commands, timeout) = {
        //                         let service = service.lock().await;
        //
        //                         (service.stop_commands.clone(), service.stop_timeout)
        //                     };
        //
        //                     let result = self
        //                         .stop_service
        //                         .stop_service(agent_id.clone(), service_id.clone(), stop_commands, timeout)
        //                         .await
        //                         .map_err(|e| {
        //                             format!("Failed to stop service {service_id} on agent {agent_id}: {e}")
        //                         });
        //
        //                     if let Err(e) = result {
        //                         user_context
        //                             .error_print(&format!(
        //                                 "Failed to stop service {service_id} on agent {agent_id}: {e} !!!"
        //                             ))
        //                             .await;
        //                     }
        //
        //                     // DO NOT remove them here, as they will be cleaned up after
        //                 }
        //             }
        //         }

        self.reload_vars_deps()
            .await
            .map_err(|e| format!("Failed to reload vars deps: {}", e))?;

        user_context.println("Reloaded services configs").await;

        return Ok(());
    }
}
