use application::commands::{cmd_context::CmdContext, repositories::command::Command};
use async_trait::async_trait;

const HELP: &str = "This command is used to get a variable and it's informations from the database.
It takes the variable as argument and returns the value of the variable if it exists. It also shows which services are using the variable.
Warning: This can leak sensitive information, as variables can contain secrets. Use with caution.
Usage: var:get <variable-id>";

pub struct VarGetCommand;

impl VarGetCommand {
    pub fn new() -> Self {
        Self {}
    }
}

#[async_trait]
impl Command for VarGetCommand {
    fn get_name(&self) -> String {
        return String::from("var:get");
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

        context
            .user_context
            .println(&format!("Informations for the variable with id: {var_id}"))
            .await;

        context.user_context.println("Note: a variable without a value nor dependencies can be a non-existant variable, or a variable that has never been evaluated\n").await; // Additional \n

        let result = context
            .user_vars_db
            .get_value(var_id.clone())
            .await
            .map_err(|e| format!("Failed to get the variable's value: {e}"))?;

        let value = match result {
            Some(v) => format!("Value: {v}"),
            None => String::from("No value assigned"),
        };

        context.user_context.println(&value).await;

        context.user_context.print("\n").await; // Additional \n

        let dependencies = context
            .user_vars_db
            .get_dependencies(var_id.clone())
            .await
            .map_err(|e| format!("Failed to get the variable's dependencies: {e}"))?;

        if dependencies.len() > 0 {
            context
                .user_context
                .println("Services using this variable:")
                .await;

            for dep in dependencies {
                context.user_context.println(&format!("- {dep}")).await;
            }
        } else {
            context.user_context.println("No dependencies found").await;
        }

        return Ok(());
    }
}
