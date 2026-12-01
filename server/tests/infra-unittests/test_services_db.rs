use std::sync::Arc;

use application::database::repositories::services_db::ServicesDb;
use config::config::Config;
use infrastructure::database::turso::{
    backups::TursoBackupsDb, connection::TursoDbConnection, services::TursoServicesDb,
};
use tempdir::TempDir;

use crate::common::{generate_db::generate_db, load_config::load_config};

async fn setup() -> (Arc<dyn ServicesDb>, Arc<TursoDbConnection>, TempDir, Config) {
    let config = load_config(include_str!("./configs/backups_db_testdatas.yaml"));
    let (db, tempdir) = generate_db().await;
    let db = Arc::new(db);

    let backups_db = Arc::new(TursoBackupsDb::new(db.clone()));
    let services_db = Arc::new(TursoServicesDb::new(db.clone(), backups_db));

    return (services_db, db, tempdir, config);
}
