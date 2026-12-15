use std::sync::Arc;

use crate::{
    generic::usecases::reloader::ConfigReloader,
    interactions::repositories::user_context::UserContext,
    services::usecases::assign_service::AssignService,
};

pub struct CmdContext {
    pub user_context: Arc<dyn UserContext>,
    pub config_reloader: Arc<ConfigReloader>,
    pub service_assign: Arc<AssignService>,
    // This can depend on the frontend
    pub get_config_path: fn() -> String,
}
