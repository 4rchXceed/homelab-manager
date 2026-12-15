use std::sync::Arc;

use tokio::{
    sync::{
        RwLock,
        mpsc::{Receiver, Sender},
    },
    time::Instant,
};

use crate::{config::Config, db::database::Database};

#[derive(Clone)]
pub struct AgentContext {
    #[allow(dead_code)]
    pub db: Arc<RwLock<Database>>,
    pub config: Arc<RwLock<Config>>,
    pub last_keepalive: Arc<RwLock<Option<Instant>>>,
    pub kill: Sender<()>,
}

impl AgentContext {
    pub fn new(db: Database, config: Config) -> (Self, Receiver<()>) {
        let (kill_sender, kill_receiver) = tokio::sync::mpsc::channel(1);

        return (
            Self {
                db: Arc::new(RwLock::new(db)),
                config: Arc::new(RwLock::new(config)),
                last_keepalive: Arc::new(RwLock::new(None)),
                kill: kill_sender,
            },
            kill_receiver,
        );
    }
}
