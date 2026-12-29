use std::{collections::HashMap, sync::Arc};

use application::{
    agent::{
        repositories::agents_repository::AgentsRepository,
        usecases::sync_services_folder::ServicesFolderSync,
    },
    commands::{
        cmd_context::CmdContext,
        repositories::{command::Command, commands_manager::CommandsManager},
    },
    database::repositories::{services_db::ServicesDb, user_vars_db::UserVarsDb},
    generic::usecases::reloader::ConfigReloader,
    interactions::repositories::user_context::UserContext,
    services::{
        repositories::services_repository::ServicesRepository,
        usecases::{
            assign_service::AssignService, regenerate::RegenerateService,
            runtime_config_manager::RuntimeConfigManager, start::StartService, stop::StopService,
            unassign_service::UnassignService,
        },
    },
};
use async_trait::async_trait;
use tokio::sync::RwLock;

pub struct InMemoryCommandsManager {
    commands_map: Arc<RwLock<HashMap<String, Arc<dyn Command>>>>,
    get_config_path: fn() -> String,
    get_env_path: fn() -> String,
    config_reloader: Arc<ConfigReloader>,
    assign_service: Arc<AssignService>,
    unassign_service: Arc<UnassignService>,
    sync_services_folder: Arc<ServicesFolderSync>,
    regenerate_service: Arc<RegenerateService>,
    start_service: Arc<StartService>,
    stop_service: Arc<StopService>,
    runtime_config_manager: Arc<RuntimeConfigManager>,
    services_repo: Arc<dyn ServicesRepository>,
    agents_repo: Arc<dyn AgentsRepository>,
    user_vars_db: Arc<dyn UserVarsDb>,
    services_db: Arc<dyn ServicesDb>,
}

impl InMemoryCommandsManager {
    pub fn new(
        get_config_path: fn() -> String,
        get_env_path: fn() -> String,
        config_reloader: Arc<ConfigReloader>,
        assign_service: Arc<AssignService>,
        unassign_service: Arc<UnassignService>,
        sync_services_folder: Arc<ServicesFolderSync>,
        user_vars_db: Arc<dyn UserVarsDb>,
        regenerate_service: Arc<RegenerateService>,
        start_service: Arc<StartService>,
        stop_service: Arc<StopService>,
        services_repo: Arc<dyn ServicesRepository>,
        agents_repo: Arc<dyn AgentsRepository>,
        services_db: Arc<dyn ServicesDb>,
        runtime_config_manager: Arc<RuntimeConfigManager>,
    ) -> Self {
        Self {
            commands_map: Arc::new(RwLock::new(HashMap::new())),
            get_config_path,
            get_env_path,
            config_reloader,
            assign_service,
            unassign_service,
            sync_services_folder,
            user_vars_db,
            regenerate_service,
            start_service,
            stop_service,
            services_repo,
            agents_repo,
            services_db,
            runtime_config_manager,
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
                user_context.println("Please use cli:help. Thanks!").await;
            }
            "cli:help" => {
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

                    user_context
                        .println(
                            "Use 'cli:help <command_name>' to get help for a specific command.",
                        )
                        .await;
                }
            }
            _ => {
                let commands_map = self.commands_map.read().await;

                if let Some(command) = commands_map.get(command_name) {
                    let context = CmdContext {
                        user_context: user_context.clone(),
                        get_config_path: self.get_config_path,
                        get_env_path: self.get_env_path,
                        config_reloader: self.config_reloader.clone(),
                        service_assign: self.assign_service.clone(),
                        service_unassign: self.unassign_service.clone(),
                        sync_services_folder: self.sync_services_folder.clone(),
                        user_vars_db: self.user_vars_db.clone(),
                        regenerate_service: self.regenerate_service.clone(),
                        start_service: self.start_service.clone(),
                        stop_service: self.stop_service.clone(),
                        services_repo: self.services_repo.clone(),
                        agents_repo: self.agents_repo.clone(),
                        services_db: self.services_db.clone(),
                        runtime_config_manager: self.runtime_config_manager.clone(),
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
