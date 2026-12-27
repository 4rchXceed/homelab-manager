use utils::config::parse_time;
use yaml_rust2::Yaml;

use crate::{
    errors::ConfigError,
    service::{backup::config::BackupConfig, config_file::config::ConfigFileConfig},
};
use consts::{
    DEFAULT_SERVICE_DESCRIPTION, DEFAULT_START_COMMANDS, DEFAULT_START_TIMEOUT,
    DEFAULT_STOP_COMMANDS, DEFAULT_STOP_TIMEOUT,
};

#[derive(Debug, Clone)]
pub struct ServiceConfig {
    pub id: String,
    pub description: String,
    pub data_dirs: Vec<String>,
    pub backup_configs: Vec<BackupConfig>,
    pub config_files: Vec<ConfigFileConfig>,
    pub stop_cmd: Vec<String>,
    pub stop_timeout: usize,
    pub start_cmd: Vec<String>,
    pub start_timeout: usize,
}

impl ServiceConfig {
    pub fn from_yaml(yaml: &Yaml, key: String) -> Result<Self, ConfigError> {
        let description = yaml["description"]
            .as_str()
            .unwrap_or(DEFAULT_SERVICE_DESCRIPTION);
        let data_dirs = yaml["datas"]
            .as_vec()
            .unwrap_or(&Vec::new())
            .iter()
            .map(|v| {
                v.as_str()
                    .ok_or(ConfigError::ServiceConfigDataDirInvalid(key.clone()))
                    .map(|s| s.to_string())
            })
            .collect::<Result<Vec<String>, ConfigError>>()?;

        let stop_cmd = yaml["stop_cmd"]
            .as_vec()
            .unwrap_or(&DEFAULT_STOP_COMMANDS.map(|s| Yaml::from_str(s)).to_vec())
            .iter()
            .map(|v| {
                v.as_str()
                    .ok_or(ConfigError::ServiceConfigStopCmdCommandNotString(
                        key.to_string(),
                    ))
                    .map(|s| s.to_string())
            })
            .collect::<Result<Vec<String>, ConfigError>>()?;

        let stop_timeout = parse_time(
            yaml["stop_timeout"]
                .as_str()
                .unwrap_or(DEFAULT_STOP_TIMEOUT),
        )
        .map_err(|e| ConfigError::ServiceConfigStopTimeoutInvalid(key.clone(), e))?;

        let start_cmd = yaml["start_cmd"]
            .as_vec()
            .unwrap_or(&DEFAULT_START_COMMANDS.map(|s| Yaml::from_str(s)).to_vec())
            .iter()
            .map(|v| {
                v.as_str()
                    .ok_or(ConfigError::ServiceConfigStopCmdCommandNotString(
                        key.to_string(),
                    ))
                    .map(|s| s.to_string())
            })
            .collect::<Result<Vec<String>, ConfigError>>()?;

        let start_timeout = parse_time(
            yaml["start_timeout"]
                .as_str()
                .unwrap_or(DEFAULT_START_TIMEOUT),
        )
        .map_err(|e| ConfigError::ServiceConfigStopTimeoutInvalid(key.clone(), e))?;

        let mut backup_configs = Vec::new();

        if !yaml["backups"].is_badvalue() {
            if let Some(backup_configs_raw) = yaml["backups"].as_vec() {
                for backup_config_raw in backup_configs_raw.iter() {
                    let backup_config = BackupConfig::from_yaml(backup_config_raw)?;

                    backup_configs.push(backup_config);
                }
            } else {
                return Err(ConfigError::ServiceConfigBackupConfigsNotArray(key.clone()));
            }
        }

        let mut config_files = Vec::new();

        if !yaml["config_files"].is_badvalue() {
            if let Some(config_files_raw) = yaml["config_files"].as_vec() {
                for config_file_raw in config_files_raw.iter() {
                    let config_file = ConfigFileConfig::from_yaml(config_file_raw)?;

                    config_files.push(config_file);
                }
            } else {
                return Err(ConfigError::ServiceConfigConfigFilesNotArray(key.clone()));
            }
        }

        return Ok(Self {
            id: key,
            description: String::from(description),
            data_dirs: data_dirs,
            backup_configs: backup_configs,
            config_files: config_files,
            stop_cmd: stop_cmd,
            stop_timeout: stop_timeout,
            start_cmd: start_cmd,
            start_timeout: start_timeout,
        });
    }
}
