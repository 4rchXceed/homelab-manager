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
}
