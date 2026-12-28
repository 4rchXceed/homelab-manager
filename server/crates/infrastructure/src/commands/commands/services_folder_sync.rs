use application::commands::{cmd_context::CmdContext, repositories::command::Command};
use async_trait::async_trait;

const HELP: &str = "This command will sync the 'services' folder from the server to the agent.
Run this when you made a change to a file in the services folder on the server and want to sync it to the agent.
It doesn't sync files that are removed from the server's services folder, so if you removed a file from the server's services folder, you need to manually remove it from the agent's services folder.
Usage: services:folder-sync [timeout]
timeout: optional, how long to wait for the agent to respond, in seconds. Default is 120 seconds.
Note: it does this for all agents, so if you have multiple agents, it will sync the services folder to all of them.";

pub struct ServicesFolderSyncCommand;

impl ServicesFolderSyncCommand {
    pub fn new() -> Self {
        Self {}
    }
}

#[async_trait]
impl Command for ServicesFolderSyncCommand {
    fn get_name(&self) -> String {
        return String::from("services:folder-sync");
    }

    fn get_help(&self) -> String {
        return String::from(HELP);
    }

    async fn execute(&self, context: &CmdContext, args: Vec<String>) -> Result<(), String> {
        let timeout = if let Some(arg) = args.get(0) {
            let timeout = arg
                .parse::<u64>()
                .map_err(|e| format!("Invalid timeout value: {e}"))?;

            Some(std::time::Duration::from_secs(timeout))
        } else {
            None
        };

        context
            .user_context
            .println("Syncing services folder to all agents...")
            .await;

        context
            .sync_services_folder
            .sync_for_all_agents(timeout, context.user_context.clone())
            .await
            .map_err(|e| format!("Failed to sync services folder: {e}"))?;

        context
            .user_context
            .println("Successfully synced services folder to all agents.")
            .await;

        return Ok(());
    }
}
