use application::commands::{cmd_context::CmdContext, repositories::command::Command};
use async_trait::async_trait;

pub struct TestCliCommand;

impl TestCliCommand {
    pub fn new() -> Self {
        Self {}
    }
}

#[async_trait]
impl Command for TestCliCommand {
    fn get_name(&self) -> String {
        return String::from("cli:test");
    }

    fn get_help(&self) -> String {
        return String::from(
            "This command will test the CLI. This is used to debug problems with the CLI (client or server).",
        );
    }

    async fn execute(&self, context: &CmdContext, args: Vec<String>) -> Result<(), String> {
        context
            .user_context
            .println("This message is printed normally")
            .await;

        context
            .user_context
            .error_print("This message is printed as an error")
            .await;

        context
            .user_context
            .println(&format!(
                "First argument: {}",
                args.get(0).unwrap_or(&String::from("None"))
            ))
            .await;

        let input = context
            .user_context
            .prompt("Please enter some input:")
            .await
            .map_err(|e| e.to_string())?;

        context
            .user_context
            .println(&format!("You entered: {}", input))
            .await;

        context.user_context.print("This").await;

        context.user_context.print(" message").await;

        context.user_context.print(" is").await;

        context.user_context.print(" on a single line").await;

        context.user_context.println("\n").await;

        return Ok(());
    }
}
