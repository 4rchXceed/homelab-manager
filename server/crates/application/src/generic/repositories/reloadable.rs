use std::sync::Arc;

use async_trait::async_trait;
use config::config::Config;

use crate::interactions::repositories::user_context::UserContext;

#[async_trait]
pub trait Reloadable: Send + Sync {
    async fn reload(
        &self,
        config: &Config,
        user_context: Arc<dyn UserContext>,
    ) -> Result<(), String>;
}
