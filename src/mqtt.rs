use crate::config::AppConfig;
use crate::error::Ipx800Error;
use crate::ipx800::Ipx800Client;
use rumqttc::{AsyncClient, Event, MqttOptions, Packet, QoS};
use serde::Serialize;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tracing::{debug, error, info, warn};

/// Home Assistant MQTT Discovery configuration for a switch
#[derive(Debug, Serialize)]
struct HaDiscoveryConfig {
    name: String,
    unique_id: String,
    state_topic: String,
    command_topic: String,
    payload_on: String,
    payload_off: String,
    state_on: String,
    state_off: String,
    device: HaDevice,
    availability_topic: String,
    payload_available: String,
    payload_not_available: String,
}

#[derive(Debug, Serialize)]
struct HaDevice {
    identifiers: Vec<String>,
    name: String,
    model: String,
    manufacturer: String,
}

pub struct MqttHandler {
    client: AsyncClient,
    base_topic: String,
    relay_count: u8,
}

impl MqttHandler {
    pub async fn new(
        config: &AppConfig,
        ipx800: Arc<Ipx800Client>,
        relay_states: Arc<RwLock<Vec<bool>>>,
    ) -> Result<Self, Ipx800Error> {
        let mut mqtt_options =
            MqttOptions::new(&config.mqtt.client_id, &config.mqtt.host, config.mqtt.port);

        mqtt_options.set_keep_alive(Duration::from_secs(30));

        if !config.mqtt.username.is_empty() {
            mqtt_options.set_credentials(&config.mqtt.username, &config.mqtt.password);
        }

        // Set Last Will and Testament for availability
        let availability_topic = format!("{}/status", config.mqtt.base_topic);
        mqtt_options.set_last_will(rumqttc::LastWill::new(
            &availability_topic,
            "offline".as_bytes().to_vec(),
            QoS::AtLeastOnce,
            true,
        ));

        let (client, mut eventloop) = AsyncClient::new(mqtt_options, 100);

        let base_topic = config.mqtt.base_topic.clone();
        let relay_count = config.ipx800.relay_count;

        // Clone for the event handler task
        let client_clone = client.clone();
        let base_topic_clone = base_topic.clone();

        // Spawn task to handle incoming MQTT messages
        tokio::spawn(async move {
            loop {
                match eventloop.poll().await {
                    Ok(Event::Incoming(Packet::Publish(publish))) => {
                        let topic = publish.topic.clone();
                        let payload = String::from_utf8_lossy(&publish.payload).to_string();
                        debug!("Received MQTT message: {} = {}", topic, payload);

                        // Parse command topic: {base_topic}/relay/{num}/set
                        if let Some(relay_num) = parse_command_topic(&topic, &base_topic_clone) {
                            let command = payload.to_uppercase();

                            match command.as_str() {
                                "ON" => {
                                    info!("Command: Turn ON relay {}", relay_num);
                                    if let Err(e) = ipx800.set_relay(relay_num).await {
                                        error!("Failed to set relay {}: {}", relay_num, e);
                                    } else {
                                        // Check actual relay state from device
                                        let actual_state = match ipx800
                                            .get_relay_state(relay_num)
                                            .await
                                        {
                                            Ok(s) => s,
                                            Err(e) => {
                                                error!(
                                                    "Failed to read relay {} state after ON: {}",
                                                    relay_num, e
                                                );
                                                continue;
                                            }
                                        };

                                        // Update local state and publish
                                        let mut states = relay_states.write().await;
                                        if let Some(state) =
                                            states.get_mut((relay_num - 1) as usize)
                                        {
                                            *state = actual_state;
                                        }
                                        drop(states);

                                        let state_payload = if actual_state { "ON" } else { "OFF" };
                                        let state_topic = format!(
                                            "{}/relay/{}/state",
                                            base_topic_clone, relay_num
                                        );
                                        if let Err(e) = client_clone
                                            .publish(
                                                &state_topic,
                                                QoS::AtLeastOnce,
                                                true,
                                                state_payload,
                                            )
                                            .await
                                        {
                                            error!("Failed to publish state: {}", e);
                                        }
                                    }
                                }
                                "OFF" => {
                                    info!("Command: Turn OFF relay {}", relay_num);
                                    if let Err(e) = ipx800.clear_relay(relay_num).await {
                                        error!("Failed to clear relay {}: {}", relay_num, e);
                                    } else {
                                        // Check actual relay state from device
                                        let actual_state = match ipx800
                                            .get_relay_state(relay_num)
                                            .await
                                        {
                                            Ok(s) => s,
                                            Err(e) => {
                                                error!(
                                                    "Failed to read relay {} state after OFF: {}",
                                                    relay_num, e
                                                );
                                                continue;
                                            }
                                        };

                                        // Update local state and publish
                                        let mut states = relay_states.write().await;
                                        if let Some(state) =
                                            states.get_mut((relay_num - 1) as usize)
                                        {
                                            *state = actual_state;
                                        }
                                        drop(states);

                                        let state_payload = if actual_state { "ON" } else { "OFF" };
                                        let state_topic = format!(
                                            "{}/relay/{}/state",
                                            base_topic_clone, relay_num
                                        );
                                        if let Err(e) = client_clone
                                            .publish(
                                                &state_topic,
                                                QoS::AtLeastOnce,
                                                true,
                                                state_payload,
                                            )
                                            .await
                                        {
                                            error!("Failed to publish state: {}", e);
                                        }
                                    }
                                }
                                _ => {
                                    warn!("Unknown command: {}", command);
                                }
                            }
                        }
                    }
                    Ok(Event::Incoming(Packet::ConnAck(_))) => {
                        info!("Connected to MQTT broker");

                        // Publish online status
                        let availability_topic = format!("{}/status", base_topic_clone);
                        if let Err(e) = client_clone
                            .publish(&availability_topic, QoS::AtLeastOnce, true, "online")
                            .await
                        {
                            error!("Failed to publish online status: {}", e);
                        }

                        // Subscribe to command topics
                        let command_topic = format!("{}/relay/+/set", base_topic_clone);
                        if let Err(e) = client_clone
                            .subscribe(&command_topic, QoS::AtLeastOnce)
                            .await
                        {
                            error!("Failed to subscribe to command topic: {}", e);
                        } else {
                            info!("Subscribed to: {}", command_topic);
                        }
                    }
                    Ok(_) => {}
                    Err(e) => {
                        error!("MQTT error: {}", e);
                        tokio::time::sleep(Duration::from_secs(5)).await;
                    }
                }
            }
        });

        Ok(Self {
            client,
            base_topic,
            relay_count,
        })
    }

    /// Publish Home Assistant auto-discovery configuration for all relays
    pub async fn publish_discovery(&self, config: &AppConfig) -> Result<(), Ipx800Error> {
        for i in 1..=self.relay_count {
            let relay_name = config.get_relay_name(i);
            let is_relay = !relay_name.is_empty();
            let light_name = if !is_relay {
                config.get_light_name(i)
            } else {
                "".to_string()
            };

            // If is a relay
            let unique_id = if is_relay {
                format!("ipx800_v4_relay_{}_{}", self.base_topic, i)
            } else {
                format!("ipx800_v4_light_{}_{}", self.base_topic, i)
            };

            let discovery_config = HaDiscoveryConfig {
                name: if is_relay {
                    relay_name.to_string()
                } else {
                    light_name.to_string()
                },
                unique_id: unique_id.clone(),
                state_topic: format!("{}/relay/{}/state", self.base_topic, i),
                command_topic: format!("{}/relay/{}/set", self.base_topic, i),
                payload_on: "ON".to_string(),
                payload_off: "OFF".to_string(),
                state_on: "ON".to_string(),
                state_off: "OFF".to_string(),
                device: HaDevice {
                    identifiers: vec![format!("ipx800_v4_{}", self.base_topic)],
                    name: config.ipx800.name.clone(),
                    model: "IPX800 V4".to_string(),
                    manufacturer: "GCE Electronics".to_string(),
                },
                availability_topic: format!("{}/status", self.base_topic),
                payload_available: "online".to_string(),
                payload_not_available: "offline".to_string(),
            };

            let discovery_topic = format!(
                "{}/{}/{}/config",
                config.mqtt.discovery_prefix,
                if is_relay { "switch" } else { "light" },
                unique_id
            );

            let payload = serde_json::to_string(&discovery_config)
                .map_err(|e| Ipx800Error::InvalidResponse(e.to_string()))?;

            debug!(
                "Publishing discovery for {} {}: {}",
                if is_relay { "switch" } else { "light" },
                i,
                discovery_topic
            );

            self.client
                .publish(&discovery_topic, QoS::AtLeastOnce, true, payload)
                .await
                .map_err(|e| Ipx800Error::MqttError(e.to_string()))?;
        }

        Ok(())
    }

    /// Publish current relay states to MQTT
    pub async fn publish_states(&self, states: &[bool]) -> Result<(), Ipx800Error> {
        for (i, state) in states.iter().enumerate() {
            let relay_num = i + 1;
            let state_topic = format!("{}/relay/{}/state", self.base_topic, relay_num);
            let payload = if *state { "ON" } else { "OFF" };

            self.client
                .publish(&state_topic, QoS::AtLeastOnce, true, payload)
                .await
                .map_err(|e| Ipx800Error::MqttError(e.to_string()))?;
        }

        Ok(())
    }
}

/// Parse command topic to extract relay number
/// Expected format: {base_topic}/relay/{num}/set
fn parse_command_topic(topic: &str, base_topic: &str) -> Option<u8> {
    let prefix = format!("{}/relay/", base_topic);
    let suffix = "/set";

    if topic.starts_with(&prefix) && topic.ends_with(suffix) {
        let num_str = &topic[prefix.len()..topic.len() - suffix.len()];
        num_str.parse().ok()
    } else {
        None
    }
}
