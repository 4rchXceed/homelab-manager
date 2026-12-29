use std::sync::Arc;

use crate::{
    errors::{DaemonFatalError, DaemonStartupError},
    init::{
        commands_init, db_init, pre_init, registries_init, repos_init, server_init, usecases_init,
    },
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
use config::{config::Config, loader::ConfigLoader};
use consts::DAEMON_OLD_CONFIG_ERROR_MESSAGE;
use infrastructure::database::turso::connection::TursoDbConnection;
use log::{error, info, warn};
use uuid::Uuid;

#[allow(dead_code)]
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
    commands_manager: Arc<dyn CommandsManager>,
}

impl Daemon {
    pub async fn new() -> Result<Self, DaemonStartupError> {
        let ((config, _), user_context) = pre_init()?;

        let (db, agents_db, services_db, user_vars_db, ip_updates_db, config_db) =
            db_init(&config).await?;

        let old_config_raw_op = config_db
            .get_last_config()
            .await
            .map_err(|e| DaemonStartupError::FailedToLoadLastConfigFromDb(e))?;

        let old_config_raw = if let Some(old_config_raw) = &old_config_raw_op {
            old_config_raw.clone()
        } else {
            include_str!("base_cfg.yaml").to_string()
        };

        let mut old_config = match ConfigLoader::new_from_env().load_from_string(old_config_raw) {
            Ok(cfg) => cfg.0,
            Err(e) => {
                error!(
                    "Error while loading old config: {}.\n{}",
                    e.to_string(),
                    DAEMON_OLD_CONFIG_ERROR_MESSAGE
                );
                config.clone()
            }
        };

        if old_config_raw_op.is_none() {
            let password = Uuid::new_v4().to_string();

            old_config.config_general.file_server_auth.password = password.clone();

            info!("Generated file server password: {password}");
            warn!(
                "Please try to avoid using this password, as it will be reset during the next restart. Instead, set one in the config.yaml and then run config:reload"
            );
        }

        old_config.config_general.cli_socket_path = config.config_general.cli_socket_path.clone(); // Because the socket path is required for the user to load the new config, we want to let the user choose it at anytime, so if it's in a constrained env the user can still load its config...

        info!(
            "You can now connect to the daemon from a cli client using the socket path: {}",
            old_config.config_general.cli_socket_path
        );
        info!(
            "(Minimal example with nc, only on unix): nc -U '{}'",
            old_config.config_general.cli_socket_path
        );

        let config = old_config;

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
            &ip_updates_db,
        )
        .await;

        let (
            reloader,
            assign_usecase,
            unassign_usecase,
            sync_services_folder,
            regenerate_service_usecase,
            start_service,
            stop_service,
            runtime_config_manager,
        ) = usecases_init(
            &services_db,
            reloadables,
            &agent_repo,
            &services_repo,
            &var_provider_registry,
            &generator_bases_registry,
            &config_db,
        );

        let (rclone_file_server, network_manager) = server_init(&config, &agent_repo).await?;

        let cli_thread = None;

        let commands_manager = commands_init(
            &reloader,
            &assign_usecase,
            &unassign_usecase,
            &sync_services_folder,
            &regenerate_service_usecase,
            &start_service,
            &stop_service,
            &runtime_config_manager,
            &user_vars_db,
            &services_repo,
            &agent_repo,
            &services_db,
        )
        .await;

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
            commands_manager,
        })
    }

    pub async fn run_cli(
        config: Config,
        commands_manager: Arc<dyn CommandsManager>,
    ) -> Result<(), CliError> {
        let mut cli_runner = CliRunner::new(config.config_general.clone(), commands_manager)?;

        cli_runner.run().await;

        Ok(())
    }

    pub async fn run(&mut self) -> Result<(), DaemonFatalError> {
        let config_clone = self.config.clone();
        let commands_manager_clone = self.commands_manager.clone();

        self.cli_thread = Some(tokio::spawn(async move {
            if let Err(e) = Self::run_cli(config_clone, commands_manager_clone).await {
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
