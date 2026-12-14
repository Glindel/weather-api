use crate::error::AppError;
use crate::open_meteo;
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::{Router, routing::get};

pub fn weather_router() -> Router<AppState> {
    Router::new().route("/weather/{city}", get(weather_handler))
}

async fn weather_handler(
    Path(city): Path<String>,
    State(state): State<AppState>,
) -> Result<String, AppError> {

    let key = city.trim().to_lowercase();
    let cache = state.cache();

    let Some(weather) = cache.get(&key).await else {
        return fetch_weather(&state, &city).await;
    };

    Ok(format!("{weather:?}"))
}

async fn fetch_weather(
    state: &AppState,
    city: &String
) -> Result<String, AppError> {

    let client = state.client();
    let cache = state.cache();
    let coordinate = open_meteo::geocode(&client, &city).await?;
    let key = city.trim().to_lowercase();

    match open_meteo::current_weather(&client, coordinate.0, coordinate.1).await {
        Ok(meteo) => { 
            cache.insert(key, meteo.clone()).await;
            return Ok(format!("{meteo:?}"))
         },
        Err(e) => return Err(e),
    }
}
