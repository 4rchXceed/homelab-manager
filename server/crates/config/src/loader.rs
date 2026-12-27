use std::collections::HashMap;
use std::path::PathBuf;
use std::{env::var, path::Path};

use potenv::Potenv;
use yaml_rust2::{Yaml, YamlEmitter, YamlLoader};

use crate::config::Config;
use crate::errors::{ConfigError, ConfigLoadError};
use consts::DEFAULT_CONFIG_FILE_PATH;

pub struct ConfigLoader {
    config_path: String,
    env_path: PathBuf,
}

impl ConfigLoader {
    pub fn new_from_env() -> Self {
        let config_path = var("CONFIG_FILE").unwrap_or(String::from(DEFAULT_CONFIG_FILE_PATH));

        let env_path = Path::new(&config_path)
            .parent()
            .unwrap_or(Path::new("."))
            .join(".env");

        return Self {
            config_path: config_path,
            env_path: env_path,
        };
    }

    pub fn with_path(config_path: String, env_path: String) -> Self {
        let env_path = Path::new(&env_path).to_path_buf();

        return Self {
            config_path: config_path,
            env_path: env_path,
        };
    }

    pub fn get_config_path(&self) -> Result<String, ()> {
        if Path::new(&self.config_path).exists() {
            return Ok(self.config_path.clone());
        } else {
            return Err(());
        }
    }

    pub fn load_from_string(
        &self,
        config_content: String,
    ) -> Result<(Config, String), ConfigLoadError> {
        let config_raw = YamlLoader::load_from_str(config_content.as_str())
            .map_err(|e| ConfigLoadError::YamlParseError(e))?;

        let res = self
            .post_process_config(config_raw)
            .map_err(|e| ConfigLoadError::ConfigError(e))?;

        return Ok((res, config_content));
    }

    fn process_enhanced_yaml(
        config: Vec<Yaml>,
        base_path: PathBuf,
        vars: &HashMap<String, String>,
    ) -> Result<Vec<Yaml>, ConfigLoadError> {
        let mut processed_config = Vec::new();

        for yaml in config.iter() {
            let processed_yaml =
                Self::process_enhanced_object(yaml.clone(), base_path.clone(), vars)?;

            processed_config.push(processed_yaml);
        }

        return Ok(processed_config);
    }

    fn process_enhanced_object(
        mut obj: Yaml,
        base_path: PathBuf,
        vars: &HashMap<String, String>,
    ) -> Result<Yaml, ConfigLoadError> {
        if let Some(vec) = obj.as_mut_vec() {
            for item in vec.iter_mut() {
                *item = Self::process_enhanced_object(item.clone(), base_path.clone(), vars)?;
            }
        } else if let Some(hash) = obj.as_mut_hash() {
            if let Some(env_var) = hash.get(&Yaml::from_str("_env")) {
                if let Some(env_var_str) = env_var.as_str() {
                    let env_value = if let Some(value) = vars.get(env_var_str) {
                        value.clone()
                    } else {
                        var(env_var_str)
                            .map_err(|_| ConfigLoadError::EnvVarNotFound(env_var_str.to_string()))?
                    };

                    return Ok(Yaml::from_str(&env_value));
                }
            } else if let Some(include_path) = hash.get(&Yaml::from_str("_import")) {
                if let Some(include_path_str) = include_path.as_str() {
                    let include_content = std::fs::read_to_string(base_path.join(include_path_str))
                        .map_err(|e| {
                            ConfigLoadError::FailedToReadIncludeFile(
                                include_path_str.to_string(),
                                e.to_string(),
                            )
                        })?;

                    let include_yaml_docs = YamlLoader::load_from_str(include_content.as_str())
                        .map_err(|e| {
                            ConfigLoadError::YamlImportParseError(include_path_str.to_string(), e)
                        })?;

                    let include_yaml = include_yaml_docs
                        .get(0)
                        .ok_or(ConfigLoadError::YamlImportNoDocument)?;

                    let include_base_path = base_path
                        .join(include_path_str)
                        .parent()
                        .unwrap_or(&base_path)
                        .to_path_buf();

                    let processed_include_yaml = Self::process_enhanced_object(
                        include_yaml.clone(),
                        include_base_path,
                        vars,
                    )?;

                    return Ok(processed_include_yaml);
                }
            } else {
                for (_, value) in hash.iter_mut() {
                    *value = Self::process_enhanced_object(value.clone(), base_path.clone(), vars)?;
                }
            }

            if let Some(_toremove) = hash.get(&Yaml::from_str("$schema")) {
                hash.remove(&Yaml::from_str("$schema"));
            }
        }

        return Ok(obj);
    }

    pub fn load(&self) -> Result<(Config, String), ConfigLoadError> {
        let vars = if self.env_path.exists() {
            Potenv::default()
                .evaluate([self.env_path.to_str().unwrap_or(".env")])
                .map_err(|e| {
                    ConfigLoadError::FailedToLoadEnv(
                        self.env_path.display().to_string(),
                        e.to_string(),
                    )
                })?
                .collect()
        } else {
            HashMap::new()
        };

        let config_path = self
            .get_config_path()
            .map_err(|_| ConfigLoadError::FileNotFound(self.config_path.clone()))?;

        let config_content = std::fs::read_to_string(config_path)
            .map_err(|e| ConfigLoadError::ConfigReadError(e))?;

        let config_raw = YamlLoader::load_from_str(config_content.as_str())
            .map_err(|e| ConfigLoadError::YamlParseError(e))?;

        let config_raw_processed = Self::process_enhanced_yaml(
            config_raw,
            PathBuf::from(&self.config_path)
                .parent()
                .unwrap_or(Path::new("."))
                .to_path_buf(),
            &vars,
        )?;

        let mut output = String::new();
        {
            let mut emitter = YamlEmitter::new(&mut output);

            if let Some(first) = config_raw_processed.first() {
                emitter
                    .dump(first)
                    .map_err(|e| ConfigLoadError::YamlEmitError(e.to_string()))?;
            }
        }

        let res = self
            .post_process_config(config_raw_processed)
            .map_err(|e| ConfigLoadError::ConfigError(e))?;

        return Ok((res, output));
    }

    pub fn post_process_config(
        &self,
        config_raw: Vec<yaml_rust2::Yaml>,
    ) -> Result<Config, ConfigError> {
        let first = config_raw.first().ok_or(ConfigError::NoConfig)?;

        let config = Config::from_yaml(first)?;

        return Ok(config);
    }
}
