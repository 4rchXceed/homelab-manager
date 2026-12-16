use std::sync::Arc;

use application::database::repositories::{agents_db::AgentsDb, services_db::ServicesDb};
use config::config::Config;
use infrastructure::database::turso::{
    agents::TursoAgentsDb, backups::TursoBackupsDb, connection::TursoDbConnection,
    services::TursoServicesDb,
};
use tempdir::TempDir;

use crate::common::{generate_db::generate_db, load_config::load_config};

async fn setup() -> (
    Arc<dyn ServicesDb>,
    Arc<TursoDbConnection>,
    Arc<dyn AgentsDb>,
    TempDir,
    Config,
) {
    let config = load_config(include_str!("./configs/services_db_testdatas.yaml"));
    let (db, tempdir) = generate_db().await;
    let db = Arc::new(db);

    let agents_db = Arc::new(TursoAgentsDb::new(db.clone()));

    let backups_db = Arc::new(TursoBackupsDb::new(db.clone()));
    let services_db = Arc::new(TursoServicesDb::new(db.clone(), backups_db));

    return (services_db, db, agents_db, tempdir, config);
}

#[tokio::test]
async fn test_ensure_service() {
    let (services_db, _db, _agents_db, _tempdir, mut config) = setup().await;

    let service_config = config
        .services_config
        .get_mut("test_service")
        .expect("test_service not in services_db testsdatas");

    // Insert
    let service = services_db
        .ensure_service(service_config.clone())
        .await
        .map_err(|e| e.to_string())
        .expect("Failed to insert service");

    assert_eq!(service.agent_host_id, None);
    assert_eq!(service.backups.len(), 1);
    assert_eq!(service.backups[0].id, "backup01");
    assert_eq!(service.config_files.len(), 1);
    assert_eq!(service.datas.len(), 2);
    assert_eq!(service.id, "test_service");
    assert!(service.sync_config.is_none());

    service_config.data_dirs.clear();

    // Update
    let service = services_db
        .ensure_service(service_config.clone())
        .await
        .map_err(|e| e.to_string())
        .expect("Failed to insert service");

    assert_eq!(service.datas.len(), 0);
}

#[tokio::test]
async fn test_update_agent_for_fail() {
    let (services_db, _db, _agents_db, _tempdir, _config) = setup().await;

    let result1_fail = services_db
        .update_agent_for(
            String::from("test_service_doesnt_exist"),
            Some(String::from("test-agent")),
        )
        .await
        .map_err(|e| e.to_string());

    let result2_fail = services_db
        .update_agent_for(
            String::from("test_service"),
            Some(String::from("test-agent-doesnt-exist")),
        )
        .await
        .map_err(|e| e.to_string());

    assert!(result1_fail.is_err());
    assert!(result2_fail.is_err())
}

#[tokio::test]
async fn test_update_agent_for_ok() {
    let (services_db, db, agents_db, _tempdir, mut config) = setup().await;

    let service_config = config
        .services_config
        .get_mut("test_service")
        .expect("test_service not in services_db testsdatas");

    services_db
        .ensure_service(service_config.clone())
        .await
        .map_err(|e| e.to_string())
        .expect("Failed to insert service");

    agents_db
        .ensure_agent(String::from("test-agent"))
        .await
        .map_err(|e| e.to_string())
        .expect("Failed to ensure agent");

    services_db
        .update_agent_for(
            String::from("test_service"),
            Some(String::from("test-agent")),
        )
        .await
        .map_err(|e| e.to_string())
        .expect("Failed to update agent");

    let mut result = db
        .fetch(
            "SELECT agent_id FROM service WHERE id_str = ?",
            ["test_service"],
        )
        .await
        .expect("Failed to run test query");

    let first = result
        .next()
        .await
        .expect("Failed to run query")
        .expect("Service not found in db");

    let agent_id = first.get::<i64>(0).expect("Failed to run test query");

    let mut agent_result = db
        .fetch("SELECT id FROM agent WHERE id_str = ?", ["test-agent"])
        .await
        .map_err(|e| e.to_string())
        .expect("Failed to run test get agent query");

    let first_agent_result = agent_result
        .next()
        .await
        .map_err(|e| e.to_string())
        .expect("Failed to run query")
        .expect("Agent not found in DB");

    let agent_id_real = first_agent_result
        .get::<i64>(0)
        .expect("Failed to run test query");

    assert_eq!(agent_id, agent_id_real);
}
