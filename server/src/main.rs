use std::sync::Arc;

use application::commands::repositories::commands_manager::CommandsManager;
use cli::runner::CliRunner;
use config::loader::ConfigLoader;
use infrastructure::{
    commands::{
        commands::test::TestCliCommand, inmemory::commands_manager::InMemoryCommandsManager,
    },
    init_app,
    logger::simple_logger::init::init_logger,
};

#[tokio::main]
async fn main() {
    // Test implementation
    // Init
    init_app().expect("Failed to init app");

    // The config
    let config = ConfigLoader::new_from_env()
        .load()
        .map_err(|e| e.to_string())
        .expect("Failed to load config")
        .0;

    // The logger
    init_logger(config.config_general.log_level).expect("Failed to set log level");

    let commands_manager = Arc::new(InMemoryCommandsManager::new());

    commands_manager
        .register_command(Arc::new(TestCliCommand::new()))
        .await;

    let mut cli =
        CliRunner::new(config.config_general, commands_manager).expect("Failed to init CLI runner");

    cli.run().await;
}
