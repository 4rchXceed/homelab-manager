use config::config::Config;

pub struct ConfigCompareResult {
    pub general_config_changed: bool,
    pub dirty_services: Vec<String>,
    pub dirty_generators: Vec<String>,
    pub removed_services: Vec<String>,
    pub removed_agents: Vec<String>,
}

impl ConfigCompareResult {
    pub fn no_changes() -> Self {
        return Self {
            general_config_changed: false,
            dirty_services: Vec::new(),
            dirty_generators: Vec::new(),
            removed_services: Vec::new(),
            removed_agents: Vec::new(),
        };
    }

    pub fn all_changes(config: &Config) -> Self {
        return Self {
            general_config_changed: true,
            dirty_services: config.services_config.keys().cloned().collect(),
            dirty_generators: config.generators_config.keys().cloned().collect(),
            removed_services: Vec::new(),
            removed_agents: Vec::new(),
        };
    }
}
