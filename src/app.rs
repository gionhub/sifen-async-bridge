use axum::Router;
use sqlx::PgPool;

use crate::{
    api::routes::api_routes, config::AppConfig, infrastructure::queue::pgmq_queue::PgmqQueue,
};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: AppConfig,
    pub queue: PgmqQueue,
}

impl AppState {
    pub fn new(pool: PgPool, config: AppConfig) -> Self {
        let queue = PgmqQueue::new(config.sifen_queue_name.clone());

        Self {
            pool,
            config,
            queue,
        }
    }
}

pub fn build_router(state: AppState) -> Router {
    api_routes().with_state(state)
}
