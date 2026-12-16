use consts::DEFAULT_RELOAD_COMMANDS;
use serde::{Deserialize, Serialize};
use yaml_rust2::Yaml;

use crate::{errors::ConfigError, service::config_file::generator::config::GeneratorConfig};
use utils::config::parse_time;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConfigFileConfig {
    pub path: String,
    pub reload_cmd: Vec<String>,
    pub reload_timeout: usize,
    pub generators_config: Vec<GeneratorConfig>,
}

impl ConfigFileConfig {
    pub fn from_yaml(yaml: &Yaml) -> Result<Self, ConfigError> {
        let path = yaml["path"]
            .as_str()
            .ok_or(ConfigError::ConfigFileConfigPathMissing)?;

        let reload_cmd = yaml["reload_cmd"]
            .as_vec()
            .unwrap_or(&DEFAULT_RELOAD_COMMANDS.map(|s| Yaml::from_str(s)).to_vec())
            .iter()
            .map(|v| {
                v.as_str()
                    .ok_or(ConfigError::ConfigFileReloadCmdCommandNotString(
                        path.to_string(),
                    ))
                    .map(|s| s.to_string())
            })
            .collect::<Result<Vec<String>, ConfigError>>()?;

        let reload_timeout_raw = yaml["reload_timeout"].as_str().unwrap_or("5s");
        let reload_timeout = parse_time(reload_timeout_raw).map_err(|e| {
            ConfigError::ConfigFileReloadTimeoutParseError(path.to_string(), e.to_string())
        })?;

        let generators_config_raw =
            yaml["generators"]
                .as_vec()
                .ok_or(ConfigError::ServiceConfigGeneratorsNotArray(
                    path.to_string(),
                ))?;

        let mut generator_configs = Vec::new();
        for generator_config_raw in generators_config_raw.iter() {
            let generator_config = GeneratorConfig::from_yaml(generator_config_raw)?;

            generator_configs.push(generator_config);
        }

        return Ok(Self {
            path: String::from(path),
            reload_cmd: reload_cmd,
            reload_timeout: reload_timeout,
            generators_config: generator_configs,
        });
    }
}
