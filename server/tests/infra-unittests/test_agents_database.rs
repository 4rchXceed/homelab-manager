use std::sync::Arc;

use application::database::repositories::agents_db::AgentsDb;
use infrastructure::database::turso::{agents::TursoAgentsDb, connection::TursoDbConnection};
use tempdir::TempDir;

use crate::common::generate_db::generate_db;

async fn setup() -> (Arc<dyn AgentsDb>, Arc<TursoDbConnection>, TempDir) {
    let (db, tempdir) = generate_db().await;
    let db = Arc::new(db);

    let agents_db = Arc::new(TursoAgentsDb::new(db.clone()));

    return (agents_db, db, tempdir);
}

#[tokio::test]
async fn test_ok() {
    let (agents_db, db, _tempdir) = setup().await;

    let reverse_api_key = agents_db
        .ensure_agent(String::from("test-agent"))
        .await
        .expect("Failed to ensure agent");

    let new_agents_db = TursoAgentsDb::new(db.clone());

    let reverse_api_key_2 = new_agents_db
        .get_reverse_api_key_for_agent(String::from("test-agent"))
        .await
        .expect("Failed to get reverse api key")
        .expect("Agent not created");

    assert_eq!(reverse_api_key, reverse_api_key_2);

    let new_agents_db = TursoAgentsDb::new(db.clone());

    let reverse_api_key_3 = new_agents_db
        .ensure_agent(String::from("test-agent"))
        .await
        .expect("Failed to ensure agent");

    assert_eq!(reverse_api_key, reverse_api_key_3);
}

#[tokio::test]
async fn test_notfound() {
    let (agents_db, _db, _tempdir) = setup().await;

    let reverse_api_key_notfound = agents_db
        .get_reverse_api_key_for_agent(String::from("notanagent"))
        .await
        .expect("Failed to get the reverse API key");

    assert_eq!(reverse_api_key_notfound, None);
}
