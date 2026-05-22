use thiserror::Error;

#[derive(Error, Debug)]
pub enum Ipx800Error {
    #[error("HTTP request failed: {0}")]
    HttpError(#[from] reqwest::Error),

    #[error("Invalid response from IPX800: {0}")]
    InvalidResponse(String),

    #[error("MQTT error: {0}")]
    MqttError(String),

    #[error("Configuration error: {0}")]
    ConfigError(#[from] config::ConfigError),
}
