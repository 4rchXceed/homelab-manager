use std::sync::Arc;

use crate::{
    agent::usecases::sync_services_folder::ServicesFolderSync,
    database::repositories::user_vars_db::UserVarsDb,
    generic::usecases::reloader::ConfigReloader,
    interactions::repositories::user_context::UserContext,
    services::usecases::{
        assign_service::AssignService, regenerate::RegenerateService,
        unassign_service::UnassignService,
    },
};

pub struct CmdContext {
    pub user_context: Arc<dyn UserContext>,
    pub config_reloader: Arc<ConfigReloader>,
    pub service_assign: Arc<AssignService>,
    pub service_unassign: Arc<UnassignService>,
    pub sync_services_folder: Arc<ServicesFolderSync>,
    pub regenerate_service: Arc<RegenerateService>,
    pub user_vars_db: Arc<dyn UserVarsDb>,
    // This can depend on the frontend
    pub get_config_path: fn() -> String,
    pub get_env_path: fn() -> String,
}
