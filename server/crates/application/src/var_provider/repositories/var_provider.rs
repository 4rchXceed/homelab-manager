use std::collections::HashMap;

use async_trait::async_trait;
use config::service::config_file::generator::config::VariableArguments;
use domain::user_vars::dependency_types::DependencyType;

use crate::var_provider::context::VarProviderContext;

#[async_trait]
pub trait VarProvider: Send + Sync {
    fn get_name(&self) -> String;

    async fn process(
        &self,
        args: VariableArguments,
        service_id: String,
        context: VarProviderContext,
    ) -> Result<String, String>;

    async fn get_dependant_services(
        &self,
        service_id: String,
    ) -> Result<HashMap<DependencyType, String>, String>;
}
