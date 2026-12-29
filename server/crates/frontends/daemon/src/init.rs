use std::{sync::Arc, time::Duration};

use application::{
    agent::{
        repositories::agents_repository::AgentsRepository,
        usecases::sync_services_folder::ServicesFolderSync,
    },
    commands::repositories::commands_manager::CommandsManager,
    database::repositories::{
        agents_db::AgentsDb, config_db::ConfigDb, ip_updates_db::IpUpdatesDb,
        services_db::ServicesDb, user_vars_db::UserVarsDb,
    },
    file_server::{
        repositories::file_server::FileServerProvider, usecases::starter::FileServerStarter,
    },
    generators::{
        repositories::{
            generator_bases_registry::GeneratorBaseRegistry,
            generator_config_registry::GeneratorConfigRepository,
        },
        usecases::generate::GenerateConfig,
    },
    generic::{repositories::reloadable::Reloadable, usecases::reloader::ConfigReloader},
    net::repositories::net_manager::NetworkManager,
    services::{
        repositories::services_repository::ServicesRepository,
        usecases::{
            assign_service::AssignService, regenerate::RegenerateService, reload::ReloadService,
            runtime_config_manager::RuntimeConfigManager, start::StartService, stop::StopService,
            unassign_service::UnassignService,
        },
    },
    var_provider::{
        repositories::var_provider_registry::VarProviderRegistry,
        usecases::update_dependants::UpdateDependants,
    },
};
use clap::Parser;
use config::{config::Config, general::config::LogLevel, loader::ConfigLoader};
use infrastructure::{
    agent::inmemory::agent_repository::InMemoryAgentsRepository,
    commands::{
        commands::{
            cli_test::CliTestCommand, config_reload::ConfigReloadCommand,
            config_runtime::ConfigRuntimeCommand, daemon_stop::DaemonStopCommand,
            homelab_info::HomelabInfoCommand, service_assign::ServiceAssignCommand,
            service_regenerate::ServiceRegenerateCommand, service_run::ServiceRunCommand,
            service_unassign::ServiceUnassignCommand,
            services_folder_sync::ServicesFolderSyncCommand, var_get::VarGetCommand,
            var_list::VarListCommand, var_set::VarSetCommand,
        },
        inmemory::commands_manager::InMemoryCommandsManager,
    },
    database::turso::{
        agents::TursoAgentsDb, backups::TursoBackupsDb, config_db::TursoConfigDb,
        connection::TursoDbConnection, ip_updates::TursoIpUpdatesDb, services::TursoServicesDb,
        user_vars::TursoUserVarsDb,
    },
    file_server::rclone::file_server::RCloneFileServer,
    generators::{
        bases::{
            bash::BashGeneratorBase, bash_unsandboxed::BashUnsandboxedGeneratorBase,
            replace::ReplaceFileGeneratorBase,
        },
        inmemory::{
            generator_base_registry::InMemoryGeneratorRegistry,
            generator_config_registry::InMemoryGeneratorConfigRepository,
        },
    },
    init_app,
    logger::simple_logger::init::init_logger,
    net::rustls::network_manager::RustlsNetworkManager,
    services::inmemory::services_repository::InMemoryServicesRepository,
    var_provider::{
        inmemeory::var_provider_registry::InMemoryVarProviderRegistry,
        types::{ip::IpVarProvider, string::StringVarProvider, user_var::UserVarProvider},
    },
};
use log::warn;

use crate::{
    cli_args::DaemonCliArgs,
    contexts::startup_user_context::StartupUserContext,
    errors::DaemonStartupError,
    utils::run_params::{get_config_path, get_env_path, is_reloading_mode, set_params},
};

pub fn pre_init() -> Result<((Config, String), Arc<StartupUserContext>), DaemonStartupError> {
    let args = DaemonCliArgs::parse();

    set_params(&args);

    let config_path = get_config_path();

    let env_path = get_env_path();

    init_app().map_err(|e| DaemonStartupError::FailedToInitializeDependencies(e.to_string()))?;

    let (config, config_raw) = ConfigLoader::with_path(config_path, env_path)
        .load()
        .map_err(|e| DaemonStartupError::FailedToLoadConfig(e))?;

    init_logger(match config.config_general.log_level {
        LogLevel::Debug => log::Level::Debug,
        LogLevel::Info => log::Level::Info,
        LogLevel::Warn => log::Level::Warn,
        LogLevel::Error => log::Level::Error,
        LogLevel::Trace => log::Level::Trace,
    })
    .map_err(|e| DaemonStartupError::FailedToInitLogger(e.to_string()))?;

    let user_context = Arc::new(StartupUserContext::new());

    Ok(((config, config_raw), user_context))
}

pub async fn db_init(
    config: &Config,
) -> Result<
    (
        Arc<TursoDbConnection>,
        Arc<dyn AgentsDb>,
        Arc<dyn ServicesDb>,
        Arc<dyn UserVarsDb>,
        Arc<dyn IpUpdatesDb>,
        Arc<dyn ConfigDb>,
    ),
    DaemonStartupError,
> {
    let db = Arc::new(
        TursoDbConnection::new(config.config_general.database_file.clone())
            .await
            .map_err(|e| DaemonStartupError::FailedToInitDatabaseConnection(e.to_string()))?,
    );

    let agents_db = Arc::new(TursoAgentsDb::new(db.clone()));
    let backups_db = Arc::new(TursoBackupsDb::new(db.clone()));
    let services_db = Arc::new(TursoServicesDb::new(db.clone(), backups_db));
    let user_vars_db = Arc::new(TursoUserVarsDb::new(db.clone()));
    let ip_updates_db = Arc::new(TursoIpUpdatesDb::new(db.clone()));
    let config_db = Arc::new(TursoConfigDb::new(db.clone()));

    Ok((
        db,
        agents_db,
        services_db,
        user_vars_db,
        ip_updates_db,
        config_db,
    ))
}

pub async fn repos_init(
    config: &Config,
    user_context: Arc<StartupUserContext>,
    agents_db: &Arc<dyn AgentsDb>,
    services_db: &Arc<dyn ServicesDb>,
    user_vars_db: &Arc<dyn UserVarsDb>,
    ip_updates_db: &Arc<dyn IpUpdatesDb>,
) -> Result<
    (
        Vec<Arc<dyn Reloadable + 'static>>,
        Arc<dyn AgentsRepository>,
        Arc<dyn ServicesRepository>,
        Arc<dyn GeneratorConfigRepository>,
    ),
    DaemonStartupError,
> {
    let mut reloadables: Vec<Arc<dyn Reloadable>> = Vec::new();

    let generator_config_repo = Arc::new(InMemoryGeneratorConfigRepository::new());
    reloadables.push(generator_config_repo.clone());

    let agent_repo = Arc::new(InMemoryAgentsRepository::new(
        agents_db.clone(),
        config.agents_config.clone(),
    ));
    reloadables.push(agent_repo.clone());

    agent_repo
        .ensure_agents()
        .await
        .map_err(|e| DaemonStartupError::FailedToEnsureAgents(e.to_string()))?;

    let services_repo = Arc::new(InMemoryServicesRepository::new(
        services_db.clone(),
        user_vars_db.clone(),
        ip_updates_db.clone(),
    ));
    reloadables.push(services_repo.clone());

    services_repo
        .ensure_services(config.services_config.clone())
        .await
        .map_err(|e| DaemonStartupError::FailedToEnsureServices(e.to_string()))?;

    if !is_reloading_mode().await {
        generator_config_repo
            .reload(config, user_context.clone())
            .await
            .map_err(|e| DaemonStartupError::FailedToReloadGeneratorConfigRepo(e.to_string()))?;
    } else {
        warn!("Reload config skipped because in reloading mode...");
    }

    Ok((
        reloadables,
        agent_repo,
        services_repo,
        generator_config_repo,
    ))
}

pub async fn registries_init(
    user_vars_db: &Arc<dyn UserVarsDb>,
    agent_repo: &Arc<dyn AgentsRepository>,
    services_repo: &Arc<dyn ServicesRepository>,
    generator_config_repo: &Arc<dyn GeneratorConfigRepository>,
    ip_updates_db: &Arc<dyn IpUpdatesDb>,
) -> (Arc<dyn VarProviderRegistry>, Arc<dyn GeneratorBaseRegistry>) {
    // Registries
    // --- Var provider registry
    let var_provider_registry = Arc::new(InMemoryVarProviderRegistry::new());

    let string_var_provider = Arc::new(StringVarProvider::new());
    var_provider_registry.add(string_var_provider).await;

    let user_var_provider = Arc::new(UserVarProvider::new(user_vars_db.clone()));
    var_provider_registry.add(user_var_provider).await;

    let ip_var_provider = Arc::new(IpVarProvider::new(
        services_repo.clone(),
        agent_repo.clone(),
        ip_updates_db.clone(),
    ));
    var_provider_registry.add(ip_var_provider).await;

    // --- Generator bases registry
    let generator_bases_registry = Arc::new(InMemoryGeneratorRegistry::new(
        generator_config_repo.clone(),
    ));

    generator_bases_registry
        .add(Arc::new(BashGeneratorBase::new()))
        .await;

    generator_bases_registry
        .add(Arc::new(BashUnsandboxedGeneratorBase::new()))
        .await;

    generator_bases_registry
        .add(Arc::new(ReplaceFileGeneratorBase::new()))
        .await;

    (var_provider_registry, generator_bases_registry)
}

pub fn usecases_init(
    services_db: &Arc<dyn ServicesDb>,
    reloadables: Vec<Arc<dyn Reloadable>>,
    agents_repo: &Arc<dyn AgentsRepository>,
    services_repo: &Arc<dyn ServicesRepository>,
    var_provider_registry: &Arc<dyn VarProviderRegistry>,
    generator_bases_registry: &Arc<dyn GeneratorBaseRegistry>,
    config_db: &Arc<dyn ConfigDb>,
) -> (
    Arc<ConfigReloader>,
    Arc<AssignService>,
    Arc<UnassignService>,
    Arc<ServicesFolderSync>,
    Arc<RegenerateService>,
    Arc<StartService>,
    Arc<StopService>,
    Arc<RuntimeConfigManager>,
) {
    // Usecases

    let reload = ReloadService::new();

    let generate_usecase = GenerateConfig::new(
        generator_bases_registry.clone(),
        var_provider_registry.clone(),
    );

    let regenerate_service_usecase = RegenerateService::new(
        services_repo.clone(),
        services_db.clone(),
        agents_repo.clone(),
        generate_usecase,
        reload,
    );

    let stop_service_usecase = StopService::new(agents_repo.clone(), services_repo.clone());

    let update_dependants_usecase = UpdateDependants::new(
        var_provider_registry.clone(),
        regenerate_service_usecase.clone(),
        services_repo.clone(),
    );

    let start_service = StartService::new(services_repo.clone(), agents_repo.clone());

    let assign_usecase = Arc::new(AssignService::new(
        services_repo.clone(),
        services_db.clone(),
        regenerate_service_usecase.clone(),
        stop_service_usecase.clone(),
        start_service.clone(),
        update_dependants_usecase.clone(),
    ));

    let unassign_usecase = UnassignService::new(
        services_repo.clone(),
        services_db.clone(),
        stop_service_usecase.clone(),
        update_dependants_usecase.clone(),
    );

    let reloader = Arc::new(ConfigReloader::new(
        reloadables,
        config_db.clone(),
        regenerate_service_usecase.clone(),
        agents_repo.clone(),
        services_repo.clone(),
        update_dependants_usecase.clone(),
        unassign_usecase.clone(),
    ));

    let stop_service_usecase = Arc::new(stop_service_usecase);
    let unassign_usecase = Arc::new(unassign_usecase);

    let runtime_config_manager = Arc::new(RuntimeConfigManager::new(
        services_repo.clone(),
        assign_usecase.clone(),
        unassign_usecase.clone(),
    ));

    let sync_services_folder = Arc::new(ServicesFolderSync::new(agents_repo.clone()));

    (
        reloader,
        assign_usecase,
        unassign_usecase,
        sync_services_folder,
        Arc::new(regenerate_service_usecase),
        Arc::new(start_service),
        stop_service_usecase,
        runtime_config_manager,
    )
}

pub async fn server_init(
    config: &Config,
    agent_repo: &Arc<dyn AgentsRepository>,
) -> Result<(Arc<dyn FileServerProvider>, Arc<dyn NetworkManager>), DaemonStartupError> {
    let file_server = Arc::new(
        RCloneFileServer::new(&config.config_general)
            .map_err(|e| DaemonStartupError::FailedToStartFileServer(e.to_string()))?,
    );

    let starter = FileServerStarter::new(file_server.clone());

    starter
        .start_and_wait(Duration::from_secs(
            config.config_general.file_server_start_timeout as u64,
        ))
        .await
        .map_err(|e| DaemonStartupError::FailedToWaitForFileServerStartup(e.to_string()))?;

    let network_manager = Arc::new(
        RustlsNetworkManager::listen(
            config.config_general.net_config.server_port,
            config.config_general.clone(),
            agent_repo.clone(),
        )
        .await
        .map_err(|e| DaemonStartupError::FailedToStartServer(e.to_string()))?,
    );

    Ok((file_server, network_manager))
}

pub async fn commands_init(
    reloader: &Arc<ConfigReloader>,
    assign_usecase: &Arc<AssignService>,
    unassign_usecase: &Arc<UnassignService>,
    sync_services_folder: &Arc<ServicesFolderSync>,
    regenerate_service: &Arc<RegenerateService>,
    start_service: &Arc<StartService>,
    stop_service: &Arc<StopService>,
    runtime_config_manager: &Arc<RuntimeConfigManager>,
    user_vars_db: &Arc<dyn UserVarsDb>,
    services_repo: &Arc<dyn ServicesRepository>,
    agents_repo: &Arc<dyn AgentsRepository>,
    services_db: &Arc<dyn ServicesDb>,
) -> Arc<InMemoryCommandsManager> {
    let commands_manager = Arc::new(InMemoryCommandsManager::new(
        get_config_path,
        get_env_path,
        reloader.clone(),
        assign_usecase.clone(),
        unassign_usecase.clone(),
        sync_services_folder.clone(),
        user_vars_db.clone(),
        regenerate_service.clone(),
        start_service.clone(),
        stop_service.clone(),
        services_repo.clone(),
        agents_repo.clone(),
        services_db.clone(),
        runtime_config_manager.clone(),
    ));

    commands_manager
        .register_command(Arc::new(CliTestCommand::new()))
        .await;
    commands_manager
        .register_command(Arc::new(ConfigReloadCommand::new()))
        .await;
    commands_manager
        .register_command(Arc::new(ServiceAssignCommand::new()))
        .await;
    commands_manager
        .register_command(Arc::new(ServiceUnassignCommand::new()))
        .await;
    commands_manager
        .register_command(Arc::new(ServicesFolderSyncCommand::new()))
        .await;
    commands_manager
        .register_command(Arc::new(VarGetCommand::new()))
        .await;
    commands_manager
        .register_command(Arc::new(VarListCommand::new()))
        .await;
    commands_manager
        .register_command(Arc::new(VarSetCommand::new()))
        .await;
    commands_manager
        .register_command(Arc::new(ServiceRegenerateCommand::new()))
        .await;
    commands_manager
        .register_command(Arc::new(ServiceRunCommand::new()))
        .await;
    commands_manager
        .register_command(Arc::new(HomelabInfoCommand::new()))
        .await;
    commands_manager
        .register_command(Arc::new(DaemonStopCommand::new()))
        .await;
    commands_manager
        .register_command(Arc::new(ConfigRuntimeCommand::new()))
        .await;

    commands_manager
}
