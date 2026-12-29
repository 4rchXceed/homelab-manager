use application::commands::{cmd_context::CmdContext, repositories::command::Command};
use async_trait::async_trait;
use config::runtime::config::ConfigRuntime;

const HELP: &str = "This command manages the runtime configuration.
This runtime configuration is a separate config that allows to write down the desired state of the services and their assignments to agents.
Example runtime configuration:
assignments:
  service1: agent1
  service2: agent2
  service3: agent1
The command:
There are two main functionalities of this command:
- Load a runtime configuration from a file and apply it to the system.
- Dump the current runtime configuration to a file.
Usage: config:runtime [load <file_path>] [dump [file_path]]
Note: when dumping the current runtime configuration, if no file path is provided, the configuration will be printed to the console.";

pub struct ConfigRuntimeCommand;

impl ConfigRuntimeCommand {
    pub fn new() -> Self {
        Self {}
    }
}

#[async_trait]
impl Command for ConfigRuntimeCommand {
    fn get_name(&self) -> String {
        return String::from("config:runtime");
    }

    fn get_help(&self) -> String {
        return String::from(HELP);
    }

    async fn execute(&self, context: &CmdContext, args: Vec<String>) -> Result<(), String> {
        let subcommand = args
            .get(0)
            .ok_or("No subcommand provided. Use 'load' or 'dump'.")?;

        match subcommand.as_str() {
            "load" => {
                let file_path = args
                    .get(1)
                    .ok_or("File path argument required when using the load subcommand")?;

                let runtime_config = ConfigRuntime::from_file(file_path)
                    .map_err(|e| format!("Failed to load runtime config from file: {}", e))?;

                let changes = context
                    .runtime_config_manager
                    .calculate_changes(runtime_config)
                    .await
                    .map_err(|e| format!("Failed to calculate the changes required: {e}"))?;

                context
                    .user_context
                    .println("Do you really want to apply these changes? (yes/no): ")
                    .await;

                if !changes.services_to_change_agent.is_empty() {
                    context
                        .user_context
                        .println("These services will CHANGE their assignments:")
                        .await;
                }

                for (service, (old_agent, new_agent)) in &changes.services_to_change_agent {
                    context
                        .user_context
                        .println(&format!(
                            "- Service: {}, Old Agent: {}, New Agent: {}",
                            service, old_agent, new_agent
                        ))
                        .await;
                }

                if !changes.services_to_start.is_empty() {
                    context
                        .user_context
                        .println("These \"new\" servies will be STARTED:")
                        .await;
                }

                for (service, new_agent) in &changes.services_to_start {
                    context
                        .user_context
                        .println(&format!("- Service: {}, New Agent: {}", service, new_agent))
                        .await;
                }

                if !changes.services_to_stop.is_empty() {
                    context
                        .user_context
                        .println("These services will be STOPPED:")
                        .await;
                }

                for (service, old_agent) in &changes.services_to_stop {
                    context
                        .user_context
                        .println(&format!(
                            "- Service: {}, currently running on: {}",
                            service, old_agent
                        ))
                        .await;
                }

                let result = context.user_context.prompt("So, is that REALLY what you want? Note: an error here can have a big impact! (y/N)").await.map_err(|e|format!("Failed to read user input: {e}"))?;

                if result.to_lowercase() == "y" || result.to_lowercase() == "yes" {
                    context
                        .runtime_config_manager
                        .apply_changes(changes, context.user_context.clone())
                        .await
                        .map_err(|e| format!("Failed to apply the changes: {e}"))?;

                    context
                        .user_context
                        .println("Changes applied successfully.")
                        .await;
                } else {
                    context
                        .user_context
                        .println("Operation cancelled by user.")
                        .await;
                }
            }
            "dump" => {
                let file_path = args.get(1);

                let runtime_config = context
                    .runtime_config_manager
                    .generate_config()
                    .await
                    .map_err(|e| format!("Failed to get current runtime config: {e}"))?;

                match file_path {
                    Some(path) => {
                        runtime_config
                            .write_to_file(path)
                            .map_err(|e| format!("Failed to dump runtime config to file: {e}"))?;

                        context
                            .user_context
                            .println(&format!(
                                "Current runtime configuration dumped to file: {}",
                                path
                            ))
                            .await;
                    }
                    None => {
                        let config_str = runtime_config
                            .to_yaml()
                            .map_err(|e| format!("Failed to dump config to YAML String: {e}"))?;

                        context.user_context.print(&config_str).await;
                        context.user_context.print("\n").await;
                    }
                }
            }
            _ => {
                return Err(format!(
                    "Unknown subcommand {}. Use 'load' or 'dump'.",
                    subcommand
                ));
            }
        }

        return Ok(());
    }
}
