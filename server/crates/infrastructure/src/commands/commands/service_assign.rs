use application::commands::{cmd_context::CmdContext, repositories::command::Command};
use async_trait::async_trait;

const HELP: &str = "This command assigns a service to an agent:
This will regenerate the service's configuration files and start the service on the assigned agent.
!! This also stops the service on the previous agent if it was assigned to one !!
Use with caution.
Usage: service:assign <service_id> <agent_id> <force>
force: optional, if true, the service will be assigned to the new agent even if it is dirty. If false or not provided, the service will not be assigned if it is dirty.
dirty => means that the service has a half-generated configuration.";

pub struct ServiceAssignCommand;

impl ServiceAssignCommand {
    pub fn new() -> Self {
        Self {}
    }
}

#[async_trait]
impl Command for ServiceAssignCommand {
    fn get_name(&self) -> String {
        return String::from("service:assign");
    }

    fn get_help(&self) -> String {
        return String::from(HELP);
    }

    async fn execute(&self, context: &CmdContext, args: Vec<String>) -> Result<(), String> {
        let service_id = args.get(0).ok_or("Missing service_id argument")?;
        let agent_id = args.get(1).ok_or("Missing agent_id argument")?;
        let force = args.get(2).map(|s| s == "true").unwrap_or(false);

        context
            .user_context
            .println(&format!(
                "Assigning service {service_id} to agent {agent_id}..."
            ))
            .await;

        context
            .service_assign
            .assign_to(
                service_id.clone(),
                agent_id.clone(),
                context.user_context.clone(),
                force,
            )
            .await
            .map_err(|e| format!("Failed to assign {service_id} to {agent_id}: {e}"))?;

        return Ok(());
    }
}
