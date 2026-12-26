use async_trait::async_trait;
use config::config::Config;
use domain::config::compare_result::ConfigCompareResult;

#[async_trait]
pub trait ConfigDb: Send + Sync {
    async fn get_last_config(&self) -> Result<Option<String>, String>;

    async fn compare_configs(&self, new_config: &Config) -> Result<ConfigCompareResult, String>;

    async fn update_config(
        &self,
        new_config: &Config,
        new_config_raw: String,
    ) -> Result<(), String>;
}
