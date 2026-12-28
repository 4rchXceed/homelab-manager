use application::commands::{cmd_context::CmdContext, repositories::command::Command};
use async_trait::async_trait;

const HELP: &str = "Runs a start/stop command for a service (on an agent if stop). !! This command differs from service:assign & service:stop, as it doesn't do ANY validation.
This command is useful for fixing a service that is not running properly.
Usage: service:run start <service-id>
Or: service:run stop <service-id> <agent-id>";

pub struct ServiceRunCommand;

impl ServiceRunCommand {
    pub fn new() -> Self {
        Self {}
    }
}

#[async_trait]
impl Command for ServiceRunCommand {
    fn get_name(&self) -> String {
        return String::from("service:run");
    }

    fn get_help(&self) -> String {
        return String::from(HELP);
    }

    async fn execute(&self, context: &CmdContext, args: Vec<String>) -> Result<(), String> {
        let action = if let Some(act) = args.get(0) {
            act.clone()
        } else {
            return Err(String::from("Action is required (start/stop)"));
        };

        let service_id = if let Some(id) = args.get(1) {
            id.clone()
        } else {
            return Err(String::from("Service ID is required"));
        };

        match action.as_str() {
            "start" => {
                context
                    .user_context
                    .println(&format!("Starting service: {service_id}..."))
                    .await;

                context
                    .start_service
                    .start_service(service_id.clone())
                    .await
                    .map_err(|e| format!("Error while starting service: {e}"))?;
            }
            "stop" => {
                context
                    .user_context
                    .println(&format!("Stopping service: {service_id}..."))
                    .await;

                let agent_id = if let Some(id) = args.get(2) {
                    id.clone()
                } else {
                    return Err(String::from("Agent ID is required for stopping a service"));
                };

                context
                    .stop_service
                    .stop_service_only_ids(service_id.clone(), agent_id.clone())
                    .await
                    .map_err(|e| format!("Error while stopping service: {e}"))?;
            }
            _ => {
                return Err(String::from(
                    "Invalid action. Use 'start' or 'stop' as the first argument.",
                ));
            }
        }

        return Ok(());
    }
}
