use std::sync::Arc;

use application::{
    agent::repositories::agents_repository::AgentsRepository,
    generic::repositories::reloadable::Reloadable,
};
use infrastructure::{
    agent::inmemory::agent_repository::InMemoryAgentsRepository,
    database::turso::agents::TursoAgentsDb,
};
use tempdir::TempDir;

use crate::common::{
    generate_context::PanicContext, generate_db::generate_db, load_config::load_config,
    testing_agent_conn::TestingAgentConnection,
};

async fn setup() -> (Arc<InMemoryAgentsRepository>, TempDir) {
    let config = load_config(include_str!("configs/agents_repository_testdatas.yaml"));
    let (db, tempdir) = generate_db().await;
    let db = Arc::new(db);

    let agents_db = Arc::new(TursoAgentsDb::new(db.clone()));
    let agents_repo = Arc::new(InMemoryAgentsRepository::new(
        agents_db,
        config.agents_config,
    ));

    return (agents_repo, tempdir);
}

#[tokio::test]
async fn test_add_get_agent_ok() {
    let (agents_repo, _tempdir) = setup().await;

    agents_repo
        .ensure_agents()
        .await
        .expect("Failed to ensure agents");

    let agent = agents_repo
        .get_agent_from_id(String::from("test-agent"))
        .await
        .expect("Agent test-agent not found");

    assert_eq!(agent.id, "test-agent");
}

#[tokio::test]
async fn test_set_agents_net_ok() {
    let (agents_repo, _tempdir) = setup().await;

    agents_repo
        .ensure_agents()
        .await
        .expect("Failed to ensure agents");

    let net_agent = Arc::new(TestingAgentConnection::new());

    agents_repo
        .set_agents_net(String::from("test-agent"), net_agent)
        .await
        .expect("Failed to set net agent");

    agents_repo
        .get_agent_net(String::from("test-agent"))
        .await
        .expect("Agent net not found for test-agent");
}

#[tokio::test]
async fn test_set_agents_net_fail() {
    let (agents_repo, _tempdir) = setup().await;

    agents_repo
        .ensure_agents()
        .await
        .expect("Failed to ensure agents");

    let net_agent = Arc::new(TestingAgentConnection::new());

    let result = agents_repo
        .set_agents_net(String::from("non-existent-agent"), net_agent)
        .await;

    assert!(result.is_err());
}

#[tokio::test]
async fn test_agent_reload() {
    let (agents_repo, _tempdir) = setup().await;

    agents_repo
        .ensure_agents()
        .await
        .expect("Failed to ensure agents");

    let agent = agents_repo
        .get_agent_from_id(String::from("test-agent"))
        .await
        .expect("Agent test-agent not found");

    assert_eq!(agent.id, "test-agent");

    // Reload the repository with a new configuration that removes the test-agent
    let new_config = load_config(include_str!(
        "configs/agents_repository_testdatas_reload.yaml"
    ));
    agents_repo
        .reload(&new_config, Arc::new(PanicContext::new()))
        .await
        .expect("Failed to reload agents repository");

    let agent_after_reload = agents_repo
        .get_agent_from_id(String::from("test-agent"))
        .await
        .expect("Agent should still exists");

    assert_eq!(agent_after_reload.api_key, "super-secret-api-key2");
    assert_eq!(
        agent_after_reload
            .storages
            .get(0)
            .expect("Storages did not reload")
            .id,
        "test-storage"
    );
    assert_eq!(
        agent_after_reload
            .storages
            .get(0)
            .expect("Storages did not reload")
            .path,
        "./test"
    );
}
