use application::commands::{cmd_context::CmdContext, repositories::command::Command};
use async_trait::async_trait;

const HELP: &str = "This commands lists the names of all the variables in the database, without showing their values.
To see the value of a variable, use the var:get command.
Usage: var:list";

pub struct VarListCommand;

impl VarListCommand {
    pub fn new() -> Self {
        Self {}
    }
}

#[async_trait]
impl Command for VarListCommand {
    fn get_name(&self) -> String {
        return String::from("var:list");
    }

    fn get_help(&self) -> String {
        return String::from(HELP);
    }

    async fn execute(&self, context: &CmdContext, _args: Vec<String>) -> Result<(), String> {
        let vars = context
            .user_vars_db
            .list_all()
            .await
            .map_err(|e| format!("Failed to list the variables: {e}"))?;

        context
            .user_context
            .println("Variables in the database:")
            .await;

        for var in vars {
            context.user_context.println(&format!("- {var}")).await;
        }

        context.user_context.println("Note: A variable is only added to the database after it has been evaluated at least once, so some variables may be missing...").await;

        return Ok(());
    }
}
