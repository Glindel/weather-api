use crate::state::AppState;
use axum::extract::Path;
use axum::{Router, routing::get};

pub fn weather_router() -> Router<AppState> {
    Router::new().route("/weather/{city}", get(weather_handler))
}

async fn weather_handler(Path(city): Path<String>) -> String {
    format!("{city} weather unavailable")
}
