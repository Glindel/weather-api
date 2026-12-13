use crate::routes::router;
use crate::state::AppState;
use tokio::net::TcpListener;

pub mod open_meteo;
pub mod routes;
pub mod state;
pub mod error;

#[tokio::main]
async fn main() {
    let state = AppState::new();
    let app = router(state);

    let Ok(listener) = TcpListener::bind("0.0.0.0:3000").await else {
        println!("Listener binding failed");
        return;
    };

    if let Err(e) = axum::serve(listener, app).await {
        println!("Failed to run server {e}")
    }
}
