use std::time::Duration;

use application::net::repositories::agent_connection::{AgentConnection, MessageId};
use async_trait::async_trait;
use domain::agent::protocol::message::{AgentToServerMsg, ServerToAgentMsg};

#[allow(unused)]
pub struct PanicAgentConnection {}

impl PanicAgentConnection {
    #[allow(unused)]
    pub fn new() -> Self {
        Self {}
    }
}

#[async_trait]
impl AgentConnection for PanicAgentConnection {
    async fn close(&self) -> Result<(), String> {
        Ok(())
    }
    async fn start_processing(&self) {}

    async fn send_message(&self, _message: ServerToAgentMsg) -> Result<MessageId, String> {
        panic!("send_message called on PanicAgentConnection");
    }

    async fn receive_message(&self, _id: MessageId) -> Result<AgentToServerMsg, String> {
        panic!("receive_message called on PanicAgentConnection");
    }

    async fn send_pingpong(
        &self,
        message: ServerToAgentMsg,
        _timeout: Duration,
    ) -> Result<AgentToServerMsg, String> {
        panic!(
            "send_pingpong called on PanicAgentConnection with message: {:?}",
            message
        );
    }
}
