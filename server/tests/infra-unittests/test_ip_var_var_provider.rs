use std::sync::Arc;

use application::{
    agent::repositories::agents_repository::AgentsRepository,
    database::repositories::agents_db::AgentsDb,
    generators::usecases::generate::GenerateConfig,
    generic::repositories::reloadable::Reloadable,
    services::{
        repositories::services_repository::ServicesRepository,
        usecases::{
            assign_service::AssignService, regenerate::RegenerateService, reload::ReloadService,
            start::StartService, stop::StopService,
        },
    },
    var_provider::{
        context::VarProviderContext, repositories::var_provider::VarProvider,
        usecases::update_dependants::UpdateDependants,
    },
};
use domain::user_vars::dependency_types::DependencyType;
use infrastructure::{
    agent::inmemory::agent_repository::InMemoryAgentsRepository,
    database::turso::{
        agents::TursoAgentsDb, backups::TursoBackupsDb, ip_updates::TursoIpUpdatesDb,
        services::TursoServicesDb, user_vars::TursoUserVarsDb,
    },
    generators::inmemory::{
        generator_base_registry::InMemoryGeneratorRegistry,
        generator_config_registry::InMemoryGeneratorConfigRepository,
    },
    services::inmemory::services_repository::InMemoryServicesRepository,
    var_provider::{
        inmemeory::var_provider_registry::InMemoryVarProviderRegistry, types::ip::IpVarProvider,
    },
};
use tempdir::TempDir;

use crate::common::{
    generate_context::PanicContext,
    generate_db::{generate_db, load_yaml},
    load_config::load_config,
    testing_agent_conn::TestingAgentConnection,
};

const YAML_OK: &str = "
get: test_service
";

const YAML_OK_DEFAULT: &str = "
get: test_service
required: false
default_ip: 192.168.1.111
";

const YAML_NOK_MISSING_GET: &str = "
required: false
default_ip: 192.168.1.111
";

const YAML_NOK_MISSING_DEFAULT: &str = "
get: test_service
required: false
";

async fn setup() -> (TempDir, Arc<dyn VarProvider>, AssignService) {
    let (db, tempdir) = generate_db().await;

    let config = load_config(include_str!("./configs/ip_var_testdatas.yaml"));

    let conn = Arc::new(db);

    let agents_db = Arc::new(TursoAgentsDb::new(conn.clone()));

    agents_db
        .ensure_agent(String::from("test-agent"))
        .await
        .expect("Failed to ensure agent");

    let agent_repository = Arc::new(InMemoryAgentsRepository::new(
        agents_db,
        config.agents_config.clone(),
    ));

    agent_repository
        .ensure_agents()
        .await
        .expect("Failed to ensure agent");

    agent_repository
        .set_agents_net(
            String::from("test-agent"),
            Arc::new(TestingAgentConnection::new()),
        )
        .await
        .expect("Failed to set agent's net");

    let services_db = Arc::new(TursoServicesDb::new(
        conn.clone(),
        Arc::new(TursoBackupsDb::new(conn.clone())),
    ));

    let user_vars_db = Arc::new(TursoUserVarsDb::new(conn.clone()));
    let ip_updates_db = Arc::new(TursoIpUpdatesDb::new(conn.clone()));

    let services_repository = Arc::new(InMemoryServicesRepository::new(
        services_db.clone(),
        user_vars_db,
        ip_updates_db.clone(),
    ));

    services_repository
        .ensure_services(config.services_config.clone())
        .await
        .expect("Failed to ensure services");

    services_repository
        .reload(&config, Arc::new(PanicContext::new()))
        .await
        .expect("Failed to reload services");

    let reload = ReloadService::new();

    let generator_config_reg = Arc::new(InMemoryGeneratorConfigRepository::new());

    let generator_registry = Arc::new(InMemoryGeneratorRegistry::new(generator_config_reg));

    let var_provider_registry = Arc::new(InMemoryVarProviderRegistry::new());

    let generate = GenerateConfig::new(generator_registry, var_provider_registry.clone());

    let regenerate = RegenerateService::new(
        services_repository.clone(),
        services_db.clone(),
        agent_repository.clone(),
        generate,
        reload,
    );

    let stop_service = StopService::new(agent_repository.clone(), services_repository.clone());
    let start_service = StartService::new(services_repository.clone(), agent_repository.clone());

    let assign = AssignService::new(
        services_repository.clone(),
        services_db,
        regenerate.clone(),
        stop_service,
        start_service,
        UpdateDependants::new(
            var_provider_registry,
            regenerate,
            services_repository.clone(),
        ),
    );

    let ip_var_provider = Arc::new(IpVarProvider::new(
        services_repository,
        agent_repository,
        ip_updates_db,
    ));

    return (tempdir, ip_var_provider, assign);
}

#[tokio::test]
async fn test_success() {
    let (_tempdir, ip_var_provider, assign) = setup().await;

    // Make sure "test_service" is assigned to "test-agent"
    assign
        .assign_to(
            String::from("test_service"),
            String::from("test-agent"),
            Arc::new(PanicContext::new()),
            false,
        )
        .await
        .expect("Failed to assign service");

    let args = load_yaml(YAML_OK);

    let ip = ip_var_provider
        .process(
            args,
            String::from("test_service"),
            VarProviderContext {
                user_context: Arc::new(PanicContext::new()),
            },
        )
        .await
        .expect("Failed to process OK ip var");

    assert_eq!(ip, "192.168.1.250");
}

#[tokio::test]
async fn test_success_default() {
    let (_tempdir, ip_var_provider, _assign) = setup().await;

    let args = load_yaml(YAML_OK_DEFAULT);

    let ip = ip_var_provider
        .process(
            args,
            String::from("test_service"),
            VarProviderContext {
                user_context: Arc::new(PanicContext::new()),
            },
        )
        .await
        .expect("Failed to process OK ip var");

    assert_eq!(ip, "192.168.1.111");
}

#[tokio::test]
async fn test_get_dependant_services_ok() {
    let (_tempdir, ip_var_provider, _assign) = setup().await;

    let dependants = ip_var_provider
        .get_dependant_services(String::from("test_service"))
        .await
        .expect("Failed to get dependant services");

    assert_eq!(dependants.len(), 1);
    assert_eq!(
        dependants.get(&DependencyType::AgentChange),
        Some(&String::from("test_service2"))
    );
}

#[tokio::test]
async fn test_fail_missing_get() {
    let (_tempdir, ip_var_provider, _assign) = setup().await;

    let args = load_yaml(YAML_NOK_MISSING_GET);

    let res = ip_var_provider
        .process(
            args,
            String::from("test_service"),
            VarProviderContext {
                user_context: Arc::new(PanicContext::new()),
            },
        )
        .await;

    assert!(res.is_err());
}

#[tokio::test]
async fn test_fail_missing_default() {
    let (_tempdir, ip_var_provider, _assign) = setup().await;

    let args = load_yaml(YAML_NOK_MISSING_DEFAULT);

    let res = ip_var_provider
        .process(
            args,
            String::from("test_service"),
            VarProviderContext {
                user_context: Arc::new(PanicContext::new()),
            },
        )
        .await;

    assert!(res.is_err());
}

#[tokio::test]
async fn test_fail_no_agent_found() {
    let (_tempdir, ip_var_provider, _assign) = setup().await;

    let args = load_yaml(YAML_OK);

    let res = ip_var_provider
        .process(
            args,
            String::from("test_service"),
            VarProviderContext {
                user_context: Arc::new(PanicContext::new()),
            },
        )
        .await;

    assert!(res.is_err());
}
