use std::collections::HashMap;

use yaml_rust2::Yaml;

use crate::errors::ConfigError;
use crate::{
    agent::config::AgentConfig, generator::config::GeneratorBaseConfig,
    generic::config::GeneralConfig, service::config::ServiceConfig,
};

#[derive(Debug, Clone)]
pub struct Config {
    pub config_general: GeneralConfig,
    pub generators_config: HashMap<String, GeneratorBaseConfig>,
    pub services_config: HashMap<String, ServiceConfig>,
    pub agents_config: Vec<AgentConfig>,
}

impl Config {
    pub fn from_yaml(yaml: &Yaml) -> Result<Config, ConfigError> {
        if yaml["config"].is_badvalue() {
            return Err(ConfigError::NoGeneralConfig);
        }
        let config_general = GeneralConfig::from_yaml(&yaml["config"])?;

        let mut generators_config: HashMap<String, GeneratorBaseConfig> = HashMap::new();
        if yaml["generators"].is_badvalue() {
            return Err(ConfigError::NoGeneratorsConfig);
        }

        let generators_config_raw = yaml["generators"]
            .as_hash()
            .ok_or(ConfigError::GeneratorsConfigNotObject)?;

        for (key, value) in generators_config_raw.iter() {
            let key_str = key.as_str().ok_or(ConfigError::OneGeneratorKeyNotFound)?;

            let generator_config = GeneratorBaseConfig::from_yaml(value, String::from(key_str))?;
            generators_config.insert(key_str.to_string(), generator_config);
        }

        let services_config_raw = yaml["services"]
            .as_hash()
            .ok_or(ConfigError::ServicesConfigNotObject)?;

        let mut services_config: HashMap<String, ServiceConfig> = HashMap::new();
        for (key, value) in services_config_raw.iter() {
            let key_str = key.as_str().ok_or(ConfigError::OneServiceKeyNotFound)?;

            let service_config = ServiceConfig::from_yaml(value, String::from(key_str))?;

            services_config.insert(key_str.to_string(), service_config);
        }

        let agents_config_raw = yaml["agents"]
            .as_vec()
            .ok_or(ConfigError::AgentConfigMissing)?;

        let mut agents_config: Vec<AgentConfig> = Vec::new();
        for agent_config_raw in agents_config_raw.iter() {
            let agent_config = AgentConfig::from_yaml(agent_config_raw)?;
            agents_config.push(agent_config);
        }

        return Ok(Self {
            config_general: config_general,
            generators_config: generators_config,
            services_config: services_config,
            agents_config: agents_config,
        });
    }
}
