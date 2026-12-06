use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP request failed")]
    Http(#[source] reqwest::Error),

    #[error("Server answered with status code {0}")]
    Status(reqwest::StatusCode),

    #[error("Deserialization failed")]
    Json(#[source] reqwest::Error)
}