use std::sync::Arc;

use async_trait::async_trait;

use crate::{
    commands::repositories::command::Command, interactions::repositories::user_context::UserContext,
};

#[async_trait]
pub trait CommandsManager: Send + Sync {
    async fn register_command(&self, command: Arc<dyn Command>);

    async fn execute_command(
        &self,
        command_name: &str,
        args: &[String],
        user_context: Arc<dyn UserContext>,
    );
}
