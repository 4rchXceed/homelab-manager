use std::{io::IsTerminal, sync::Arc};

use application::interactions::repositories::user_context::UserContext;
use async_trait::async_trait;
use consts::DAEMON_PROMPT_ERROR_MESSAGE;

use crate::contexts::tty_user_context::TTYUserContext;

pub struct StartupUserContext {
    forward_context: Arc<dyn UserContext>,
}

impl StartupUserContext {
    pub fn new() -> Self {
        return Self {
            forward_context: Arc::new(TTYUserContext::new()),
        };
    }

    pub fn running_in_tty(&self) -> bool {
        return std::io::stdin().is_terminal();
    }
}

#[async_trait]
impl UserContext for StartupUserContext {
    async fn println(&self, message: &str) {
        self.forward_context.println(message).await;
    }

    async fn print(&self, message: &str) {
        self.forward_context.print(message).await;
    }

    async fn error_print(&self, message: &str) {
        self.forward_context.error_print(message).await;
    }

    async fn prompt(&self, message: &str) -> Result<String, String> {
        if self.running_in_tty() {
            return self.forward_context.prompt(message).await;
        }
        return Err(String::from(DAEMON_PROMPT_ERROR_MESSAGE));
    }
}
