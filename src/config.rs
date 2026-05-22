use config::{Config, File};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize, Clone)]
pub struct Ipx800Config {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub api_key: String,
    pub relay_count: u8,
    pub poll_interval: u64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct MqttConfig {
    pub host: String,
    pub port: u16,
    pub client_id: String,
    pub username: String,
    pub password: String,
    pub base_topic: String,
    pub discovery_prefix: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub ipx800: Ipx800Config,
    pub mqtt: MqttConfig,
    #[serde(default)]
    pub relays: HashMap<String, String>,
    pub lights: HashMap<String, String>,
}

impl AppConfig {
    pub fn load() -> Result<Self, config::ConfigError> {
        let config = Config::builder()
            .add_source(File::with_name("config").required(false))
            .add_source(config::Environment::with_prefix("IPX800"))
            .build()?;

        config.try_deserialize()
    }

    /// Get the name for a relay, using custom name if configured or default
    pub fn get_relay_name(&self, relay_num: u8) -> String {
        self.relays
            .get(&relay_num.to_string())
            .cloned()
            .unwrap_or_else(|| "".to_string())
    }

    /// Get the name for a light, using custom name if configured or default
    pub fn get_light_name(&self, light_num: u8) -> String {
        self.lights
            .get(&light_num.to_string())
            .cloned()
            .unwrap_or_else(|| "".to_string())
    }
}
