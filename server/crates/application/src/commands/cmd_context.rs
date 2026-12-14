use std::sync::Arc;

use crate::{
    generic::usecases::reloader::ConfigReloader,
    interactions::repositories::user_context::UserContext,
};

pub struct CmdContext {
    pub user_context: Arc<dyn UserContext>,
    pub config_reloader: Arc<ConfigReloader>,
    // This can depend on the frontend
    pub get_config_path: fn() -> String,
}
