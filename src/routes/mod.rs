use crate::routes::{health::health_router, weather::weather_router};
use crate::state::AppState;
use axum::Router;

pub mod health;
pub mod weather;

pub fn router(state: AppState) -> Router {
    Router::merge(health_router(), weather_router()).with_state(state)
}
