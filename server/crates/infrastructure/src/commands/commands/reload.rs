use application::commands::{cmd_context::CmdContext, repositories::command::Command};
use async_trait::async_trait;
use config::loader::ConfigLoader;

const HELP: &str = "This command will reload the configuration from it's path.
It's default path is at: ./config/config.yaml
It's possible to use a different path by providing it as an argument to this command.
Some values may be loaded from an env file, which is by default at: ./config/.env. You can also provide a different path to the env file as the 2nd argument to this command.
!! With a bad config file, this command will fail and the daemon will continue to run with the previous configuration loaded !!
And if the config file is valid, but there's a problem with it's logic, the daemon will use a half-reloaded configuration, which may cause problems with the daemon's operation. Please restart the daemon if you encounter any problems after using this command.
So please be careful when using this command.
What can be reloaded:
- services (100%)
- generator configs (100%)
- agent configs (everything except adding/removing agents and the agent's IP address)
What can't be reloaded:
- all configuration under 'general' (like ports, log level, etc)
This command can take 0 or 1 argument, which is the path to the config file to reload from (but the next time you reload the config / restart the server the old one will be saved).
Usage:
- config:reload [path_to_new_config_file] [path_to_env_file]
If no arguments are provided, the default config path will be used.
If one argument is provided, it will be used as the config path. (but the env path will still be the default one)
If two arguments are provided, the first one will be used as the config path and the second one will be used as the env path.
";

pub struct ReloadConfigCommand;

impl ReloadConfigCommand {
    pub fn new() -> Self {
        Self {}
    }
}

#[async_trait]
impl Command for ReloadConfigCommand {
    fn get_name(&self) -> String {
        return String::from("config:reload");
    }

    fn get_help(&self) -> String {
        return String::from(HELP);
    }

    async fn execute(&self, context: &CmdContext, args: Vec<String>) -> Result<(), String> {
        let config_path = if let Some(arg) = args.get(0) {
            arg.clone()
        } else {
            (context.get_config_path)()
        };

        let env_path = if let Some(arg) = args.get(1) {
            arg.clone()
        } else {
            (context.get_env_path)()
        };

        let (new_config, new_config_raw) = ConfigLoader::with_path(config_path, env_path)
            .load()
            .map_err(|e| e.to_string())?;

        context
            .config_reloader
            .reload(new_config, new_config_raw, context.user_context.clone())
            .await
            .map_err(|e| e.to_string())?;

        return Ok(());
    }
}
