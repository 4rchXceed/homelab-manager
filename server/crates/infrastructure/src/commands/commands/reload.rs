use application::commands::{cmd_context::CmdContext, repositories::command::Command};
use async_trait::async_trait;
use config::loader::ConfigLoader;
use log::error;

const HELP: &str = "This command will reload the configuration from it's path.
It's default path is at: ./config/config.yaml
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
- config:reload [path_to_new_config_file]";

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
        let config_path = if args.len() > 0 {
            args[0].clone()
        } else {
            (context.get_config_path)()
        };

        let new_config = ConfigLoader::with_path(config_path)
            .load()
            .map_err(|e| e.to_string())?
            .0;

        error!("TODO: Implement checks for what can be reloaded and what can't be reloaded");

        context
            .config_reloader
            .reload(new_config, context.user_context.clone())
            .await
            .map_err(|e| e.to_string())?;

        return Ok(());
    }
}
