use crate::state::AppState;
use crate::open_meteo;
use axum::extract::{Path, State};
use axum::{Router, routing::get};

pub fn weather_router() -> Router<AppState> {
    Router::new().route("/weather/{city}", get(weather_handler))
}

async fn weather_handler(Path(city): Path<String>, State(state): State<AppState>) -> String {
    let client = state.client();
    let coordinate = match open_meteo::geocode(&client, city).await {
        Ok(coordinate) => { coordinate },
        Err(e) => { return format!("An error occured: {e}") }
    };

    match open_meteo::current_weather(&client, coordinate.0, coordinate.1)
    .await {
        Ok(meteo) => { format!("{meteo:?}") },
        Err(e) => { format!("An error occured: {e}") }
    }
}
