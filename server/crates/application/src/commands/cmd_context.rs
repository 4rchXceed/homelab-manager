use std::sync::Arc;

use crate::interactions::repositories::user_context::UserContext;

pub struct CmdContext {
    pub user_context: Arc<dyn UserContext>,
}
