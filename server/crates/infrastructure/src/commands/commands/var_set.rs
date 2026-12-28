use application::commands::{cmd_context::CmdContext, repositories::command::Command};
use async_trait::async_trait;

const HELP: &str = "Sets a variable's value in the database.
It will also reload services that depend on the variable, if any.
Two ways to use this command:
1. var:set <variable-id> <value>
2. var:set <variable-id> (then the value will be read from \"stdin\")
Usage: var:set <variable-id> [value]";

pub struct VarSetCommand;

impl VarSetCommand {
    pub fn new() -> Self {
        Self {}
    }
}

#[async_trait]
impl Command for VarSetCommand {
    fn get_name(&self) -> String {
        return String::from("var:set");
    }

    fn get_help(&self) -> String {
        return String::from(HELP);
    }

    async fn execute(&self, context: &CmdContext, args: Vec<String>) -> Result<(), String> {
        let var_id = if let Some(id) = args.get(0) {
            id.clone()
        } else {
            return Err(String::from("Variable ID is required"));
        };

        let value = if let Some(val) = args.get(1) {
            val.clone()
        } else {
            // Read from stdin
            context
                .user_context
                .prompt("The new value: ")
                .await
                .map_err(|e| format!("Error while reading stdin: {e}"))?
        };

        let dependent_services = context
            .user_vars_db
            .get_dependencies(var_id.clone())
            .await
            .map_err(|e| format!("Error while getting dependent services: {e}"))?;

        context
            .user_vars_db
            .save_value(var_id.clone(), value)
            .await
            .map_err(|e| format!("Error while setting variable value: {e}"))?;

        context
            .user_context
            .println(&format!(
                "Variable '{}' has been set successfully... Reloading dependencies if any...",
                var_id
            ))
            .await;

        for service in dependent_services {
            let result = context
                .regenerate_service
                .regenerate(service.clone(), context.user_context.clone())
                .await;

            match result {
                Ok(_) => {
                    context
                        .user_context
                        .println(&format!(
                            "Service '{}' has been reloaded successfully.",
                            service
                        ))
                        .await;
                }
                Err(e) => {
                    context
                        .user_context
                        .println(&format!(
                            "Error while reloading service '{}': {}",
                            service, e
                        ))
                        .await;
                }
            }
        }

        return Ok(());
    }
}
