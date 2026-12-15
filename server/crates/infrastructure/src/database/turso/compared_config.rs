use std::collections::HashMap;

use config::{
    config::Config, generator::config::GeneratorBaseConfig, generic::config::GeneralConfig,
    service::config_file::config::ConfigFileConfig,
};
use domain::config::compare_result::ConfigCompareResult;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparedConfig {
    pub general_config: GeneralConfig,
    pub generators_configs: HashMap<String, GeneratorBaseConfig>,
    pub services_config_files: HashMap<String, Vec<ConfigFileConfig>>,
    pub services_ids: Vec<String>,
    pub agents_ids: Vec<String>,
}

impl ComparedConfig {
    pub fn from_config(config: &Config) -> Self {
        let general_config = config.config_general.clone();
        let generators_configs = config
            .generators_config
            .iter()
            .map(|(id, cfg)| {
                let mut cfg = cfg.clone();
                cfg.arguments = HashMap::new(); // Same as services config files
                (id.clone(), cfg)
            })
            .collect();
        // We want to ignore the args of the generators when comparing configs, because they are not saved in the state db, but exists in the newly loaded config.
        let services_config_files = config
            .services_config
            .iter()
            .map(|(service_id, service_config)| {
                (
                    service_id.clone(),
                    service_config
                        .config_files
                        .clone()
                        .iter_mut()
                        .map(|cf| {
                            cf.generators_config
                                .iter_mut()
                                .for_each(|cfg_arg| cfg_arg.args = Default::default());
                            cf.clone()
                        })
                        .collect::<Vec<ConfigFileConfig>>(),
                )
            })
            .collect();
        let agents_ids = config.agents_config.iter().map(|a| a.id.clone()).collect();
        let services_ids = config.services_config.keys().cloned().collect();

        return Self {
            general_config,
            generators_configs,
            services_config_files,
            agents_ids,
            services_ids,
        };
    }

    pub fn compare(&self, other: &ComparedConfig) -> ConfigCompareResult {
        let general_config_changed = self.general_config != other.general_config;

        let mut dirty_generators = Vec::new();
        // We want to check for: - added generators, - removed generators, - changed generators
        for (generator_id, generator_config) in &other.generators_configs {
            if let Some(other_generator_config) = self.generators_configs.get(generator_id) {
                if generator_config != other_generator_config {
                    dirty_generators.push(generator_id.clone());
                }
            } else {
                dirty_generators.push(generator_id.clone());
            }
        }

        for generator_id in self.generators_configs.keys() {
            if !other.generators_configs.contains_key(generator_id) {
                dirty_generators.push(generator_id.clone());
            }
        }

        let mut dirty_services = Vec::new();
        // We want to check for: - added services, - changed services (but only if the config changed)
        for (service_id, service_config_files) in &other.services_config_files {
            if let Some(other_service_config_files) = self.services_config_files.get(service_id) {
                if service_config_files != other_service_config_files {
                    dirty_services.push(service_id.clone());
                }
            } else {
                dirty_services.push(service_id.clone());
            }
        }

        let removed_agents = self
            .agents_ids
            .iter()
            .filter(|agent_id| !other.agents_ids.contains(agent_id))
            .cloned()
            .collect();

        let removed_services = self
            .services_ids
            .iter()
            .filter(|service_id| !other.services_ids.contains(service_id))
            .cloned()
            .collect();

        return ConfigCompareResult {
            general_config_changed,
            dirty_generators,
            dirty_services,
            removed_agents,
            removed_services,
        };
    }
}
