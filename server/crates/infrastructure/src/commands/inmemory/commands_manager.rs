use std::{collections::HashMap, sync::Arc};

use application::{
    commands::{
        cmd_context::CmdContext,
        repositories::{command::Command, commands_manager::CommandsManager},
    },
    interactions::repositories::user_context::UserContext,
};
use async_trait::async_trait;
use tokio::sync::RwLock;

pub struct InMemoryCommandsManager {
    commands_map: Arc<RwLock<HashMap<String, Arc<dyn Command>>>>,
}

impl InMemoryCommandsManager {
    pub fn new() -> Self {
        Self {
            commands_map: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

#[async_trait]
impl CommandsManager for InMemoryCommandsManager {
    async fn register_command(&self, command: Arc<dyn Command>) {
        let command_name = command.get_name().to_string();

        let mut commands_map = self.commands_map.write().await;

        commands_map.insert(command_name, command);
    }

    async fn execute_command(
        &self,
        command_name: &str,
        args: &[String],
        user_context: Arc<dyn UserContext>,
    ) {
        match command_name {
            "help" => {
                if let Some(command_name) = args.get(0) {
                    let commands_map = self.commands_map.read().await;

                    let command = commands_map.get(command_name);

                    if let Some(command) = command {
                        user_context
                            .println(&format!("Help for command: {}", command_name))
                            .await;

                        let help_text = command.get_help();

                        user_context.println(&help_text).await;
                    } else {
                        user_context
                            .error_print(&format!("cli: command not found: {}", command_name))
                            .await;
                    }

                    return;
                } else if args.len() == 0 {
                    let commands_map = self.commands_map.read().await;

                    user_context.println("Available commands:").await;

                    for command_name in commands_map.keys() {
                        user_context.println(&format!("- {}", command_name)).await;
                    }
                }
            }
            _ => {
                let commands_map = self.commands_map.read().await;

                if let Some(command) = commands_map.get(command_name) {
                    let context = CmdContext {
                        user_context: user_context.clone(),
                    };

                    let result = command.execute(&context, args.to_vec()).await;

                    match result {
                        Ok(_) => {
                            user_context.println("Result: [OK]").await;
                        }
                        Err(e) => {
                            user_context
                                .error_print(&format!("cli: command execution failed: {}", e))
                                .await;

                            user_context.println("Result: [ERROR]").await;
                        }
                    }
                } else {
                    user_context
                        .error_print(&format!("cli: command not found: {}", command_name))
                        .await;
                }
            }
        }
    }
}
