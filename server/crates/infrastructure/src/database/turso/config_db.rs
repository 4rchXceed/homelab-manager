use std::sync::Arc;

use application::database::repositories::config_db::ConfigDb;
use async_trait::async_trait;
use config::config::Config;
use domain::config::compare_result::ConfigCompareResult;

use crate::{
    database::turso::{compared_config::ComparedConfig, connection::TursoDbConnection},
    sql,
};

pub struct TursoConfigDb {
    database_conn: Arc<TursoDbConnection>,
}

impl TursoConfigDb {
    pub fn new(database_conn: Arc<TursoDbConnection>) -> Self {
        return Self { database_conn };
    }
}

#[async_trait]
impl ConfigDb for TursoConfigDb {
    async fn compare_configs(&self, new_config: &Config) -> Result<ConfigCompareResult, String> {
        let mut last_config = self
            .database_conn
            .fetch(sql!(get_last_config), ())
            .await
            .map_err(|e| format!("Failed to query last config from database: {}", e))?;

        let first_row = last_config
            .next()
            .await
            .map_err(|e| format!("Failed to get first row: {e}"))?
            .ok_or("Database not initialized correctly")?;

        let last_config_json: Option<String> = first_row
            .get(0)
            .map_err(|e| format!("Failed to get field: {e}"))?;

        let last_config = if let Some(config_json) = last_config_json {
            serde_json::from_str::<ComparedConfig>(&config_json)
                .map_err(|e| format!("Failed to deserialize last config: {}", e))?
        } else {
            return Ok(ConfigCompareResult::no_changes());
        };

        let new_compared_config = ComparedConfig::from_config(new_config);

        let compare_result = last_config.compare(&new_compared_config);

        Ok(compare_result)
    }

    async fn update_config(&self, new_config: &Config) -> Result<(), String> {
        let compared_config = ComparedConfig::from_config(new_config);

        let serialized_config = serde_json::to_string(&compared_config)
            .map_err(|e| format!("Failed to serialize config: {}", e))?;

        self.database_conn
            .execute(sql!(set_last_config), (serialized_config,))
            .await
            .map_err(|e| format!("Failed to update config in database: {}", e))?;

        Ok(())
    }
}
