use std::sync::Arc;

use application::database::repositories::user_vars_db::UserVarsDb;
use async_trait::async_trait;
use log::trace;
use turso::Connection;

use crate::sql;

use super::connection::TursoDbConnection;

pub struct TursoUserVarsDb {
    connection: Arc<TursoDbConnection>,
}

impl TursoUserVarsDb {
    pub fn new(connection: Arc<TursoDbConnection>) -> Self {
        Self { connection }
    }

    async fn id_from_id_str(
        &self,
        id_str: String,
        connection: &Connection,
    ) -> Result<Option<u64>, String> {
        let mut rows = connection
            .query(sql!(user_var=>get_var_id), (id_str,))
            .await
            .map_err(|e| e.to_string())?;

        let first_row = rows.next().await.map_err(|e| e.to_string())?;

        if let Some(row) = first_row {
            let id: u64 = row.get(0).map_err(|e| e.to_string())?;

            return Ok(Some(id));
        } else {
            return Ok(None);
        }
    }

    async fn get_deps(
        &self,
        user_var_id: u64,
        connection: &Connection,
    ) -> Result<Vec<(String, u64)>, String> {
        let mut rows = connection
            .query(sql!(user_var=>get_var_dependencies), (user_var_id,))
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

    async fn save_var_opt(&self, var_id: String, value: Option<String>) -> Result<(), String> {
        trace!("Updating value of var: {var_id}");

        let conn = self
            .connection
            .create_connection()
            .map_err(|e| e.to_string())?;

        if self.value_exists(var_id.clone()).await? {
            conn.execute(sql!(user_var=>update_user_var_value), (value, var_id))
                .await
                .map_err(|e| e.to_string())?;

            return Ok(());
        } else {
            conn.execute(sql!(user_var=>insert_user_var_value), (var_id, value))
                .await
                .map_err(|e| e.to_string())?;

            return Ok(());
        }
    }

    async fn value_exists(&self, var_id: String) -> Result<bool, String> {
        let conn = self
            .connection
            .create_connection()
            .map_err(|e| e.to_string())?;

        let mut rows = conn
            .query(sql!(user_var=>get_user_var_value), (var_id.clone(),))
            .await
            .map_err(|e| e.to_string())?;

        let first_row = rows.next().await.map_err(|e| e.to_string())?;

        if let Some(_) = first_row {
            return Ok(true);
        } else {
            return Ok(false);
        }
    }
}

#[async_trait]
impl UserVarsDb for TursoUserVarsDb {
    async fn get_value(&self, var_id: String) -> Result<Option<String>, String> {
        let conn = self
            .connection
            .create_connection()
            .map_err(|e| e.to_string())?;

        let mut rows = conn
            .query(sql!(user_var=>get_user_var_value), (var_id.clone(),))
            .await
            .map_err(|e| e.to_string())?;

        let first_row = rows.next().await.map_err(|e| e.to_string())?;

        if let Some(row) = first_row {
            let value: Option<String> = row.get(0).map_err(|e| e.to_string())?;

            return Ok(value);
        } else {
            return Ok(None);
        }
    }

    async fn save_value(&self, var_id: String, value: String) -> Result<(), String> {
        return self.save_var_opt(var_id, Some(value)).await;
    }

    async fn get_dependencies(&self, var_id: String) -> Result<Vec<String>, String> {
        let conn = self
            .connection
            .create_connection()
            .map_err(|e| e.to_string())?;

        let id_op = self
            .id_from_id_str(var_id.clone(), &conn)
            .await
            .map_err(|e| format!("Failed to get var id: {}", e))?;

        let id = match id_op {
            Some(id) => id,
            None => {
                return Ok(Vec::new()); // If the variable doesn't exist, it has no dependencies, but we shouldn't return an error, just an empty list.
            }
        };

        let deps = self
            .get_deps(id, &conn)
            .await
            .map_err(|e| format!("Failed to get var dependencies: {}", e))?;

        return Ok(deps.into_iter().map(|(dep, _)| dep).collect());
    }

    async fn save_dependencies(
        &self,
        var_id: String,
        dependencies: Vec<String>,
    ) -> Result<(), String> {
        trace!(
            "Saving {} dependencies for var: {var_id}",
            dependencies.len()
        );

        let conn = self
            .connection
            .create_connection()
            .map_err(|e| e.to_string())?;

        let variable_id_op = self
            .id_from_id_str(var_id.clone(), &conn)
            .await
            .map_err(|e| format!("Failed to get var id: {}", e))?;

        let variable_id = match variable_id_op {
            Some(id) => id,
            None => {
                self.save_var_opt(var_id.clone(), None)
                    .await
                    .map_err(|e| format!("Failed to create var {var_id}: {}", e))?;

                self.id_from_id_str(var_id.clone(), &conn)
                    .await
                    .map_err(|e| {
                        format!("Failed to get var id after creating var {var_id}: {}", e)
                    })?
                    .ok_or(format!(
                        "Var with id_str {} still not found even after creating it :(",
                        var_id
                    ))?
            }
        };

        // Remove existing dependencies
        conn.execute(sql!(user_var=>rm_all_var_deps), (variable_id,))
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

            conn.execute(sql!(user_var=>add_var_dep), (service_id, variable_id))
                .await
                .map_err(|e| format!("Failed to insert dependency: {}", e))?;
        }

        return Ok(());
    }

    async fn list_all(&self) -> Result<Vec<String>, String> {
        let conn = self
            .connection
            .create_connection()
            .map_err(|e| e.to_string())?;

        let mut rows = conn
            .query(sql!(user_var=>list_all_vars), ())
            .await
            .map_err(|e| e.to_string())?;

        let mut vars: Vec<String> = Vec::new();

        while let Some(row) = rows.next().await.map_err(|e| e.to_string())? {
            let var_id: String = row.get(0).map_err(|e| e.to_string())?;

            vars.push(var_id);
        }

        return Ok(vars);
    }
}
