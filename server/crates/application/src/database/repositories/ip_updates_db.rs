use async_trait::async_trait;

#[async_trait]
pub trait IpUpdatesDb: Send + Sync {
    async fn get_dependencies(&self, service_trigger_id: String) -> Result<Vec<String>, String>;

    async fn save_dependencies(
        &self,
        service_trigger_id: String,
        dependencies: Vec<String>,
    ) -> Result<(), String>;
}
