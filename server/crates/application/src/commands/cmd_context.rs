use std::sync::Arc;

use crate::{
    agent::{
        repositories::agents_repository::AgentsRepository,
        usecases::sync_services_folder::ServicesFolderSync,
    },
    database::repositories::{services_db::ServicesDb, user_vars_db::UserVarsDb},
    generic::usecases::reloader::ConfigReloader,
    interactions::repositories::user_context::UserContext,
    services::{
        repositories::services_repository::ServicesRepository,
        usecases::{
            assign_service::AssignService, regenerate::RegenerateService,
            runtime_config_manager::RuntimeConfigManager, start::StartService, stop::StopService,
            unassign_service::UnassignService,
        },
    },
};

pub struct CmdContext {
    pub user_context: Arc<dyn UserContext>,
    pub config_reloader: Arc<ConfigReloader>,
    pub service_assign: Arc<AssignService>,
    pub service_unassign: Arc<UnassignService>,
    pub sync_services_folder: Arc<ServicesFolderSync>,
    pub regenerate_service: Arc<RegenerateService>,
    pub start_service: Arc<StartService>,
    pub stop_service: Arc<StopService>,
    pub runtime_config_manager: Arc<RuntimeConfigManager>,
    pub user_vars_db: Arc<dyn UserVarsDb>,
    pub services_repo: Arc<dyn ServicesRepository>,
    pub agents_repo: Arc<dyn AgentsRepository>,
    pub services_db: Arc<dyn ServicesDb>,
    // This can depend on the frontend
    pub get_config_path: fn() -> String,
    pub get_env_path: fn() -> String,
}
