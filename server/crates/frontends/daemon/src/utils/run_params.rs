use std::path::Path;

use consts::{DAEMON_MODE_FILE_PATH, DEFAULT_CONFIG_FILE_PATH, DEFAULT_ENV_FILE_PATH};
use tokio::sync::OnceCell;

use crate::cli_args::{DaemonCliArgs, DaemonRunMode};

static MODE: OnceCell<DaemonRunMode> = OnceCell::const_new();
static CONFIG_PATH: OnceCell<String> = OnceCell::const_new();
static ENV_PATH: OnceCell<String> = OnceCell::const_new();

fn set_env_path(args: &DaemonCliArgs) {
    let config_path = get_config_path().clone();

    let mut env_path = Path::new(&config_path)
        .parent()
        .unwrap_or(Path::new("."))
        .join(".env")
        .to_string_lossy()
        .to_string();

    let env = std::env::var("HOMELAB_MANAGER_ENV_PATH");

    if let Ok(env_env_path) = env {
        env_path = env_env_path;
    }

    if let Some(env_path_arg) = &args.env_file {
        env_path = env_path_arg.clone();
    }

    let set_result = ENV_PATH.set(env_path);

    if let Err(_) = set_result {
        eprintln!("Failed to set env path");
    }
}

pub fn get_env_path() -> String {
    let env_path = ENV_PATH.get();

    if let Some(env_path) = env_path {
        return env_path.clone();
    }

    return String::from(DEFAULT_ENV_FILE_PATH);
}

fn set_config_path(args: &DaemonCliArgs) {
    let mut config_path = args.config_path.clone();

    let env = std::env::var("HOMELAB_MANAGER_CONFIG_PATH");

    if let Ok(env_config_path) = env {
        config_path = env_config_path;
    }

    let set_result = CONFIG_PATH.set(config_path);

    if let Err(_) = set_result {
        eprintln!("Failed to set config path");
    }
}

pub fn get_config_path() -> String {
    let config_path = CONFIG_PATH.get();

    if let Some(config_path) = config_path {
        return config_path.clone();
    }

    return String::from(DEFAULT_CONFIG_FILE_PATH);
}

fn set_mode(args: &DaemonCliArgs) {
    let mut mode = args.mode.clone();

    let env = std::env::var("HOMELAB_MANAGER_MODE");

    if let Ok(env_mode) = env {
        if env_mode == "reloading" {
            mode = DaemonRunMode::Reloading;
        }

        if env_mode == "normal" {
            mode = DaemonRunMode::Normal;
        }
    }

    if Path::new(DAEMON_MODE_FILE_PATH).exists() {
        let old_mode = mode.clone();

        let read_result = std::fs::read_to_string(DAEMON_MODE_FILE_PATH);

        match read_result {
            Ok(file_content) => {
                let file_content_trimmed = file_content.trim();

                if file_content_trimmed == "reloading" {
                    mode = DaemonRunMode::Reloading;
                }
                if file_content_trimmed == "normal" {
                    mode = DaemonRunMode::Normal;
                }
            }
            Err(e) => {
                println!("Failed to read mode file: {e}, defaulting to normal mode");
            }
        }

        let remove_result = std::fs::remove_file(DAEMON_MODE_FILE_PATH);

        if let Err(e) = remove_result {
            println!(
                "Failed to remove mode file: {e}. Reverting to normal mode, else the daemon will be stuck in reloading mode"
            );

            mode = old_mode;
        }
    }

    let set_result = MODE.set(mode);

    if let Err(_) = set_result {
        eprintln!("Failed to set daemon mode");
    }
}

pub async fn get_daemon_mode() -> DaemonRunMode {
    let mode = MODE.get();

    if let Some(mode) = mode {
        return mode.clone();
    }

    return DaemonRunMode::Normal;
}

pub async fn is_reloading_mode() -> bool {
    match get_daemon_mode().await {
        DaemonRunMode::Reloading => true,
        _ => false,
    }
}

pub fn set_params(args: &DaemonCliArgs) {
    set_mode(args);
    set_config_path(args);
    // AFTER set_config_path
    set_env_path(args);
}
