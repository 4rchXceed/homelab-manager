use std::sync::Arc;

use application::database::repositories::{backups_db::BackupsDb, services_db::ServicesDb};
use async_trait::async_trait;
use config::service::config::ServiceConfig;
use domain::services::{service::Service, sync_config::SyncConfig};
use log::trace;
use turso::{Connection, Row};

use crate::{database::turso::connection::TursoDbConnection, sql};

pub struct TursoServicesDb {
    connection: Arc<TursoDbConnection>,
    backups_db: Arc<dyn BackupsDb>,
}

impl TursoServicesDb {
    pub fn new(connection: Arc<TursoDbConnection>, backups_db: Arc<dyn BackupsDb>) -> Self {
        return Self {
            connection,
            backups_db,
        };
    }

    async fn process_service_row(
        &self,
        row: Row,
        service: ServiceConfig,
    ) -> Result<Service, String> {
        let agent_host_id = row.get::<Option<String>>(2).map_err(|e| e.to_string())?;
        let last_sync = row.get::<Option<i64>>(0).map_err(|e| e.to_string())?;
        let sync_time = row.get::<Option<i64>>(1).map_err(|e| e.to_string())?;
        let sync_agent_id = row.get::<Option<String>>(3).map_err(|e| e.to_string())?;
        let sync_storage_id = row.get::<Option<String>>(4).map_err(|e| e.to_string())?;

        let sync_config = if let Some(sync_time) = sync_time
            && let Some(sync_agent_id) = sync_agent_id
            && let Some(sync_storage_id) = sync_storage_id
        {
            Some(SyncConfig {
                last_sync: last_sync,
                sync_agent_id: sync_agent_id,
                sync_agent_storage_id: sync_storage_id,
                sync_time: sync_time,
            })
        } else {
            None
        };

        let backups = self
            .backups_db
            .ensure_backups_for_service(service.id.clone(), service.backup_configs.clone())
            .await?;

        let service = Service::from_config_and_db(service, agent_host_id, sync_config, backups);

        return Ok(service);
    }

    async fn insert_service(
        &self,
        conn: Connection,
        service: ServiceConfig,
    ) -> Result<Service, String> {
        conn.execute(sql!(service=>insert_service), (service.id.clone(),))
            .await
            .map_err(|e| e.to_string())?;

        let backups = self
            .backups_db
            .ensure_backups_for_service(service.id.clone(), service.backup_configs.clone())
            .await
            .map_err(|e| format!("Failed to ensure backups: {e}"))?;

        let service = Service::from_config_and_db(service, None, None, backups);

        return Ok(service);
    }

    async fn service_exists(&self, conn: Connection, service_id: String) -> Result<bool, String> {
        let mut rows = conn
            .query(sql!(service=>get_service_fields), (service_id,))
            .await
            .map_err(|e| e.to_string())?;

        let service_exists = rows.next().await.map_err(|e| e.to_string())?.is_some();

        return Ok(service_exists);
    }
}

#[async_trait]
impl ServicesDb for TursoServicesDb {
    async fn ensure_service(&self, service: ServiceConfig) -> Result<Service, String> {
        trace!("Ensuring services: {} into database", service.id);

        let conn = self
            .connection
            .create_connection()
            .map_err(|e| e.to_string())?;

        let mut rows = conn
            .query(sql!(service=>get_service_fields), (service.id.clone(),))
            .await
            .map_err(|e| e.to_string())?;

        let service = if let Some(row) = rows.next().await.map_err(|e| e.to_string())? {
            trace!("Service already exists in database");
            self.process_service_row(row, service)
                .await
                .map_err(|e| format!("Failed to process service results from db: {e}"))?
        } else {
            trace!("Service does not exist in database, inserting");
            self.insert_service(conn, service)
                .await
                .map_err(|e| format!("Failed to insert service into db: {e}"))?
        };

        return Ok(service);
    }

    async fn update_agent_for(
        &self,
        service_id: String,
        agent_host_id: Option<String>,
    ) -> Result<(), String> {
        let conn = self
            .connection
            .create_connection()
            .map_err(|e| e.to_string())?;

        let agent_host_id = match agent_host_id {
            Some(agent_host_id) => {
                let mut rows = conn
                    .query(sql!(agent=>get_agent_db_id), (agent_host_id.clone(),))
                    .await
                    .map_err(|e| e.to_string())?;

                let row = rows
                    .next()
                    .await
                    .map_err(|e| e.to_string())?
                    .ok_or("Agent not found in database")?;

                Some(row.get::<i64>(0).map_err(|e| e.to_string())?)
            }
            None => None,
        };

        if !self
            .service_exists(conn.clone(), service_id.clone())
            .await
            .map_err(|e| format!("Failed to check if service already exists in the db: {e}"))?
        {
            return Err(String::from("Service not found"));
        }

        conn.execute(
            sql!(service=>update_service_agent_id),
            (agent_host_id, service_id),
        )
        .await
        .map_err(|e| e.to_string())?;

        return Ok(());
    }

    async fn disable_service(&self, service_id: String) -> Result<(), String> {
        let conn = self
            .connection
            .create_connection()
            .map_err(|e| e.to_string())?;

        conn.execute(sql!(service=>disable_service), (service_id,))
            .await
            .map_err(|e| e.to_string())?;

        Ok(())
    }

    async fn is_service_dirty(&self, service_id: String) -> Result<bool, String> {
        let conn = self
            .connection
            .create_connection()
            .map_err(|e| e.to_string())?;

        let mut rows = conn
            .query(sql!(service=>is_service_dirty), (service_id,))
            .await
            .map_err(|e| e.to_string())?;

        let row = rows
            .next()
            .await
            .map_err(|e| e.to_string())?
            .ok_or("Service not found in database")?;

        let dirty = row.get::<bool>(0).map_err(|e| e.to_string())?;

        return Ok(dirty);
    }

    async fn set_service_dirty(&self, service_id: String, dirty: bool) -> Result<(), String> {
        let conn = self
            .connection
            .create_connection()
            .map_err(|e| e.to_string())?;

        conn.execute(sql!(service=>set_service_is_dirty), (dirty, service_id))
            .await
            .map_err(|e| e.to_string())?;

        return Ok(());
    }
}
