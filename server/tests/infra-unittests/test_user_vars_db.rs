use std::sync::Arc;

use application::database::repositories::{services_db::ServicesDb, user_vars_db::UserVarsDb};
use config::config::Config;
use infrastructure::database::turso::{
    backups::TursoBackupsDb, connection::TursoDbConnection, services::TursoServicesDb,
    user_vars::TursoUserVarsDb,
};
use tempdir::TempDir;

use crate::common::{generate_db::generate_db, load_config::load_config};

async fn setup() -> (
    Arc<dyn UserVarsDb>,
    Arc<dyn ServicesDb>,
    Arc<TursoDbConnection>,
    TempDir,
    Config,
) {
    let config = load_config(include_str!("./configs/vars_db_testdatas.yaml"));
    let (db, tempdir) = generate_db().await;
    let db = Arc::new(db);

    let vars_db = Arc::new(TursoUserVarsDb::new(db.clone()));
    let backups_db = Arc::new(TursoBackupsDb::new(db.clone()));
    let services_db = Arc::new(TursoServicesDb::new(db.clone(), backups_db));

    return (vars_db, services_db, db, tempdir, config);
}

#[tokio::test]
async fn test_var_doesnt_exist() {
    let (vars_db, _services_db, _db, _tempdir, _config) = setup().await;

    let result = vars_db
        .get_value(String::from("nonexistant_var"))
        .await
        .expect("Var doesn't exists");

    assert_eq!(result, None);

    let deps_fail = vars_db
        .get_dependencies(String::from("nonexistant_var"))
        .await;

    assert!(deps_fail.is_err());

    let savedeps_fail = vars_db
        .save_dependencies(String::from("nonexistant_var"), Vec::new())
        .await;

    assert!(savedeps_fail.is_err());
}

#[tokio::test]
async fn test_var_load_save_ok() {
    let (vars_db, _services_db, _db, _tempdir, _config) = setup().await;

    let test_var = String::from("test_var");

    vars_db
        .save_value(test_var.clone(), String::from("ValueOk"))
        .await
        .expect("Failed to save test_var");

    let result = vars_db
        .get_value(test_var.clone())
        .await
        .expect("Failed to get test_var");

    assert_eq!(result, Some(String::from("ValueOk")));

    vars_db
        .save_value(test_var.clone(), String::from("ValueOk2"))
        .await
        .expect("Failed to save test_var");

    let result = vars_db
        .get_value(test_var)
        .await
        .expect("Failed to get test_var");

    assert_eq!(result, Some(String::from("ValueOk2")));
}

#[tokio::test]
async fn test_var_dependencies_ok() {
    let (vars_db, services_db, _db, _tempdir, config) = setup().await;

    let test_var = String::from("test_var");

    vars_db
        .save_value(test_var.clone(), String::from("ValueOk"))
        .await
        .expect("Failed to save test_var");

    let deps = vars_db
        .get_dependencies(test_var.clone())
        .await
        .expect("Failed to get dependencies");

    assert_eq!(deps.len(), 0);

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

    let base_deps = vec![String::from("service-01"), String::from("service-02")];

    vars_db
        .save_dependencies(test_var.clone(), base_deps.clone())
        .await
        .expect("Failed to save dependencies");

    let deps = vars_db
        .get_dependencies(test_var.clone())
        .await
        .expect("Failed to get dependencies");

    assert_eq!(deps, base_deps);

    let new_deps = vec![String::from("service-03"), String::from("service-04")];

    vars_db
        .save_dependencies(test_var.clone(), new_deps.clone())
        .await
        .expect("Failed to save dependencies");

    let deps = vars_db
        .get_dependencies(test_var)
        .await
        .expect("Failed to get dependencies");

    assert_eq!(deps, new_deps);
}
