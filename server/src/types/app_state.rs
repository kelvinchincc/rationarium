// __LICENSE__

use crate::types::db_pool::DbPool;

#[derive(Debug, Clone)]
#[allow(unused)]
pub struct AppState {
    pub db_pool: DbPool,
}

impl AppState {
    pub fn new(db_pool: DbPool) -> Self {
        Self { db_pool }
    }
}
