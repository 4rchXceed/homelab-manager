use std::sync::Arc;

use application::database::repositories::{ip_updates_db::IpUpdatesDb, services_db::ServicesDb};
use config::config::Config;
use infrastructure::database::turso::{
    backups::TursoBackupsDb, connection::TursoDbConnection, ip_updates::TursoIpUpdatesDb,
    services::TursoServicesDb,
};
use tempdir::TempDir;

use crate::common::{generate_db::generate_db, load_config::load_config};

async fn setup() -> (
    Arc<dyn IpUpdatesDb>,
    Arc<dyn ServicesDb>,
    Arc<TursoDbConnection>,
    TempDir,
    Config,
) {
    let config = load_config(include_str!("./configs/vars_db_testdatas.yaml"));
    let (db, tempdir) = generate_db().await;
    let db = Arc::new(db);

    let ip_updates_db = Arc::new(TursoIpUpdatesDb::new(db.clone()));
    let backups_db = Arc::new(TursoBackupsDb::new(db.clone()));
    let services_db = Arc::new(TursoServicesDb::new(db.clone(), backups_db));

    return (ip_updates_db, services_db, db, tempdir, config);
}

#[tokio::test]
async fn test_ip_updates_db_doesnt_exist() {
    let (ip_updates_db, _services_db, _db, _tempdir, _config) = setup().await;

    let deps_fail = ip_updates_db
        .get_dependencies(String::from("nonexistant-service"))
        .await;

    assert!(deps_fail.is_err());

    let savedeps_fail = ip_updates_db
        .save_dependencies(String::from("nonexistant-service"), Vec::new())
        .await;

    assert!(savedeps_fail.is_err());
}

#[tokio::test]
async fn test_ip_updates_db_dependencies_ok() {
    let (ip_updates_db, services_db, _db, _tempdir, config) = setup().await;

    let service_01 = config
        .services_config
        .get("service-01")
        .expect("Service not found");
    let service_02 = config
        .services_config
        .get("service-02")
        .expect("Service not found");
    let service_03 = config
        .services_config
        .get("service-03")
        .expect("Service not found");
    let service_04 = config
        .services_config
        .get("service-04")
        .expect("Service not found");

    services_db
        .ensure_service(service_01.clone())
        .await
        .expect("Failed to insert service into db");
    services_db
        .ensure_service(service_02.clone())
        .await
        .expect("Failed to insert service into db");
    services_db
        .ensure_service(service_03.clone())
        .await
        .expect("Failed to insert service into db");
    services_db
        .ensure_service(service_04.clone())
        .await
        .expect("Failed to insert service into db");

    let test_service = String::from("service-01");

    let deps = ip_updates_db
        .get_dependencies(test_service.clone())
        .await
        .expect("Failed to get dependencies");

    assert_eq!(deps.len(), 0);

    let base_deps = vec![String::from("service-01"), String::from("service-02")];

    ip_updates_db
        .save_dependencies(test_service.clone(), base_deps.clone())
        .await
        .expect("Failed to save dependencies");

    let deps = ip_updates_db
        .get_dependencies(test_service.clone())
        .await
        .expect("Failed to get dependencies");

    assert_eq!(deps, base_deps);

    let new_deps = vec![String::from("service-03"), String::from("service-04")];

    ip_updates_db
        .save_dependencies(test_service.clone(), new_deps.clone())
        .await
        .expect("Failed to save dependencies");

    let deps = ip_updates_db
        .get_dependencies(test_service)
        .await
        .expect("Failed to get dependencies");

    assert_eq!(deps, new_deps);
}
