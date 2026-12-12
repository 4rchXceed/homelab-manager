use std::sync::Arc;

use application::interactions::repositories::user_context::UserContext;
use async_trait::async_trait;
use interprocess::local_socket::tokio::prelude::*;
use log::error;
use tokio::sync::RwLock;

use crate::{errors::CliError, runner::CliRunner};

pub struct CliUserContext {
    stream: Arc<RwLock<LocalSocketStream>>,
}

impl CliUserContext {
    pub fn new(stream: Arc<RwLock<LocalSocketStream>>) -> Self {
        Self { stream }
    }
}

#[async_trait]
impl UserContext for CliUserContext {
    async fn println(&self, message: &str) {
        let info_message = format!("[INFO]: {}", message);

        match CliRunner::println_raw(self.stream.clone(), &info_message, true).await {
            Ok(_) => {}
            Err(e) => error!("Error with client socket: {e}"),
        }
    }

    async fn print(&self, message: &str) {
        match CliRunner::println_raw(self.stream.clone(), &message, false).await {
            Ok(_) => {}
            Err(e) => error!("Error with client socket: {e}"),
        }
    }

    async fn error_print(&self, message: &str) {
        let error_message = format!("\x1b[31m[ERROR]: {}\x1b[0m", message);

        match CliRunner::println_raw(self.stream.clone(), &error_message, true).await {
            Ok(_) => {}
            Err(e) => error!("Error with client socket: {e}"),
        }
    }

    async fn prompt(&self, message: &str) -> Result<String, String> {
        let prompt_message = format!("\x1b[34m[PROMPT]: {}\x1b[0m", message);

        CliRunner::println_raw(self.stream.clone(), &prompt_message, true)
            .await
            .map_err(|e| e.to_string())?;

        let input = CliRunner::get_until_newline(self.stream.clone())
            .await
            .map_err(|e| CliError::LocalSocketReadError(e.to_string()).to_string())?;

        Ok(input)
    }
}
