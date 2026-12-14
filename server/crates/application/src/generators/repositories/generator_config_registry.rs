use async_trait::async_trait;
use config::generator::config::GeneratorBaseConfig;

#[async_trait]
pub trait GeneratorConfigRepository: Send + Sync {
    async fn get_config(&self, name: String) -> Option<GeneratorBaseConfig>;
}
