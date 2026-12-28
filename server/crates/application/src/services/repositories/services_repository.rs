use std::{collections::HashMap, sync::Arc};

use async_trait::async_trait;
use config::service::config::ServiceConfig;
use domain::services::service::Service;
use tokio::sync::Mutex;

#[async_trait]
pub trait ServicesRepository: Send + Sync {
    async fn ensure_services(&self, services: HashMap<String, ServiceConfig>)
    -> Result<(), String>;

    async fn get_assigned_agent(&self, service_id: String) -> Result<Option<String>, String>;

    async fn get_service(&self, service_id: String) -> Result<Option<Arc<Mutex<Service>>>, String>;

    async fn disable_service(&self, service_id: String) -> Result<(), String>;

    async fn list_services(&self) -> Vec<String>;
}
