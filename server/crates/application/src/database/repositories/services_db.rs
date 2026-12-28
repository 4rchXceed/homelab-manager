use async_trait::async_trait;
use config::service::config::ServiceConfig;
use domain::services::service::Service;

#[async_trait]
pub trait ServicesDb: Send + Sync {
    async fn ensure_service(&self, service: ServiceConfig) -> Result<Service, String>;

    async fn update_agent_for(
        &self,
        service_id: String,
        agent_host_id: Option<String>,
    ) -> Result<(), String>;

    async fn disable_service(&self, service_id: String) -> Result<(), String>;

    async fn is_service_dirty(&self, service_id: String) -> Result<bool, String>;

    async fn set_service_dirty(&self, service_id: String, dirty: bool) -> Result<(), String>;
}
