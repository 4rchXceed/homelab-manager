use crate::commands::cmd_context::CmdContext;
use async_trait::async_trait;

#[async_trait]
pub trait Command: Send + Sync {
    fn get_name(&self) -> String;

    fn get_help(&self) -> String;

    async fn execute(&self, context: &CmdContext, args: Vec<String>) -> Result<(), String>;
}
