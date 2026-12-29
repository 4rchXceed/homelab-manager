use std::collections::HashMap;

use yaml_rust2::{Yaml, YamlEmitter, YamlLoader, yaml::Hash};

use crate::runtime::errors::ConfigRuntimeError;

pub struct ConfigRuntime {
    pub assignments: HashMap<String, String>,
}

impl ConfigRuntime {
    pub fn from_str(content: String) -> Result<ConfigRuntime, ConfigRuntimeError> {
        let yaml = YamlLoader::load_from_str(&content)
            .map_err(|e| ConfigRuntimeError::YamlParseError(e.to_string()))?;

        let document = yaml.get(0).ok_or(ConfigRuntimeError::NoDocumentFound)?;

        let assignments_raw = document
            .as_hash()
            .ok_or(ConfigRuntimeError::YamlIsNotAKeyValueDict)?
            .get(&Yaml::from_str("assignments"))
            .ok_or(ConfigRuntimeError::NoAssignmentsSection)?;

        let assignments = assignments_raw
            .as_hash()
            .ok_or(ConfigRuntimeError::AssignmentsIsNotAKeyValueDict)?
            .iter()
            .map(|(k, v)| {
                Ok((
                    k.as_str()
                        .ok_or(ConfigRuntimeError::AssignmentsOneKeyIsNotString)?
                        .to_string(),
                    v.as_str()
                        .ok_or(ConfigRuntimeError::AssignmentsOneValueIsNotString)?
                        .to_string(),
                ))
            })
            .collect::<Result<HashMap<String, String>, ConfigRuntimeError>>()?;

        Ok(ConfigRuntime { assignments })
    }

    pub fn from_file(path: &str) -> Result<ConfigRuntime, ConfigRuntimeError> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| ConfigRuntimeError::FileReadError(e.to_string()))?;

        Self::from_str(content)
    }

    pub fn to_yaml(&self) -> Result<String, ConfigRuntimeError> {
        let mut hash = Hash::new();

        for (service_id, agent_id) in &self.assignments {
            hash.insert(Yaml::from_str(service_id), Yaml::from_str(agent_id));
        }

        let assignments_yaml = Yaml::Hash(hash);

        let mut yaml_hash = Hash::new();
        yaml_hash.insert(Yaml::from_str("assignments"), assignments_yaml);

        let yaml = Yaml::Hash(yaml_hash);

        let mut output = String::new();

        {
            let mut writer = YamlEmitter::new(&mut output);

            writer
                .dump(&yaml)
                .map_err(|e| ConfigRuntimeError::FailedToWriteYaml(e.to_string()))?;
        }

        Ok(output)
    }

    pub fn write_to_file(&self, path: &str) -> Result<(), ConfigRuntimeError> {
        let yaml_content = self.to_yaml()?;

        std::fs::write(path, yaml_content)
            .map_err(|e| ConfigRuntimeError::FileWriteError(e.to_string()))?;

        Ok(())
    }
}
