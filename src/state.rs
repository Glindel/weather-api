use reqwest::Client;

#[derive(Clone)]
pub struct AppState {
    client: Client,
}

impl AppState {
    pub fn new() -> AppState {
        AppState {
            client: Client::new(),
        }
    }

    pub fn client(&self) -> Client {
        self.client.clone()
    }
}
