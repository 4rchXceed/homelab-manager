use application::commands::{cmd_context::CmdContext, repositories::command::Command};
use async_trait::async_trait;

const HELP: &str = "Stops the homelab daemon.
This will only stop the homelab-manager process, not the services or systems.
! this is NOT a graceful shutdown, it will just kill the process. (exit code 0)
Note: this will probably restart the homelab-manager process since the official services managers configs are configured to restart the process if it stops.
That said if you really want to stop the homelab-manager process, you can use the systemctl command (or equivalent) to stop it.
A warning will be displayed.
Usage: daemon:stop";

pub struct DaemonStopCommand;

impl DaemonStopCommand {
    pub fn new() -> Self {
        Self {}
    }
}

#[async_trait]
impl Command for DaemonStopCommand {
    fn get_name(&self) -> String {
        return String::from("daemon:stop");
    }

    fn get_help(&self) -> String {
        return String::from(HELP);
    }

    async fn execute(&self, context: &CmdContext, _args: Vec<String>) -> Result<(), String> {
        context.user_context.println("Note: this is NOT a graceful shutdown, it will just kill the process. (exit code 0)").await;
        context.user_context.println("Note (2): this will probably restart the homelab-manager process since the official services managers configs are configured to restart the process if it stops.").await;
        context
            .user_context
            .println("More informations with 'cli:help daemon:stop'")
            .await;

        let result = context
            .user_context
            .prompt("Do you really want to stop the homelab-manager daemon process (y/N)?")
            .await
            .map_err(|e| format!("Failed to read from input: {e}!"))?;

        if result.to_lowercase() != "y" {
            context.user_context.println("Aborting...").await;
            return Ok(());
        }

        std::process::exit(0);
    }
}
