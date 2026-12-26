use std::sync::Arc;

use domain::user_vars::dependency_types::DependencyType;

use crate::{
    interactions::repositories::user_context::UserContext,
    services::{
        repositories::services_repository::ServicesRepository,
        usecases::regenerate::RegenerateService,
    },
    var_provider::repositories::var_provider_registry::VarProviderRegistry,
};

#[derive(Clone)]
pub struct UpdateDependants {
    services_repo: Arc<dyn ServicesRepository>,
    var_provider_registry: Arc<dyn VarProviderRegistry>,
    regenerate_service: RegenerateService,
}

impl UpdateDependants {
    pub fn new(
        var_provider_registry: Arc<dyn VarProviderRegistry>,
        regenerate_service: RegenerateService,
        services_repo: Arc<dyn ServicesRepository>,
    ) -> Self {
        return Self {
            var_provider_registry,
            regenerate_service,
            services_repo,
        };
    }

    async fn update(
        &self,
        service_id: String,
        user_context: Arc<dyn UserContext>,
        dep_type: DependencyType,
    ) -> Result<(), String> {
        let dependant_services = self
            .var_provider_registry
            .get_dependants(service_id.clone(), dep_type)
            .await
            .map_err(|e| format!("Failed to get dependant services: {e}"))?;

        if dependant_services.len() > 0 {
            user_context
                .println(&format!(
                    "Service {service_id} has {} dependants services that need an update...",
                    dependant_services.len()
                ))
                .await;
        }

        for service_id in dependant_services {
            let has_agent = self
                .services_repo
                .get_assigned_agent(service_id.clone())
                .await
                .map_err(|e| format!("Failed to get assigned agent: {e}"))?;

            if has_agent.is_some() {
                self.regenerate_service
                    .regenerate(service_id, user_context.clone())
                    .await
                    .map_err(|e| format!("Failed to regenerate service: {e}"))?;
                //
                //                 if let Err(e) = result {
                //                     error!("Failed to regenerate service: {e}");
                //
                //                     user_context
                //                         .error_print(&format!("Failed to regenerate service: {e} !!"))
                //                         .await;
                //                 }
            }
        }

        return Ok(());
    }

    pub async fn update_when_assignment_change(
        &self,
        service_id: String,
        user_context: Arc<dyn UserContext>,
    ) -> Result<(), String> {
        self.update(service_id, user_context, DependencyType::AgentChange)
            .await
    }

    pub async fn update_when_config_change(
        &self,
        service_id: String,
        user_context: Arc<dyn UserContext>,
    ) -> Result<(), String> {
        self.update(service_id, user_context, DependencyType::ConfigChange)
            .await
    }
}
