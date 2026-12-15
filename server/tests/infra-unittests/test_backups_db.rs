use std::sync::Arc;

use application::database::repositories::{backups_db::BackupsDb, services_db::ServicesDb};
use config::{config::Config, service::backup::config::BackupType};
use infrastructure::database::turso::{
    backups::TursoBackupsDb, connection::TursoDbConnection, services::TursoServicesDb,
};
use tempdir::TempDir;

use crate::common::{generate_db::generate_db, load_config::load_config};

async fn setup() -> (Arc<dyn BackupsDb>, Arc<TursoDbConnection>, TempDir, Config) {
    let config = load_config(include_str!("./configs/backups_db_testdatas.yaml"));
    let (db, tempdir) = generate_db().await;
    let db = Arc::new(db);

    let backups_db = Arc::new(TursoBackupsDb::new(db.clone()));
    let services_db = Arc::new(TursoServicesDb::new(db.clone(), backups_db.clone()));

    for (_, service_config) in config.services_config.iter() {
        services_db
            .ensure_service(service_config.clone())
            .await
            .expect("Failed to ensure service");
    }

    return (backups_db, db, tempdir, config);
}

#[tokio::test]
async fn test_ok() {
    let (backups_db, db, _tempdir, config) = setup().await;

    let first_service = config
        .services_config
        .get("test_service")
        .expect("Service 'test_service' not found");

    let backups = backups_db
        .ensure_backups_for_service(
            String::from("test_service"),
            first_service.backup_configs.clone(),
        )
        .await
        .expect("Failed to ensure backups");

    let first_backup = backups.first().expect("First backup not found");

    match first_backup.backup_type {
        BackupType::Full => {}
        _ => panic!("Invalid Backup Type"),
    }

    assert_eq!(first_backup.id, "backup01");
    assert_eq!(first_backup.max_size, 2147483648); // 2GB
    assert_eq!(first_backup.max_age, 31536000); // 1Y
    assert_eq!(first_backup.schedule_every, 3600 * 12); // 12H
    assert_eq!(first_backup.no_backup_on_creation, false);
    assert_eq!(first_backup.last_backup_time, None);

    db.execute(
        "UPDATE backup_config SET last = ? WHERE id_str = ?",
        (Some(39), String::from("backup01")),
    )
    .await
    .map_err(|e| e.to_string())
    .expect("Failed to run query");

    let backups_after_update = backups_db
        .ensure_backups_for_service(
            String::from("test_service"),
            first_service.backup_configs.clone(),
        )
        .await
        .expect("Failed to ensure backups");

    let backup_after_update = backups_after_update.first().expect("No first backup");

    assert_eq!(backup_after_update.last_backup_time, Some(39));
}
