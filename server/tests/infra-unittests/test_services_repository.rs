use std::sync::Arc;

use application::{
    agent::repositories::agents_repository::AgentsRepository,
    database::repositories::{ip_updates_db::IpUpdatesDb, user_vars_db::UserVarsDb},
    generators::{
        repositories::generator_bases_registry::GeneratorBaseRegistry,
        usecases::generate::GenerateConfig,
    },
    generic::repositories::reloadable::Reloadable,
    services::{
        repositories::services_repository::ServicesRepository,
        usecases::{
            assign_service::AssignService, regenerate::RegenerateService, reload::ReloadService,
            start::StartService, stop::StopService,
        },
    },
    var_provider::usecases::update_dependants::UpdateDependants,
};
use config::config::Config;
use domain::agent::protocol::message::{GeneratorMode, ServerToAgentMsg};
use infrastructure::{
    agent::inmemory::agent_repository::InMemoryAgentsRepository,
    database::turso::{
        agents::TursoAgentsDb, backups::TursoBackupsDb, connection::TursoDbConnection,
        ip_updates::TursoIpUpdatesDb, services::TursoServicesDb, user_vars::TursoUserVarsDb,
    },
    generators::inmemory::{
        generator_base_registry::InMemoryGeneratorRegistry,
        generator_config_registry::InMemoryGeneratorConfigRepository,
    },
    services::inmemory::services_repository::InMemoryServicesRepository,
    var_provider::{
        inmemeory::var_provider_registry::InMemoryVarProviderRegistry,
        types::string::StringVarProvider,
    },
};
use tempdir::TempDir;

use crate::common::{
    generate_context::PanicContext, generate_db::generate_db, load_config::load_config,
    testing_agent_conn::TestingAgentConnection, testing_generator::TestingGenerator,
};

async fn setup() -> (
    Arc<InMemoryServicesRepository>,
    Arc<TursoDbConnection>,
    Arc<TestingAgentConnection>,
    Arc<dyn UserVarsDb>,
    Arc<dyn IpUpdatesDb>,
    AssignService,
    Config,
    TempDir,
) {
    // Config setup
    let config = load_config(include_str!("configs/services_repo_testdatas.yaml"));

    // Db setup
    let (db, tempdir) = generate_db().await;
    let db = Arc::new(db);

    // DBs setups
    let agents_db = Arc::new(TursoAgentsDb::new(db.clone()));
    let backups_db = Arc::new(TursoBackupsDb::new(db.clone()));
    let services_db = Arc::new(TursoServicesDb::new(db.clone(), backups_db));
    let user_vars_db = Arc::new(TursoUserVarsDb::new(db.clone()));

    // "Fake" agent net
    let agent_net = Arc::new(TestingAgentConnection::new());

    // Agent setup
    let agent_repo = Arc::new(InMemoryAgentsRepository::new(
        agents_db,
        config.agents_config.clone(),
    ));

    agent_repo
        .ensure_agents()
        .await
        .expect("Failed to ensure agents");
    agent_repo
        .set_agents_net(String::from("test-agent"), agent_net.clone())
        .await
        .expect("Failed to set agent's net");

    // GeneratorConfig repo setup
    let generator_config_registries = Arc::new(InMemoryGeneratorConfigRepository::new());
    generator_config_registries
        .reload(&config, Arc::new(PanicContext::new()))
        .await
        .expect("Failed to reload");

    // GeneratorBase repo setup
    let generator_bases_registry =
        Arc::new(InMemoryGeneratorRegistry::new(generator_config_registries));

    generator_bases_registry
        .add(Arc::new(TestingGenerator::new(String::from("TestOk"))))
        .await;

    // VarProvider repo setup
    let var_proider_registry = Arc::new(InMemoryVarProviderRegistry::new());

    var_proider_registry
        .add(Arc::new(StringVarProvider::new()))
        .await;

    // IpUpdatesDb setup
    let ip_updates_db = Arc::new(TursoIpUpdatesDb::new(db.clone()));

    // GenerateConfig usecase
    let generate_config =
        GenerateConfig::new(generator_bases_registry, var_proider_registry.clone());

    // Service repository
    let service_repo = Arc::new(InMemoryServicesRepository::new(
        services_db.clone(),
        user_vars_db.clone(),
        ip_updates_db.clone(),
    ));

    let reload = ReloadService::new();

    let generate = RegenerateService::new(
        service_repo.clone(),
        services_db.clone(),
        agent_repo.clone(),
        generate_config,
        reload,
    );

    let stop_service = StopService::new(agent_repo.clone(), service_repo.clone());

    let start_service = StartService::new(service_repo.clone(), agent_repo.clone());

    let assign = AssignService::new(
        service_repo.clone(),
        services_db,
        generate.clone(),
        stop_service,
        start_service,
        UpdateDependants::new(var_proider_registry, generate, service_repo.clone()),
    );

    return (
        service_repo,
        db,
        agent_net,
        user_vars_db,
        ip_updates_db,
        assign,
        config,
        tempdir,
    );
}

#[tokio::test]
async fn test_ensure_services() {
    let (service_repo, db, _test_agent, _, _, _, config, _tempdir) = setup().await;

    service_repo
        .ensure_services(config.services_config)
        .await
        .expect("Failed to call 'Ensure Services': ");

    let mut results = db
        .fetch(
            "SELECT id_str FROM service WHERE id_str = ?",
            ("test_service",),
        )
        .await
        .map_err(|e| e.to_string())
        .expect("Failed to run query");

    let row = results
        .next()
        .await
        .expect("Failed to get first row")
        .expect("Service not added to database");

    let service_id = row
        .get::<String>(0)
        .expect("Failed to convert value to String");

    assert_eq!(service_id, "test_service")
}

// TODO: Test reload() fn

#[tokio::test]
async fn test_assign_to() {
    let (service_repo, _db, test_agent, _, _, assign, config, _tempdir) = setup().await;

    service_repo
        .ensure_services(config.services_config)
        .await
        .expect("Failed to call 'Ensure Services': ");

    assign
        .assign_to(
            String::from("test_service"),
            String::from("test-agent"),
            Arc::new(PanicContext::new()),
            false,
        )
        .await
        .expect("Failed to run assign / reload service");

    let sent_messages = test_agent.get_sent().await;

    // 1 for the generation, 1 for the reload
    assert_eq!(sent_messages.len(), 3);

    match sent_messages[0].clone() {
        ServerToAgentMsg::GenerateConfig {
            commands,
            generator_mode,
            service,
            image,
        } => {
            assert_eq!(commands, vec!["TestOk"]);
            assert_eq!(generator_mode, GeneratorMode::Unsandboxed);
            assert_eq!(service, "test_service");
            assert_eq!(image, None);
        }
        _ => panic!(
            "Invalid message: {:?}. Wanted a GenerateConfig",
            sent_messages
        ),
    }
}

#[tokio::test]
async fn test_reload() {
    let (service_repo, _db, _test_agent, user_vars_db, ip_updates_db, _, config, _tempdir) =
        setup().await;

    service_repo
        .ensure_services(config.services_config)
        .await
        .expect("Failed to call 'Ensure Services': ");

    ip_updates_db
        .save_dependencies(
            String::from("test_service"),
            vec![String::from("test-not-ok")],
        )
        .await
        .expect("Failed to save dependencies");

    user_vars_db
        .save_dependencies(
            String::from("test_user_var"),
            vec![String::from("test-not-ok")],
        )
        .await
        .expect("Failed to save dependencies");

    service_repo
        .reload_vars_deps()
        .await
        .expect("Failed to reload service 'reload_service'");

    let user_vars_deps = user_vars_db
        .get_dependencies(String::from("test_user_var"))
        .await
        .expect("Failed to get user vars dependencies");

    let ip_updates_deps = ip_updates_db
        .get_dependencies(String::from("test_service"))
        .await
        .expect("Failed to get ip updates dependencies");

    assert_eq!(user_vars_deps, vec![String::from("reload_service")]);
    assert_eq!(ip_updates_deps, vec![String::from("reload_service")]);
}
