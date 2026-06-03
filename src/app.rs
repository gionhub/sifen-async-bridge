use axum::Router;
use sqlx::PgPool;

use crate::{api::routes::api_routes, config::AppConfig};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: AppConfig,
}

impl AppState {
    pub fn new(pool: PgPool, config: AppConfig) -> Self {
        Self { pool, config }
    }
}

pub fn build_router(state: AppState) -> Router {
    api_routes().with_state(state)
}
