use std::{path::Path, sync::Arc};

use application::{
    commands::repositories::commands_manager::CommandsManager,
    interactions::repositories::user_context::UserContext,
};
use config::generic::config::GeneralConfig;
use interprocess::local_socket::{GenericFilePath, ListenerOptions, tokio::prelude::*};
use log::{error, info};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    sync::RwLock,
    task::JoinHandle,
};

use crate::{errors::CliError, user_context::CliUserContext};

pub struct CliRunner {
    local_socket: LocalSocketListener,
    commands_manager: Arc<dyn CommandsManager>,
}

impl CliRunner {
    pub fn new(
        general_config: GeneralConfig,
        commands_manager: Arc<dyn CommandsManager>,
    ) -> Result<Self, CliError> {
        let socket_path = general_config.cli_socket_path;

        if Path::new(&socket_path).exists() {
            std::fs::remove_file(&socket_path)
                .map_err(|e| CliError::LocalSocketCreationError(e.to_string()))?;
        }

        let path = socket_path
            .clone()
            .to_fs_name::<GenericFilePath>()
            .map_err(|e| CliError::FailedToGenerateFileName(e.to_string()))?;

        let listener = ListenerOptions::new()
            .name(path)
            .create_tokio()
            .map_err(|e| CliError::LocalSocketCreationError(e.to_string()))?;

        info!("Server listening at {socket_path}!");

        Ok(Self {
            local_socket: listener,
            commands_manager: commands_manager,
        })
    }

    pub async fn println_raw(
        stream: Arc<RwLock<LocalSocketStream>>,
        message: &str,
        newline: bool,
    ) -> Result<(), CliError> {
        let mut stream = stream.write().await;

        let info_message = format!("{}", message);

        stream
            .write_all(info_message.as_bytes())
            .await
            .map_err(|e| CliError::LocalSocketWriteError(e.to_string()))?;

        if newline {
            stream
                .write_all(b"\n")
                .await
                .map_err(|e| CliError::LocalSocketWriteError(e.to_string()))?;
        }

        stream
            .flush()
            .await
            .map_err(|e| CliError::LocalSocketWriteError(e.to_string()))?;

        Ok(())
    }

    pub async fn get_until_newline(
        stream: Arc<RwLock<LocalSocketStream>>,
    ) -> Result<String, CliError> {
        let mut stream = stream.write().await;

        let mut buffer = Vec::new();

        loop {
            let mut byte = [0u8; 1];
            let bytes_read = stream
                .read(&mut byte)
                .await
                .map_err(|e| CliError::LocalSocketReadError(e.to_string()))?;

            if bytes_read == 0 {
                break;
            }

            if byte[0] == b'\n' {
                break;
            }

            buffer.push(byte[0]);
        }

        let result =
            String::from_utf8(buffer).map_err(|e| CliError::LocalSocketReadError(e.to_string()))?;

        Ok(result)
    }

    pub async fn handle_client(
        stream: LocalSocketStream,
        commands_manager: Arc<dyn CommandsManager>,
    ) -> Result<(), CliError> {
        let stream = Arc::new(RwLock::new(stream));

        let user_context = Arc::new(CliUserContext::new(stream.clone()));

        loop {
            Self::println_raw(stream.clone(), "cli@homelab-manager:# ", false).await?;

            let command_line = Self::get_until_newline(stream.clone()).await?;

            let command_line = command_line.trim();

            let mut parts = command_line.split_whitespace();

            let command_name = match parts.next() {
                Some(name) => name,
                None => continue,
            };

            if command_name == "cli:exit" {
                user_context.println("Bye ^.^").await;

                break Ok(());
            }

            if command_name == "exit" {
                user_context.println("Please use cli:exit. Thanks!").await;

                continue;
            }

            let args: Vec<String> = parts.map(|s| s.to_string()).collect();

            commands_manager
                .execute_command(command_name, &args, user_context.clone())
                .await;
        }
    }

    pub async fn run(&mut self) {
        let mut handle_threads: Vec<JoinHandle<()>> = Vec::new();

        loop {
            let accept_result = self.local_socket.accept().await;
            let commands_manager = self.commands_manager.clone();

            match accept_result {
                Ok(stream) => {
                    let handle_thread = tokio::spawn(async move {
                        let result = Self::handle_client(stream, commands_manager).await;

                        match result {
                            Ok(_) => {}
                            Err(e) => {
                                error!("Error while handling cli connection: {}", e);
                            }
                        }
                    });

                    handle_threads.push(handle_thread);
                }
                Err(e) => {
                    error!("Error while accepting cli connection: {}", e);
                }
            }
        }
    }
}
