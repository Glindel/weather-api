
use serde::Deserialize;
use std::error::Error;
use std::fmt::Display;

#[derive(Deserialize)]
pub struct GeocodingResponse {
    #[serde(default)]
    results: Vec<Geocoding>,
    error: Option<bool>,
    reason: Option<String>
}

impl GeocodingResponse {
    pub fn results(&self) -> Vec<Geocoding> {
        self.results.clone()
    }
}

//GEOCODING
#[derive(Deserialize, Clone)]
pub struct Geocoding {
    id: i64,
    name: String,
    latitude: f64,
    longitude: f64,
    elevation: f64,
    feature_code: String,
    country_code: String,
    #[serde(default)]
    admin1_id: i64,
    #[serde(default)]
    admin2_id: i64,
    #[serde(default)]
    admin3_id: i64,
    #[serde(default)]
    admin4_id: i64,
    timezone: String,
    population: i64,
    #[serde(default)]
    postcodes: Vec<String>,
    country_id: i64,
    country: String,
    #[serde(default)]
    admin1: String,
    #[serde(default)]
    admin2: String,
    #[serde(default)]
    admin3: String,
    #[serde(default)]
    admin4: String,
}

impl Geocoding {
    pub fn latitude(&self) -> f64 {
        self.latitude
    }

    pub fn longitude(&self) -> f64 {
        self.longitude
    }
}

//FORCAST
#[derive(Deserialize, Debug, Clone)]
pub struct Forecast {
    latitude: f64,
    longitude: f64,
    elevation: f64,
    generationtime_ms: f64,
    utc_offset_seconds: i32,
    timezone: String,
    timezone_abbreviation: String,
    hourly: HourlyTemp,
    hourly_units: HourlyTempUnit,
}

#[derive(Deserialize, Debug, Clone)]
pub struct HourlyTemp {
    time: Vec<String>,
    temperature_2m: Vec<f64>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct HourlyTempUnit {
    temperature_2m: String,
}

#[derive(Deserialize, Debug)]
pub struct ServiceError {
    error: bool,
    reason: String,
}

impl Display for ServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Error: {}", self.reason)
    }
}

impl Error for ServiceError {}

impl ServiceError {
    pub fn new(reason: &str) -> ServiceError {
        ServiceError {
            error: true,
            reason: reason.to_string(),
        }
    }
}
