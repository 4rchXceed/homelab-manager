use std::sync::Arc;

use config::config::Config;

use crate::{
    generic::repositories::reloadable::Reloadable,
    interactions::repositories::user_context::UserContext,
};

#[derive(Clone)]
pub struct ConfigReloader {
    reloadables: Vec<Arc<dyn Reloadable>>,
}

impl ConfigReloader {
    pub fn new(reloadables: Vec<Arc<dyn Reloadable>>) -> Self {
        Self { reloadables }
    }

    pub async fn reload(
        &self,
        new_config: Config,
        user_context: Arc<dyn UserContext>,
    ) -> Result<(), String> {
        for reloadable in self.reloadables.iter() {
            reloadable.reload(&new_config, user_context.clone()).await?;
        }

        Ok(())
    }
}
