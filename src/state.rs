use std::time::Duration;

use reqwest::Client;
use moka::future::Cache;
use crate::open_meteo::models::Forecast;


const TTL_TIMESTAMP: u64 = 12 * 3600;

#[derive(Clone)]
pub struct AppState {
    client: Client,
    cache: Cache<String, Forecast>
}

impl AppState {
    pub fn new() -> AppState {
        AppState {
            client: Client::new(),
            cache: Cache::builder().time_to_live(Duration::from_secs(TTL_TIMESTAMP)).build()
        }
    }

    pub fn client(&self) -> Client {
        self.client.clone()
    }

    pub fn cache(&self) -> Cache<String, Forecast> {
        self.cache.clone()
    }
}
