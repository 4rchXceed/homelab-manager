use application::commands::{cmd_context::CmdContext, repositories::command::Command};
use async_trait::async_trait;

const HELP: &str = "This command will force-regenerate the configuration of a service.
This can be useful when a service's configuration is corrupted or when you want to apply changes made to the services folder.
Usage: services:regenerate <service-id>";

pub struct ServiceRegenerateCommand;

impl ServiceRegenerateCommand {
    pub fn new() -> Self {
        Self {}
    }
}

#[async_trait]
impl Command for ServiceRegenerateCommand {
    fn get_name(&self) -> String {
        return String::from("service:regenerate");
    }

    fn get_help(&self) -> String {
        return String::from(HELP);
    }

    async fn execute(&self, context: &CmdContext, args: Vec<String>) -> Result<(), String> {
        let service_id = if let Some(id) = args.get(0) {
            id.clone()
        } else {
            return Err(String::from("Service ID is required"));
        };

        context
            .user_context
            .println(&format!("Regenerating service: {service_id}"))
            .await;

        context
            .regenerate_service
            .regenerate(service_id.clone(), context.user_context.clone())
            .await
            .map_err(|e| format!("Error while regenerating service: {e}"))?;

        return Ok(());
    }
}
