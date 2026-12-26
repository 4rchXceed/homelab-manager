use std::sync::Arc;

use crate::{
    generic::usecases::reloader::ConfigReloader,
    interactions::repositories::user_context::UserContext,
    services::usecases::{assign_service::AssignService, unassign_service::UnassignService},
};

pub struct CmdContext {
    pub user_context: Arc<dyn UserContext>,
    pub config_reloader: Arc<ConfigReloader>,
    pub service_assign: Arc<AssignService>,
    pub service_unassign: Arc<UnassignService>,
    // This can depend on the frontend
    pub get_config_path: fn() -> String,
    pub get_env_path: fn() -> String,
}
