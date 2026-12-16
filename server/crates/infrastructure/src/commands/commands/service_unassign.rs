use application::commands::{cmd_context::CmdContext, repositories::command::Command};
use async_trait::async_trait;

const HELP: &str = "This command unassigns a service from its current agent and stops it.
This will also update any dependant services (example: ip_var)
!! This will *stop* the service, and it won't be restarted until it is assigned to a new agent. !!
If you're searching to reassign a service to a new agent, please use the `service:assign` command instead.
Use with caution: may cause downtimes if used wrongly.
Usage: service unassign <service_id>
";

pub struct ServiceUnassignCommand;

impl ServiceUnassignCommand {
    pub fn new() -> Self {
        Self {}
    }
}

#[async_trait]
impl Command for ServiceUnassignCommand {
    fn get_name(&self) -> String {
        return String::from("service:unassign");
    }

    fn get_help(&self) -> String {
        return String::from(HELP);
    }

    async fn execute(&self, context: &CmdContext, args: Vec<String>) -> Result<(), String> {
        let service_id = args
            .get(0)
            .ok_or(String::from("Missing <service_id> argument"))?;

        context
            .user_context
            .println(&format!("Unassigning service {service_id}..."))
            .await;

        context
            .service_unassign
            .stop_and_unassign(service_id.clone(), context.user_context.clone())
            .await?;

        return Ok(());
    }
}
