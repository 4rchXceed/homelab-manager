use std::collections::HashMap;

use ini::ini;

use crate::errors::ConfigError;

#[derive(Clone)]
pub struct Config {
    // Auth
    pub id: String,                   // Required
    pub api_key: String,              // Required
    pub file_server_username: String, // Required
    pub file_server_password: String, // Required
    // Paths
    pub service_folder: String,   // Optional
    pub certificate_path: String, // Required
    pub database_path: String,    // Optional
    // Connection
    pub server_host: String,   // Required
    pub server_port: u16,      // Optional
    pub file_server_port: u16, // Optional
    #[allow(dead_code)]
    pub backup_relay_port: u16, // Optional
    pub keepalive_max_interval: u64, // Optional
    // Other (optional)
    pub log_level: String,          // Optional
    pub sandbox_base_image: String, // Optional
}

impl Config {
    pub fn from_ini(ini_path: String) -> Result<Self, ConfigError> {
        let ini = ini!(safe ini_path).map_err(|e| ConfigError::FailedToOpenIniFile(e))?;

        let auth_section = ini
            .get("auth")
            .ok_or(ConfigError::MissingSection("auth".to_string()))?
            .iter()
            .filter_map(|(k, v)| match v {
                Some(value) => Some((k.clone(), value.clone())),
                None => None,
            })
            .collect::<std::collections::HashMap<String, String>>();

        let id = auth_section.get("id").ok_or(ConfigError::MissingKey(
            "id".to_string(),
            "auth".to_string(),
        ))?;

        let api_key = auth_section.get("api_key").ok_or(ConfigError::MissingKey(
            "api_key".to_string(),
            "auth".to_string(),
        ))?;

        let file_server_username =
            auth_section
                .get("file_server_username")
                .ok_or(ConfigError::MissingKey(
                    "file_server_username".to_string(),
                    "auth".to_string(),
                ))?;

        let file_server_password =
            auth_section
                .get("file_server_password")
                .ok_or(ConfigError::MissingKey(
                    "file_server_password".to_string(),
                    "auth".to_string(),
                ))?;

        let paths_section = ini
            .get("paths")
            .ok_or(ConfigError::MissingSection("paths".to_string()))?
            .iter()
            .filter_map(|(k, v)| match v {
                Some(value) => Some((k.clone(), value.clone())),
                None => None,
            })
            .collect::<std::collections::HashMap<String, String>>();

        let service_folder = paths_section
            .get("service_folder")
            .unwrap_or(&"services".to_string())
            .to_string();

        let database = paths_section
            .get("database")
            .unwrap_or(&"db.json".to_string())
            .to_string();

        let certificate_path =
            paths_section
                .get("certificate_path")
                .ok_or(ConfigError::MissingKey(
                    "certificate_path".to_string(),
                    "paths".to_string(),
                ))?;

        let connection_section = ini
            .get("connection")
            .ok_or(ConfigError::MissingSection("connection".to_string()))?
            .iter()
            .filter_map(|(k, v)| match v {
                Some(value) => Some((k.clone(), value.clone())),
                None => None,
            })
            .collect::<std::collections::HashMap<String, String>>();

        let server_host = connection_section
            .get("server_host")
            .ok_or(ConfigError::MissingKey(
                "server_host".to_string(),
                "connection".to_string(),
            ))?;

        let server_port = connection_section
            .get("server_port")
            .unwrap_or(&"4398".to_string())
            .parse::<u16>()
            .map_err(|_| {
                ConfigError::MissingKey("server_port".to_string(), "connection".to_string())
            })?;

        let file_server_port = connection_section
            .get("file_server_port")
            .unwrap_or(&"4399".to_string())
            .parse::<u16>()
            .map_err(|_| {
                ConfigError::MissingKey("file_server_port".to_string(), "connection".to_string())
            })?;

        let backup_server_port = connection_section
            .get("backup_server_port")
            .unwrap_or(&"4397".to_string())
            .parse::<u16>()
            .map_err(|_| {
                ConfigError::MissingKey("backup_server_port".to_string(), "connection".to_string())
            })?;

        let keepalive_max_interval = connection_section
            .get("keepalive_max_interval")
            .unwrap_or(&"30".to_string())
            .parse::<u64>()
            .map_err(|_| {
                ConfigError::MissingKey(
                    "keepalive_max_interval".to_string(),
                    "connection".to_string(),
                )
            })?;

        let other_section = ini
            .get("other")
            .unwrap_or(&HashMap::new())
            .iter()
            .filter_map(|(k, v)| match v {
                Some(value) => Some((k.clone(), value.clone())),
                None => None,
            })
            .collect::<std::collections::HashMap<String, String>>();

        let log_level = other_section
            .get("log_level")
            .unwrap_or(&"info".to_string())
            .to_string();

        let sandbox_base_image = other_section
            .get("sandbox_base_image")
            .unwrap_or(&"debian:bookworm".to_string())
            .to_string();

        return Ok(Self {
            id: id.clone(),
            api_key: api_key.clone(),
            file_server_username: file_server_username.clone(),
            file_server_password: file_server_password.clone(),
            service_folder: service_folder.clone(),
            certificate_path: certificate_path.clone(),
            database_path: database,
            server_host: server_host.clone(),
            server_port: server_port,
            file_server_port: file_server_port,
            backup_relay_port: backup_server_port,
            keepalive_max_interval: keepalive_max_interval,
            log_level: log_level,
            sandbox_base_image: sandbox_base_image,
        });
    }
}
