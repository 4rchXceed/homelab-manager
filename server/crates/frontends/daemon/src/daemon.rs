use std::sync::Arc;

use crate::{
    errors::{DaemonFatalError, DaemonStartupError},
    init::{db_init, pre_init, registries_init, repos_init, server_init, usecases_init},
    utils::run_params::get_config_path,
};
use application::{
    agent::repositories::agents_repository::AgentsRepository,
    commands::repositories::commands_manager::CommandsManager,
    database::repositories::{
        agents_db::AgentsDb, ip_updates_db::IpUpdatesDb, services_db::ServicesDb,
        user_vars_db::UserVarsDb,
    },
    file_server::repositories::file_server::FileServerProvider,
    generators::repositories::{
        generator_bases_registry::GeneratorBaseRegistry,
        generator_config_registry::GeneratorConfigRepository,
    },
    generic::usecases::reloader::ConfigReloader,
    net::repositories::net_manager::NetworkManager,
    services::{
        repositories::services_repository::ServicesRepository,
        usecases::assign_service::AssignService,
    },
    var_provider::repositories::var_provider_registry::VarProviderRegistry,
};
use cli::{errors::CliError, runner::CliRunner};
use config::config::Config;
use infrastructure::{
    commands::{
        commands::{reload::ReloadConfigCommand, test::TestCliCommand},
        inmemory::commands_manager::InMemoryCommandsManager,
    },
    database::turso::connection::TursoDbConnection,
};
use log::{error, info};

pub struct Daemon {
    config: Config,
    db: Arc<TursoDbConnection>,
    agents_db: Arc<dyn AgentsDb>,
    services_db: Arc<dyn ServicesDb>,
    user_vars_db: Arc<dyn UserVarsDb>,
    ip_updates_db: Arc<dyn IpUpdatesDb>,
    agent_repo: Arc<dyn AgentsRepository>,
    services_repo: Arc<dyn ServicesRepository>,
    generator_config_repo: Arc<dyn GeneratorConfigRepository>,
    var_provider_registry: Arc<dyn VarProviderRegistry>,
    generator_bases_registry: Arc<dyn GeneratorBaseRegistry>,
    reloader: Arc<ConfigReloader>,
    assign_usecase: Arc<AssignService>,
    rclone_file_server: Arc<dyn FileServerProvider>,
    network_manager: Arc<dyn NetworkManager>,
    cli_thread: Option<tokio::task::JoinHandle<()>>,
}

impl Daemon {
    pub async fn new() -> Result<Self, DaemonStartupError> {
        let (config, user_context) = pre_init()?;

        let (db, agents_db, services_db, user_vars_db, ip_updates_db) = db_init(&config).await?;

        let (reloadables, agent_repo, services_repo, generator_config_repo) = repos_init(
            &config,
            user_context,
            &agents_db,
            &services_db,
            &user_vars_db,
            &ip_updates_db,
        )
        .await?;

        let (var_provider_registry, generator_bases_registry) = registries_init(
            &user_vars_db,
            &agent_repo,
            &services_repo,
            &generator_config_repo,
        )
        .await;

        let (reloader, assign_usecase) = usecases_init(
            &services_db,
            reloadables,
            &agent_repo,
            &services_repo,
            &var_provider_registry,
            &generator_bases_registry,
        );

        let (rclone_file_server, network_manager) = server_init(&config, &agent_repo).await?;

        let cli_thread = None;

        Ok(Self {
            config,
            db,
            agents_db,
            services_db,
            user_vars_db,
            ip_updates_db,
            agent_repo,
            services_repo,
            generator_config_repo,
            var_provider_registry,
            generator_bases_registry,
            assign_usecase,
            reloader,
            rclone_file_server,
            network_manager,
            cli_thread,
        })
    }

    pub async fn run_cli(
        config: Config,
        config_reloader: Arc<ConfigReloader>,
    ) -> Result<(), CliError> {
        // --- Commands
        let commands_manager = Arc::new(InMemoryCommandsManager::new(
            get_config_path,
            config_reloader,
        ));

        commands_manager
            .register_command(Arc::new(TestCliCommand::new()))
            .await;
        commands_manager
            .register_command(Arc::new(ReloadConfigCommand::new()))
            .await;

        let mut cli_runner = CliRunner::new(config.config_general.clone(), commands_manager)?;

        cli_runner.run().await;

        Ok(())
    }

    pub async fn run(&mut self) -> Result<(), DaemonFatalError> {
        let config_clone = self.config.clone();
        let config_reloader_clone = self.reloader.clone();

        self.cli_thread = Some(tokio::spawn(async move {
            if let Err(e) = Self::run_cli(config_clone, config_reloader_clone).await {
                error!("CLI runner encountered a fatal error: {} !!!", e);
            }
        }));

        info!(
            "Server listening on port {}",
            self.config.config_general.net_config.server_port
        );

        loop {
            let connection = self.network_manager.accept_new_auth_agent().await;

            match connection {
                Ok((connection, agent_id)) => {
                    connection.start_processing().await;

                    info!("Agent: {} connected", agent_id);
                }
                Err(e) => {
                    error!("Error accepting an agent's connection: {}", e);
                }
            }
        }
    }
}
