mod config;
mod error;
mod ipx800;
mod mqtt;

#[cfg(test)]
mod tests;

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{error, info};

use crate::config::AppConfig;
use crate::ipx800::Ipx800Client;
use crate::mqtt::MqttHandler;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("ipx800_mqtt=info".parse().unwrap()),
        )
        .init();

    info!("Starting IPX800 V4 to Home Assistant MQTT bridge");

    // Load configuration
    let config = AppConfig::load()?;
    info!(
        "Loaded configuration: IPX800 at {}:{}, MQTT at {}:{}",
        config.ipx800.host, config.ipx800.port, config.mqtt.host, config.mqtt.port
    );

    // Create IPX800 client
    let ipx800 = Arc::new(Ipx800Client::new(&config.ipx800));

    // Create relay states storage
    let relay_states: Arc<RwLock<Vec<bool>>> =
        Arc::new(RwLock::new(vec![false; config.ipx800.relay_count as usize]));

    // Create MQTT handler
    let mqtt_handler = MqttHandler::new(&config, ipx800.clone(), relay_states.clone()).await?;

    // Publish Home Assistant discovery messages
    mqtt_handler.publish_discovery(&config).await?;
    info!("Published Home Assistant auto-discovery configuration");

    // Initial state fetch
    match ipx800.get_relay_states(config.ipx800.relay_count).await {
        Ok(states) => {
            let mut relay_states_lock = relay_states.write().await;
            *relay_states_lock = states.clone();
            drop(relay_states_lock);
            mqtt_handler.publish_states(&states).await?;
            info!("Published initial relay states");
        }
        Err(e) => {
            error!("Failed to fetch initial relay states: {}", e);
        }
    }

    // Start polling loop
    let poll_interval = std::time::Duration::from_secs(config.ipx800.poll_interval);
    let relay_count = config.ipx800.relay_count;

    info!(
        "Starting polling loop with {}s interval for {} relays",
        config.ipx800.poll_interval, relay_count
    );

    loop {
        tokio::time::sleep(poll_interval).await;

        match ipx800.get_relay_states(relay_count).await {
            Ok(new_states) => {
                let mut states_lock = relay_states.write().await;
                let old_states = states_lock.clone();

                // Check for changes and publish
                let mut changed = false;
                for (i, (old, new)) in old_states.iter().zip(new_states.iter()).enumerate() {
                    if old != new {
                        info!("Relay {} changed from {} to {}", i + 1, old, new);
                        changed = true;
                    }
                }

                if changed {
                    *states_lock = new_states.clone();
                    drop(states_lock);
                    if let Err(e) = mqtt_handler.publish_states(&new_states).await {
                        error!("Failed to publish states: {}", e);
                    }
                }
            }
            Err(e) => {
                error!("Failed to poll relay states: {}", e);
            }
        }
    }
}
