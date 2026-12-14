use std::collections::HashMap;
use std::sync::Arc;

use application::generators::repositories::generator_config_registry::GeneratorConfigRepository;
use application::generic::repositories::reloadable::Reloadable;
use application::interactions::repositories::user_context::UserContext;
use async_trait::async_trait;
use config::config::Config;
use config::generator::config::GeneratorBaseConfig;
use tokio::sync::RwLock;

pub struct InMemoryGeneratorConfigRepository {
    configs: Arc<RwLock<HashMap<String, GeneratorBaseConfig>>>,
}

impl InMemoryGeneratorConfigRepository {
    pub fn new() -> Self {
        return Self {
            configs: Arc::new(RwLock::new(HashMap::new())),
        };
    }

    pub async fn get_configs_testonly(&self) -> HashMap<String, GeneratorBaseConfig> {
        let configs_lock = self.configs.read().await;

        return configs_lock.clone();
    }
}

#[async_trait]
impl GeneratorConfigRepository for InMemoryGeneratorConfigRepository {
    async fn get_config(&self, name: String) -> Option<GeneratorBaseConfig> {
        let configs_lock = self.configs.read().await;

        return configs_lock.get(&name).cloned();
    }
}

#[async_trait]
impl Reloadable for InMemoryGeneratorConfigRepository {
    async fn reload(
        &self,
        config: &Config,
        user_context: Arc<dyn UserContext>,
    ) -> Result<(), String> {
        let mut configs_lock = self.configs.write().await;

        *configs_lock = config.generators_config.clone();

        user_context.println("Reloaded generator configs").await;

        return Ok(());
    }
}
