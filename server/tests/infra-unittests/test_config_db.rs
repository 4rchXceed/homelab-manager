use std::sync::Arc;

use application::database::repositories::config_db::ConfigDb;
use config::config::Config;
use infrastructure::database::turso::config_db::TursoConfigDb;
use tempdir::TempDir;

use crate::common::{
    compare::do_vecs_match, generate_db::generate_db, load_config::load_config_raw,
};

async fn setup() -> (
    Arc<dyn ConfigDb>,
    (Config, String),
    (Config, String),
    TempDir,
) {
    let (db, tempdir) = generate_db().await;
    let db = Arc::new(db);
    let cfg_before = load_config_raw(include_str!("configs/config_db/before.yaml"));
    let cfg_after = load_config_raw(include_str!("configs/config_db/after.yaml"));

    let config_db = Arc::new(TursoConfigDb::new(db));
    return (config_db, cfg_before, cfg_after, tempdir);
}

#[tokio::test]
async fn test_config_db() {
    let (config_db, (old_config, old_config_raw), (new_config, new_config_raw), _tempdir) =
        setup().await;

    let config_from_db = config_db
        .get_last_config()
        .await
        .expect("Failed to get last config");

    assert_eq!(config_from_db, None);

    let compare_result = config_db
        .compare_configs(&old_config)
        .await
        .expect("Failed to compare configs");

    assert_eq!(compare_result.general_config_changed, true);
    assert_eq!(compare_result.dirty_services.len(), 2);

    config_db
        .update_config(&old_config, old_config_raw.clone())
        .await
        .expect("Failed to update the config");

    let config_from_db = config_db
        .get_last_config()
        .await
        .expect("Failed to get last config");

    assert_eq!(config_from_db, Some(old_config_raw));

    let compare_result = config_db
        .compare_configs(&new_config)
        .await
        .expect("Failed to compare configs");

    assert_eq!(compare_result.general_config_changed, false);
    assert_eq!(
        compare_result.dirty_generators,
        vec!["something".to_string()]
    );
    assert!(do_vecs_match(
        &compare_result.dirty_services,
        &vec!["new_service".to_string(), "some_service".to_string()]
    ));
    assert_eq!(compare_result.removed_agents, vec!["main".to_string()]);
    assert_eq!(
        compare_result.removed_services,
        vec!["old_service".to_string()]
    );

    config_db
        .update_config(&new_config, new_config_raw.clone())
        .await
        .expect("Failed to update the config");

    let compare_result = config_db
        .compare_configs(&new_config)
        .await
        .expect("Failed to compare configs");

    assert_eq!(compare_result.general_config_changed, false);
    assert_eq!(compare_result.dirty_generators.len(), 0);
    assert_eq!(compare_result.dirty_services.len(), 0);
    assert_eq!(compare_result.removed_agents.len(), 0);
    assert_eq!(compare_result.removed_services.len(), 0);
}
