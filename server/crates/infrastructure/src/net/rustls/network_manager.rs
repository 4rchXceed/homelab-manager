use log::{error, trace};
use std::{sync::Arc, time::Duration};

use application::{
    agent::repositories::agents_repository::AgentsRepository,
    net::repositories::{agent_connection::AgentConnection, net_manager::NetworkManager},
};
use async_trait::async_trait;
use config::generic::config::GeneralConfig;
use domain::agent::protocol::message::{AgentToServerMsg, ServerToAgentMsg};
use tokio::{
    net::{TcpListener, TcpStream},
    sync::RwLock,
    task::JoinHandle,
    time::sleep,
};
use tokio_rustls::server::TlsStream;
use turso::core::alloc::Vec;

use crate::{
    common::net::{create_connection::create_connection, errors::NetError},
    net::rustls::{
        agent_connection::RustTlsAgentConnection, authenticator::TlsAgentAuthenticator,
        errors::AgentCommunicationError,
    },
};

pub struct RustlsNetworkManager {
    tcp_listener: Arc<RwLock<TcpListener>>,
    tcp_acceptor: Arc<tokio_rustls::TlsAcceptor>,
    agent_authenticator: Arc<TlsAgentAuthenticator>,
    agent_repo: Arc<dyn AgentsRepository>,
    keepalive_threads: Arc<RwLock<Vec<JoinHandle<Result<(), String>>>>>,
    keepalive_interval: Duration,
}

impl RustlsNetworkManager {
    pub async fn listen(
        port: usize,
        generic_config: GeneralConfig,
        agent_repo: Arc<dyn AgentsRepository>,
    ) -> Result<Self, NetError> {
        let (acceptor, listener) =
            create_connection(port as u16, generic_config.net_config).await?;

        return Ok(Self {
            tcp_listener: Arc::new(RwLock::new(listener)),
            tcp_acceptor: Arc::new(acceptor),
            agent_authenticator: Arc::new(TlsAgentAuthenticator::new(agent_repo.clone())),
            agent_repo: agent_repo,
            keepalive_threads: Arc::new(RwLock::new(Vec::new())),
            keepalive_interval: Duration::from_secs(generic_config.keepalive_interval as u64),
        });
    }

    async fn accept_new(&self) -> Result<TlsStream<TcpStream>, String> {
        let listener = self.tcp_listener.read().await;
        let acceptor = self.tcp_acceptor.clone();

        let (tcp_stream, _) = listener.accept().await.map_err(|e| e.to_string())?;

        let tls_stream = acceptor
            .accept(tcp_stream)
            .await
            .map_err(|e| e.to_string())?;

        return Ok(tls_stream);
    }

    async fn start_keepalive_thread(
        &self,
        agent: Arc<dyn AgentConnection>,
        interval: Duration,
        agent_id: String,
    ) -> JoinHandle<Result<(), String>> {
        let agent = agent.clone();
        let agent_repo = self.agent_repo.clone();

        return tokio::spawn(async move {
            loop {
                let ping_message = ServerToAgentMsg::Ping;
                match agent.send_pingpong(ping_message, interval).await {
                    Ok(r) => {
                        match r {
                            AgentToServerMsg::Pong => {
                                // Keepalive successful
                                trace!("Received keepalive pong from agent: {}", agent_id);
                            }
                            _ => {
                                error!(
                                    "Unexpected response to keepalive ping for agent: {}. Removing agent from connected agents!!!",
                                    agent_id
                                );

                                agent.close().await.map_err(|e| e.to_string())?;
                                agent_repo.remove_agent_net(agent_id.clone()).await;

                                return Err(
                                    AgentCommunicationError::InvalidKeepalivePingPongResponse(
                                        agent_id.clone(),
                                    )
                                    .to_string(),
                                );
                            }
                        }
                    }
                    Err(e) => {
                        error!(
                            "Error during keepalive pingpong: {}. Removing agent from connected agents!!!!",
                            e
                        );

                        agent.close().await.map_err(|e| e.to_string())?;
                        agent_repo.remove_agent_net(agent_id.clone()).await;

                        return Err(AgentCommunicationError::KeepalivePingPongError(
                            agent_id.clone(),
                            e,
                        )
                        .to_string());
                    }
                }

                sleep(interval).await;
            }
        });
    }
}

#[async_trait]
impl NetworkManager for RustlsNetworkManager {
    async fn accept_new_auth_agent(&self) -> Result<(Arc<dyn AgentConnection>, String), String> {
        let mut tls_stream = self.accept_new().await?;

        let agent = self
            .agent_authenticator
            .authenticate(&mut tls_stream)
            .await
            .map_err(|e| e.to_string())?;

        let agent_net = Arc::new(RustTlsAgentConnection::new(tls_stream));

        self.agent_repo
            .set_agents_net(agent.id.clone(), agent_net.clone())
            .await
            .map_err(|e| format!("Failed to set agent net: {}", e))?;

        let mut keepalive_threads = self.keepalive_threads.write().await;

        let keepalive_thread = self
            .start_keepalive_thread(agent_net.clone(), self.keepalive_interval, agent.id.clone())
            .await;

        keepalive_threads.push(keepalive_thread);

        return Ok((agent_net, agent.id));
    }
}
