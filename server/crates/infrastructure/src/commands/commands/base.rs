use application::commands::{cmd_context::CmdContext, repositories::command::Command};
use async_trait::async_trait;
use config::loader::ConfigLoader;

const HELP: &str = "<Yap here>";

pub struct BaseTestCommand;

impl BaseTestCommand {
    pub fn new() -> Self {
        Self {}
    }
}

#[async_trait]
impl Command for BaseTestCommand {
    fn get_name(&self) -> String {
        return String::from("base:test");
    }

    fn get_help(&self) -> String {
        return String::from(HELP);
    }

    async fn execute(&self, context: &CmdContext, args: Vec<String>) -> Result<(), String> {
        return Ok(());
    }
}
