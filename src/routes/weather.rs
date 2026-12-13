use crate::state::AppState;
use crate::open_meteo;
use crate::error::AppError;
use axum::extract::{Path, State};
use axum::response::IntoResponse;
use axum::{Router, routing::get};

pub fn weather_router() -> Router<AppState> {
    Router::new().route("/weather/{city}", get(weather_handler))
}

async fn weather_handler(Path(city): Path<String>, State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let client = state.client();
    let coordinate = open_meteo::geocode(&client, city).await?;

    match open_meteo::current_weather(&client, coordinate.0, coordinate.1)
    .await {
        Ok(meteo) => { Ok(format!("{meteo:?}")) },
        Err(e) => { Err(e) }
    }
}
