use clap::Parser;
use clap::ValueEnum;
use consts::DEFAULT_CONFIG_FILE_PATH;

#[derive(Debug, ValueEnum, Clone)]
pub enum DaemonRunMode {
    #[value(name = "reloading")]
    Reloading,
    #[value(name = "normal")]
    Normal,
}

#[derive(Debug, Parser)]
#[command(author = "4rchXceed", version = env!("GIT_VERSION"), about = "Homelab Manager Daemon", long_about = None)]
pub struct DaemonCliArgs {
    #[arg(short, long, default_value = "normal")]
    pub mode: DaemonRunMode,
    #[arg(short, long, default_value = DEFAULT_CONFIG_FILE_PATH)]
    pub config_path: String,
    #[arg(short, long, default_value = None)]
    pub env_file: Option<String>,
}
