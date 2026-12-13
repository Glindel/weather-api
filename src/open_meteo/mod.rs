use crate::open_meteo::models::{Forecast, Geocoding, GeocodingResponse, ServiceError};
use reqwest::Client;
use std::error::Error;

pub mod models;

pub async fn geocode(client: &Client, city: String) -> Result<(f64, f64), Box<dyn Error>> {
    let response: GeocodingResponse = client
        .get(format!("https://geocoding-api.open-meteo.com/v1/search?name={city}&count=1&language=en&format=json"))
        .send()
        .await?
        .json()
        .await?;

    let results = response.results();
    let Some(geocode) = results.first() else {
        return Err(Box::new(ServiceError::new("No geocoding response")));
    };

    Ok((geocode.latitude(), geocode.longitude()))
}

pub async fn current_weather(
    client: &Client,
    lat: f64,
    lon: f64,
) -> Result<Forecast, Box<dyn Error>> {
    let response: Forecast = client
        .get(format!("https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&hourly=temperature_2m"))
        .send()
        .await?
    .json()
    .await?;

    Ok(response)
}
