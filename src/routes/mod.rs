use crate::routes::{health::health_router, weather::weather_router};
use crate::state::AppState;
use axum::Router;
use tower_governor::GovernorLayer;
use std::sync::Arc;
use tower_governor::governor::GovernorConfigBuilder;
use tower_governor::key_extractor::GlobalKeyExtractor;

pub mod health;
pub mod weather;

pub fn router(state: AppState) -> Router {
    let config = GovernorConfigBuilder::default()
    .per_second(2)
    .burst_size(5)
    .key_extractor(GlobalKeyExtractor)
    .finish()
    .unwrap();


    let arc = Arc::new(config);

    Router::merge(health_router(), weather_router())
    .layer(GovernorLayer::new(arc))
    .with_state(state)
}
