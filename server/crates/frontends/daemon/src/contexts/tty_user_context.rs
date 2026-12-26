use std::io::Write;

use application::interactions::repositories::user_context::UserContext;
use async_trait::async_trait;
use log::{error, info};

pub struct TTYUserContext {}

impl TTYUserContext {
    pub fn new() -> Self {
        return Self {};
    }
}

#[async_trait]
impl UserContext for TTYUserContext {
    async fn println(&self, message: &str) {
        let info_message = format!("[INFO]: {}", message);

        info!("{}", info_message);
    }

    async fn print(&self, message: &str) {
        print!("{}", message);

        let _ = std::io::stdout().flush();
    }

    async fn error_print(&self, message: &str) {
        let error_message = format!("\x1b[31m[ERROR]: {}\x1b[0m", message);

        error!("{}", error_message);
    }

    async fn prompt(&self, message: &str) -> Result<String, String> {
        self.print(message).await;

        let mut input = String::new();

        std::io::stdin()
            .read_line(&mut input)
            .map_err(|e| format!("Failed to read input: {}", e))?;

        return Ok(input.trim().to_string());
    }
}
