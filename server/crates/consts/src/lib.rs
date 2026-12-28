use std::time::Duration;

pub const TEMP_DIR_PREFIX: &str = "homelab-manager-";
pub const DEFAULT_CONFIG_FILE_PATH: &str = "./config/config.yaml";
pub const DEFAULT_ENV_FILE_PATH: &str = "./config/.env";
pub const DEFAULT_SERVICES_FOLDER: &str = "services";
pub const DEFAULT_DATABASE_FILE_PATH: &str = "database.db";
pub const DEFAULT_UNIX_SOCKET_PATH: &str = "/tmp/homelab-manager.sock";
pub const DEFAULT_SERVICE_DESCRIPTION: &str = "No description provided.";
pub const DEFAULT_BASH_GENERATOR_TIMEOUT: &str = "60s";
pub const DEFAULT_STARTUP_TIMEOUT: &str = "120s";
pub const DEFAULT_FILESERVER_STARTUP_TIMEOUT: &str = "12s";
pub const DEFAULT_KEEPALIVE_INTERVAL: &str = "5s";
pub const DEFAULT_BACKUP_CHECK_INTERVAL: &str = "1m";
pub const DEFAULT_STOP_TIMEOUT: &str = "30s";
pub const DEFAULT_START_TIMEOUT: &str = "30s";
pub const DEFAULT_SERVER_PORT: i64 = 4398;
pub const DEFAULT_FILE_SERVER_PORT: i64 = 4399;
pub const DEFAULT_BACKUP_TRANSFER_PORT: i64 = 4397;
pub const MAX_PORT_NBR: i64 = 65535;
pub const DEFAULT_FALLBACK_STORAGE: &str = "fallback";
pub const SEND_SLEEP_DELAY: u64 = 50; // in milliseconds
pub const DEFAULT_SMALL_OPERATION_TIMEOUT: Duration = Duration::from_secs(5);
pub const DEFAULT_LOG_LEVEL: &str = "INFO";
pub const DEFAULT_FILE_SERVER_TIMEOUT: Duration = Duration::from_secs(1000);
pub const DEFAULT_FILE_SERVER_LOCAL_PORT: u16 = 4339;
pub const DAEMON_MODE_FILE_PATH: &str = "/tmp/homelab-manager-mode";
pub const DEFAULT_STOP_COMMANDS: [&str; 1] = ["docker compose stop"];
pub const DEFAULT_RELOAD_COMMANDS: [&str; 1] = ["docker compose restart"];
pub const DEFAULT_START_COMMANDS: [&str; 1] = ["docker compose up -d"];
pub const DEFAULT_SERVICES_FOLDER_SYNC_TIMEOUT_SECS: Duration = Duration::from_secs(120);

// Some long texts
pub const DAEMON_PROMPT_ERROR_MESSAGE: &str =
"Error: the startup of the daemon requires a prompt to be answered, but the daemon is not running in a TTY.
Here's what you can do to fix this:
1. Run the daemon in a TTY: terminal or console. Over SSH for example.
2. Run it in 'reloading' mode, which will only reload things that will never require a user input. You can do this with one of these 3 methods:
Priority #1 Restart the daemon with the command daemon:restart --mode reload OR create the file /tmp/homelab-manager-mode with the content 'reload' (it needs to be deletable by the user running the daemon)
Priority #2 Use the CLI argument '--mode reload'
Priority #3 Set the environment variable 'HOMELAB_MANAGER_MODE' to 'reload'";

pub const DAEMON_OLD_CONFIG_ERROR_MESSAGE: &str = "
Should not happen...
This probably means that:
1. The database is corrupted
2. An update to the server has been done, the update changed the configuration format and a migration method was written incorrectly, or not written at all.
Please report this issue to the developer.
Meanwhile the new, unchecked configuration will be used. Use config:reload as soon as possible to reload the configuration and save it to the database, so that this error doesn't happen again.
";
