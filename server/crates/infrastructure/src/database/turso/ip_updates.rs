use std::sync::Arc;

use application::database::repositories::ip_updates_db::IpUpdatesDb;
use async_trait::async_trait;
use log::trace;
use turso::Connection;

use crate::sql;

use super::connection::TursoDbConnection;

pub struct TursoIpUpdatesDb {
    connection: Arc<TursoDbConnection>,
}

impl TursoIpUpdatesDb {
    pub fn new(connection: Arc<TursoDbConnection>) -> Self {
        Self { connection }
    }

    async fn service_id_from_id_str(
        &self,
        service_id_str: String,
        connection: &Connection,
    ) -> Result<Option<u64>, String> {
        let mut rows = connection
            .query(sql!(service=>get_service_id), (service_id_str,))
            .await
            .map_err(|e| e.to_string())?;

        if let Some(row) = rows.next().await.map_err(|e| e.to_string())? {
            let service_id: u64 = row.get(0).map_err(|e| e.to_string())?;

            return Ok(Some(service_id));
        } else {
            return Ok(None);
        }
    }

    async fn get_deps(
        &self,
        ip_dependency_id: u64,
        connection: &Connection,
    ) -> Result<Vec<(String, u64)>, String> {
        let mut rows = connection
            .query(
                sql!(ip_deps=>get_ip_update_dependencies),
                (ip_dependency_id,),
            )
            .await
            .map_err(|e| e.to_string())?;

        let mut dependencies: Vec<(String, u64)> = Vec::new();

        while let Some(row) = rows.next().await.map_err(|e| e.to_string())? {
            let dependency: String = row.get(0).map_err(|e| e.to_string())?;
            let id: u64 = row.get(1).map_err(|e| e.to_string())?;

            dependencies.push((dependency, id));
        }

        return Ok(dependencies);
    }
}

#[async_trait]
impl IpUpdatesDb for TursoIpUpdatesDb {
    async fn get_dependencies(&self, service_trigger: String) -> Result<Vec<String>, String> {
        let conn = self
            .connection
            .create_connection()
            .map_err(|e| e.to_string())?;

        let id_op = self
            .service_id_from_id_str(service_trigger.clone(), &conn)
            .await
            .map_err(|e| format!("Failed to get service trigger id: {}", e))?;

        let id = id_op.ok_or(format!("Service with id_str {} not found", service_trigger))?;

        let deps = self
            .get_deps(id, &conn)
            .await
            .map_err(|e| format!("Failed to get service dependencies: {}", e))?;

        return Ok(deps.into_iter().map(|(dep, _)| dep).collect());
    }

    async fn save_dependencies(
        &self,
        service_trigger_id_str: String,
        dependencies: Vec<String>,
    ) -> Result<(), String> {
        trace!(
            "Saving {} dependencies for service [trigger]: {service_trigger_id_str}",
            dependencies.len()
        );

        let conn = self
            .connection
            .create_connection()
            .map_err(|e| e.to_string())?;

        let service_trigger_id = self
            .service_id_from_id_str(service_trigger_id_str.clone(), &conn)
            .await
            .map_err(|e| format!("Failed to get service trigger id: {}", e))?
            .ok_or(format!(
                "Service with id_str {} not found",
                service_trigger_id_str
            ))?;

        // Remove existing dependencies
        conn.execute(sql!(ip_deps=>rm_all_ip_deps), (service_trigger_id,))
            .await
            .map_err(|e| format!("Failed to remove existing dependencies: {}", e))?;

        // Insert new dependencies
        for service_id in dependencies {
            let mut rows = conn
                .query(sql!(service=>get_service_id), (service_id.clone(),))
                .await
                .map_err(|e| format!("Failed to get service id for {}: {}", service_id, e))?;

            let first_row = rows
                .next()
                .await
                .map_err(|e| format!("Failed to get first row while getting service_id: {}", e))?;

            let first_row =
                first_row.ok_or(format!("Service with id_str {} not found", service_id))?;

            let service_id: u64 = first_row
                .get(0)
                .map_err(|e| format!("Failed to get service id from row: {}", e))?;

            conn.execute(sql!(ip_deps=>add_ip_dep), (service_trigger_id, service_id))
                .await
                .map_err(|e| format!("Failed to insert dependency: {}", e))?;
        }

        return Ok(());
    }
}
