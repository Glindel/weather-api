use axum::response::IntoResponse;
use axum::http::StatusCode;
use std::error::Error;
use std::fmt::Display;

#[derive(Debug)]
pub enum AppError {
    unknownCity,
    tiersAPIDown
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        match self {
            AppError::unknownCity => { (StatusCode::NOT_FOUND, "This city doesn't exit !").into_response() }, 
            AppError::tiersAPIDown => { (StatusCode::BAD_GATEWAY, "The server return an error").into_response() }
        }
    }
}

impl Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::unknownCity => {  write!(f, "Error: This city doesn't exist ",) }
            AppError::tiersAPIDown => {  write!(f, "Error: The server return an unknown error",) }
        }
       
    }
}

impl Error for AppError {}

impl From<reqwest::Error> for AppError {
    fn from(_value: reqwest::Error) -> Self {
        AppError::tiersAPIDown
    }
}