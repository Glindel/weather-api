use crate::open_meteo::models::{Forecast, GeocodingResponse};
use crate::error::AppError;
use reqwest::{Client, RequestBuilder};

pub mod models;

pub async fn geocode(client: &Client, city: &String) -> Result<(f64, f64), AppError> {
    let response: GeocodingResponse = client
        .get(format!("https://geocoding-api.open-meteo.com/v1/search"))
        .query(&[("name", city.as_str()), ("count","1"), ("language","en"), ("format", "json")])
        .send()
        .await?
        .json()
        .await?;

    let results = response.results();
    let Some(geocode) = results.first() else {
        return Err(AppError::unknownCity);
    };

    Ok((geocode.latitude(), geocode.longitude()))
}

pub async fn current_weather(
    client: &Client,
    lat: f64,
    lon: f64,
) -> Result<Forecast, AppError> {
    let response: Forecast = client
        .get(format!("https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&hourly=temperature_2m"))
        .send()
        .await?
    .json()
    .await?;

    Ok(response)
}
