use std::collections::HashMap;

use application::{
    agent::repositories::agents_repository::AgentsRepository,
    database::repositories::ip_updates_db::IpUpdatesDb,
    services::repositories::services_repository::ServicesRepository,
    var_provider::{context::VarProviderContext, repositories::var_provider::VarProvider},
};
use async_trait::async_trait;
use config::service::config_file::generator::config::VariableArguments;
use domain::user_vars::dependency_types::DependencyType;
use turso::core::alloc::Arc;

use crate::var_provider::types::errors::VariableProviderError;

pub struct IpVarProvider {
    services_repository: Arc<dyn ServicesRepository>,
    agents_repository: Arc<dyn AgentsRepository>,
    ip_updates_db: Arc<dyn IpUpdatesDb>,
}

impl IpVarProvider {
    pub fn new(
        services_repository: Arc<dyn ServicesRepository>,
        agents_repository: Arc<dyn AgentsRepository>,
        ip_updates_db: Arc<dyn IpUpdatesDb>,
    ) -> Self {
        return Self {
            services_repository,
            agents_repository,
            ip_updates_db,
        };
    }
}

#[async_trait]
impl VarProvider for IpVarProvider {
    fn get_name(&self) -> String {
        return String::from("ip_var");
    }

    async fn process(
        &self,
        args: VariableArguments,
        _service_id: String,
        context: VarProviderContext,
    ) -> Result<String, String> {
        let service_id = args["get"]
            .as_str()
            .ok_or(VariableProviderError::IpVarGetRequired.to_string())?;

        let required = args["required"].as_bool().unwrap_or(true);

        let default_ip = args["default_ip"].as_str().map(|s| s.to_string());

        if !required && default_ip.is_none() {
            return Err(VariableProviderError::IpVarDefaultIpRequiredIfNotRequired(
                service_id.to_string(),
            )
            .to_string());
        }

        let agent_id_str = self
            .services_repository
            .get_assigned_agent(service_id.to_string())
            .await
            .map_err(|e| {
                VariableProviderError::IpVarFailedToGetServiceAssignedAgent(e).to_string()
            })?;

        let ip = match agent_id_str {
            Some(agent_id_str) => {
                self.agents_repository
                    .get_agent_from_id(agent_id_str.clone())
                    .await
                    .ok_or(VariableProviderError::AgentNotFound(agent_id_str).to_string())?
                    .ip
            }
            None => {
                if required {
                    return Err(VariableProviderError::IpVarAgentNotAssigned(
                        service_id.to_string(),
                    )
                    .to_string());
                } else {
                    let default_ip = default_ip.ok_or(
                        VariableProviderError::IpVarDefaultIpRequiredIfNotRequired(
                            service_id.to_string(),
                        )
                        .to_string(),
                    )?;

                    context.user_context.println(&format!(
                        "[WARN]: Using default ip: {default_ip} as the ip of the service {service_id} because the it has no assigned agent."
                    )).await;

                    default_ip
                }
            }
        };

        return Ok(ip);
    }

    async fn get_dependant_services(
        &self,
        service_id: String,
    ) -> Result<HashMap<DependencyType, String>, String> {
        let deps = self
            .ip_updates_db
            .get_dependencies(service_id.clone())
            .await
            .map_err(|e| format!("Failed to get dependencies: {e}"))?;

        let dependant_services = deps
            .iter()
            .map(|dep| (DependencyType::AgentChange, dep.clone()))
            .collect();

        return Ok(dependant_services);
    }
}
