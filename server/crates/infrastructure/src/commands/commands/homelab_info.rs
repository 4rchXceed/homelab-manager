use std::collections::HashMap;

use application::commands::{cmd_context::CmdContext, repositories::command::Command};
use async_trait::async_trait;

const HELP: &str = "Gets informations about the current state of the homelab.
It displays:
- A list of all services, their state (running/...), their assigned agent (if any), and more...
- A list of all agents, their state (online/offline), and the services assigned to them
Parameters can be passed to this command to get only the information about a specific service or agent.
Usage: homelab:info [service <service-id>] [agent <agent-id>]";

pub struct HomelabInfoCommand;

impl HomelabInfoCommand {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn list_services(&self, context: &CmdContext) -> Result<(), String> {
        let stdout = context.user_context.clone();

        let services = context.services_repo.list_services().await;

        stdout.println("Services:").await;

        for service_id in services {
            self.show_service(service_id.clone(), context).await?;
        }

        Ok(())
    }

    pub async fn show_service(
        &self,
        service_id: String,
        context: &CmdContext,
    ) -> Result<(), String> {
        let stdout = context.user_context.clone();

        let service_locked = context
            .services_repo
            .get_service(service_id.clone())
            .await
            .map_err(|e| format!("Failed to get the details of the service {service_id}: {e}"))?
            .ok_or(format!("Service {service_id} not found??"))?;

        let service = service_locked.lock().await;

        let run_text = if let Some(agent_id) = service.agent_host_id.clone() {
            format!("Running on agent: {}", agent_id)
        } else {
            String::from("Not assigned to any agent")
        };

        let is_dirty = context
            .services_db
            .is_service_dirty(service_id.clone())
            .await
            .map_err(|e| format!("Failed to check if the service {service_id} is dirty: {e}"))?;

        let dirty_text = if is_dirty {
            "! service is dirty: needs to be regenerated"
        } else {
            ""
        };

        stdout
            .println(&format!(
                "- Service '{}' => {}. {}",
                service_id, run_text, dirty_text
            ))
            .await;

        Ok(())
    }

    pub async fn list_agents_with_services(
        &self,
        context: &CmdContext,
    ) -> Result<HashMap<String, Vec<String>>, String> {
        let services = context.services_repo.list_services().await;

        let mut services_map: HashMap<String, String> = HashMap::new();

        for service_id in services {
            let service_locked = context
                .services_repo
                .get_service(service_id.clone())
                .await
                .map_err(|e| format!("Failed to get the details of the service {service_id}: {e}"))?
                .ok_or(format!("Service {service_id} not found??"))?;

            let service = service_locked.lock().await;

            if let Some(agent_id) = service.agent_host_id.clone() {
                services_map.insert(service_id.clone(), agent_id.clone());
            }
        }

        let mut agents_with_services: HashMap<String, Vec<String>> = HashMap::new();

        for (service_id, agent_id) in services_map {
            agents_with_services
                .entry(agent_id.clone())
                .and_modify(|existing_services| {
                    existing_services.push(service_id.clone());
                })
                .or_insert_with(|| vec![])
                .push(service_id.clone());
        }

        Ok(agents_with_services)
    }

    pub async fn list_agents(&self, context: &CmdContext) -> Result<(), String> {
        let stdout = context.user_context.clone();

        let agents = context.agents_repo.get_all_agents().await;

        stdout.println("Agents:").await;

        let agents_with_services = self.list_agents_with_services(context).await?;

        for agent_id in agents {
            self.show_agent(agent_id.clone(), context, &agents_with_services)
                .await?;
        }

        Ok(())
    }

    pub async fn show_agent(
        &self,
        agent_id: String,
        context: &CmdContext,
        agents_with_services: &HashMap<String, Vec<String>>,
    ) -> Result<(), String> {
        let stdout = context.user_context.clone();

        let agent = context
            .agents_repo
            .get_agent_from_id(agent_id.clone())
            .await
            .ok_or(format!("Agent '{agent_id}' is not found??"))?;

        let services_running = agents_with_services
            .get(&agent_id)
            .ok_or(format!("Agent '{agent_id}' is not found in hashmap??"))?;

        let agent_net = context.agents_repo.get_agent_net(agent_id.clone()).await;

        let agent_status = if agent_net.is_some() {
            "Online"
        } else {
            "Offline"
        };

        stdout
            .println(&format!(
                "- Agent '{}' (ip: {}) => {}. {} services running:",
                agent_id,
                agent.ip,
                agent_status,
                services_running.len()
            ))
            .await;

        for service_id in services_running {
            stdout.println(&format!("  - {}", service_id)).await;
        }

        Ok(())
    }
}

#[async_trait]
impl Command for HomelabInfoCommand {
    fn get_name(&self) -> String {
        return String::from("homelab:info");
    }

    fn get_help(&self) -> String {
        return String::from(HELP);
    }

    async fn execute(&self, context: &CmdContext, args: Vec<String>) -> Result<(), String> {
        let sub_command_op = args.get(0);

        match sub_command_op {
            Some(sub_command) => match sub_command.as_str() {
                "service" => {
                    let service_id = if let Some(id) = args.get(1) {
                        id.clone()
                    } else {
                        return Err(String::from("Service ID is required"));
                    };

                    context
                        .user_context
                        .println(&format!("Service '{service_id}':"))
                        .await;

                    self.show_service(service_id.clone(), context).await?;
                }
                "agent" => {
                    let agent_id = if let Some(id) = args.get(1) {
                        id.clone()
                    } else {
                        return Err(String::from("Agent ID is required"));
                    };

                    context
                        .user_context
                        .println(&format!("Agent '{agent_id}':"))
                        .await;

                    let agents_with_services = self.list_agents_with_services(context).await?;

                    self.show_agent(agent_id.clone(), context, &agents_with_services)
                        .await?;
                }
                _ => {
                    return Err(format!(
                        "Unknown sub-command: {}. Use 'service' or 'agent'",
                        sub_command
                    ));
                }
            },
            None => {
                context.user_context.println("Homelab informations:").await;

                self.list_services(context).await?;

                self.list_agents(context).await?;

                return Ok(());
            }
        }

        return Ok(());
    }
}
