use std::sync::Arc;

use application::{
    agent::repositories::agents_repository::AgentsRepository,
    database::repositories::agents_db::AgentsDb, generic::repositories::reloadable::Reloadable,
    interactions::repositories::user_context::UserContext,
    net::repositories::agent_connection::AgentConnection,
};
use async_trait::async_trait;
use config::{agent::config::AgentConfig, config::Config};
use domain::{agent::agent::Agent, backup::storage::Storage};
use log::warn;
use tokio::sync::RwLock;
use turso::core::alloc::HashSet;

use crate::agent::inmemory::agent::InMemoryAgent;

#[derive(Clone)]
pub struct InMemoryAgentsRepository {
    agents: Arc<RwLock<Vec<InMemoryAgent>>>,
    agents_db: Arc<dyn AgentsDb>,
}

impl InMemoryAgentsRepository {
    pub fn new(agents_db: Arc<dyn AgentsDb>, agents_config: Vec<AgentConfig>) -> Self {
        let agents = agents_config
            .into_iter()
            .map(|config| InMemoryAgent::new(config))
            .collect();

        let agents_locked = Arc::new(RwLock::new(agents));

        return Self {
            agents: agents_locked,
            agents_db,
        };
    }
}

#[async_trait]
impl AgentsRepository for InMemoryAgentsRepository {
    async fn ensure_agents(&self) -> Result<(), String> {
        for agent in self.agents.write().await.iter_mut() {
            let reverse_api_key = self.agents_db.ensure_agent(agent.id.clone()).await?;

            agent.agent = Some(Agent {
                api_key: agent.config.api_key.clone(),
                id: agent.config.id.clone(),
                ip: agent.config.ip.to_string(),
                reverse_api_key: reverse_api_key,
                storages: agent
                    .config
                    .storages
                    .iter()
                    .map(|(id, s)| {
                        Storage::new(
                            id.clone(),
                            s.path.clone(),
                            false,
                            s.fallback.clone(),
                            s.do_not_create,
                        )
                    })
                    .collect(),
                storages_configs: agent.config.storages.clone(),
            })
        }

        return Ok(());
    }

    async fn set_agents_net(
        &self,
        agent_id: String,
        net_agent: Arc<dyn AgentConnection>,
    ) -> Result<(), String> {
        let mut agents = self.agents.write().await;

        let agent = agents
            .iter_mut()
            .find(|a| a.id == agent_id)
            .ok_or(format!("Agent: {agent_id} not found!"))?;

        agent.net_agent = Some(net_agent.clone());

        return Ok(());
    }

    async fn get_agent_from_id(&self, id: String) -> Option<Agent> {
        let agents = self.agents.read().await;
        let agent = agents.iter().find(|agent| agent.config.id == id)?;

        return agent.agent.clone();
    }

    async fn get_agent_net(&self, id: String) -> Option<Arc<dyn AgentConnection>> {
        let agents = self.agents.read().await;
        let agent = agents.iter().find(|agent| agent.config.id == id)?;

        return agent.net_agent.clone();
    }

    async fn remove_agent_net(&self, id: String) {
        warn!(
            "Removing agent net for agent id: {}. Probably because of a keepalive failure!",
            id
        );

        let mut agents = self.agents.write().await;

        if let Some(agent) = agents.iter_mut().find(|agent| agent.config.id == id) {
            agent.net_agent = None;
        }
    }

    async fn disable_agent(&self, id_str: String) -> Result<(), String> {
        warn!(
            "Removing agent from in-memory repository for agent id: {}. Probably because of a service config reload! You NEED to restart the server soon.",
            id_str
        );

        let mut agents = self.agents.write().await;

        if let Some(agent) = agents.iter_mut().find(|agent| agent.config.id == id_str) {
            agent.agent = None;
            agent.net_agent = None;
        }

        self.agents_db.disable_agent(id_str).await?;

        return Ok(());
    }

    async fn get_all_agents(&self) -> Result<Vec<String>, String> {
        let agents = self.agents.read().await;

        let agent_ids = agents.iter().map(|agent| agent.config.id.clone()).collect();

        return Ok(agent_ids);
    }
}

#[async_trait]
impl Reloadable for InMemoryAgentsRepository {
    async fn reload(
        &self,
        config: &Config,
        user_context: Arc<dyn UserContext>,
    ) -> Result<(), String> {
        let mut agents = self.agents.write().await;

        let old_ids: HashSet<String> = agents.iter().map(|agent| agent.config.id.clone()).collect();
        let new_ids: HashSet<String> = config
            .agents_config
            .iter()
            .map(|agent_config| agent_config.id.clone())
            .collect();

        if old_ids != new_ids {
            user_context.println("Warning: The server cannot hot-reload adding or removing agents. Please restart the server to apply these changes.").await;
        }

        for agent in agents.iter_mut() {
            if let Some(new_config) = config
                .agents_config
                .iter()
                .find(|new_agent| new_agent.id == agent.config.id)
            {
                agent.config = new_config.clone();

                if let Some(agent) = &mut agent.agent {
                    agent.api_key = new_config.api_key.clone();
                    // agent.ip = new_config.ip.to_string();
                    // Do NOT hot-reload the IP, because then the actually connected agent will have a different IP than the one in the config, and that's not good.
                    if agent.ip != new_config.ip.to_string() {
                        user_context.println(&format!("Warning: The IP of agent {} has changed in the configuration. Please restart the server to apply these changes. (IP hot-reload is not supported)", agent.id)).await;
                    }

                    agent.storages = new_config
                        .storages
                        .iter()
                        .map(|(id, s)| {
                            Storage::new(
                                id.clone(),
                                s.path.clone(),
                                false,
                                s.fallback.clone(),
                                s.do_not_create,
                            )
                        })
                        .collect();

                    agent.storages_configs = new_config.storages.clone();
                }
            } else {
                user_context.println(&format!("Warning: Agent with id {} has been removed from the configuration. Please restart the server to apply these changes.", agent.config.id)).await;
            }
        }

        user_context.println("Reloaded agents configs").await;

        Ok(())
    }
}
