use yaml_rust2::Yaml;

use crate::errors::ConfigError;
use utils::config::{parse_file_size, parse_time};

#[derive(Debug, Clone)]
pub enum BackupType {
    Full,
    Incremental,
}

#[derive(Debug, Clone)]
pub struct BackupConfig {
    pub id: String,
    pub backup_type: BackupType,
    pub max_size: usize,
    pub max_age: usize,
    pub schedule: usize,
    pub no_backup_on_creation: bool,
}

impl BackupConfig {
    pub fn from_yaml(yaml: &Yaml) -> Result<Self, ConfigError> {
        let id = yaml["id"]
            .as_str()
            .ok_or(ConfigError::BackupConfigIdMissing)?;
        let backup_type_str = yaml["type"]
            .as_str()
            .ok_or(ConfigError::BackupConfigBackupTypeMissing(String::from(id)))?;
        let max_size_raw = yaml["max_size"]
            .as_str()
            .ok_or(ConfigError::BackupConfigMaxSizeMissing(String::from(id)))?;
        let max_age_raw = yaml["max_age"]
            .as_str()
            .ok_or(ConfigError::BackupConfigMaxAgeMissing(String::from(id)))?;
        let schedule_raw = yaml["schedule"]
            .as_str()
            .ok_or(ConfigError::BackupConfigScheduleMissing(String::from(id)))?;
        let max_size = parse_file_size(max_size_raw)
            .map_err(|e| ConfigError::BackupConfigMaxSizeParseError(String::from(id), e))?;

        let max_age = parse_time(max_age_raw)
            .map_err(|e| ConfigError::BackupConfigMaxAgeParseError(String::from(id), e))?;

        let schedule = parse_time(schedule_raw)
            .map_err(|e| ConfigError::BackupConfigScheduleParseError(String::from(id), e))?;

        let no_backup_on_creation = yaml["no_backup_on_creation"].as_bool().unwrap_or(false);

        let backup_type = match backup_type_str {
            "full" => BackupType::Full,
            "incremental" => BackupType::Incremental,
            _ => {
                return Err(ConfigError::BackupConfigBackupTypeWrong(String::from(id)));
            }
        };

        return Ok(Self {
            id: String::from(id),
            backup_type,
            max_size,
            max_age,
            schedule,
            no_backup_on_creation,
        });
    }
}
