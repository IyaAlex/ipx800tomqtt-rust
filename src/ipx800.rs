use crate::config::Ipx800Config;
use crate::error::Ipx800Error;
use reqwest::Client;
use serde::Deserialize;
use tracing::{debug, info};

/// Response from IPX800 V4 API for relay states
#[derive(Debug, Deserialize)]
pub struct RelayResponse {
    #[serde(rename = "R1")]
    pub r1: Option<u8>,
    #[serde(rename = "R2")]
    pub r2: Option<u8>,
    #[serde(rename = "R3")]
    pub r3: Option<u8>,
    #[serde(rename = "R4")]
    pub r4: Option<u8>,
    #[serde(rename = "R5")]
    pub r5: Option<u8>,
    #[serde(rename = "R6")]
    pub r6: Option<u8>,
    #[serde(rename = "R7")]
    pub r7: Option<u8>,
    #[serde(rename = "R8")]
    pub r8: Option<u8>,
    #[serde(rename = "R9")]
    pub r9: Option<u8>,
    #[serde(rename = "R10")]
    pub r10: Option<u8>,
    #[serde(rename = "R11")]
    pub r11: Option<u8>,
    #[serde(rename = "R12")]
    pub r12: Option<u8>,
    #[serde(rename = "R13")]
    pub r13: Option<u8>,
    #[serde(rename = "R14")]
    pub r14: Option<u8>,
    #[serde(rename = "R15")]
    pub r15: Option<u8>,
    #[serde(rename = "R16")]
    pub r16: Option<u8>,
    #[serde(rename = "R17")]
    pub r17: Option<u8>,
    #[serde(rename = "R18")]
    pub r18: Option<u8>,
    #[serde(rename = "R19")]
    pub r19: Option<u8>,
    #[serde(rename = "R20")]
    pub r20: Option<u8>,
    #[serde(rename = "R21")]
    pub r21: Option<u8>,
    #[serde(rename = "R22")]
    pub r22: Option<u8>,
    #[serde(rename = "R23")]
    pub r23: Option<u8>,
    #[serde(rename = "R24")]
    pub r24: Option<u8>,
    #[serde(rename = "R25")]
    pub r25: Option<u8>,
    #[serde(rename = "R26")]
    pub r26: Option<u8>,
    #[serde(rename = "R27")]
    pub r27: Option<u8>,
    #[serde(rename = "R28")]
    pub r28: Option<u8>,
    #[serde(rename = "R29")]
    pub r29: Option<u8>,
    #[serde(rename = "R30")]
    pub r30: Option<u8>,
    #[serde(rename = "R31")]
    pub r31: Option<u8>,
    #[serde(rename = "R32")]
    pub r32: Option<u8>,
    #[serde(rename = "R33")]
    pub r33: Option<u8>,
    #[serde(rename = "R34")]
    pub r34: Option<u8>,
    #[serde(rename = "R35")]
    pub r35: Option<u8>,
    #[serde(rename = "R36")]
    pub r36: Option<u8>,
    #[serde(rename = "R37")]
    pub r37: Option<u8>,
    #[serde(rename = "R38")]
    pub r38: Option<u8>,
    #[serde(rename = "R39")]
    pub r39: Option<u8>,
    #[serde(rename = "R40")]
    pub r40: Option<u8>,
    #[serde(rename = "R41")]
    pub r41: Option<u8>,
    #[serde(rename = "R42")]
    pub r42: Option<u8>,
    #[serde(rename = "R43")]
    pub r43: Option<u8>,
    #[serde(rename = "R44")]
    pub r44: Option<u8>,
    #[serde(rename = "R45")]
    pub r45: Option<u8>,
    #[serde(rename = "R46")]
    pub r46: Option<u8>,
    #[serde(rename = "R47")]
    pub r47: Option<u8>,
    #[serde(rename = "R48")]
    pub r48: Option<u8>,
    #[serde(rename = "R49")]
    pub r49: Option<u8>,
    #[serde(rename = "R50")]
    pub r50: Option<u8>,
    #[serde(rename = "R51")]
    pub r51: Option<u8>,
    #[serde(rename = "R52")]
    pub r52: Option<u8>,
    #[serde(rename = "R53")]
    pub r53: Option<u8>,
    #[serde(rename = "R54")]
    pub r54: Option<u8>,
    #[serde(rename = "R55")]
    pub r55: Option<u8>,
    #[serde(rename = "R56")]
    pub r56: Option<u8>,
}

impl RelayResponse {
    /// Get relay state by index (1-56)
    pub fn get_relay(&self, num: u8) -> Option<bool> {
        let value = match num {
            1 => self.r1,
            2 => self.r2,
            3 => self.r3,
            4 => self.r4,
            5 => self.r5,
            6 => self.r6,
            7 => self.r7,
            8 => self.r8,
            9 => self.r9,
            10 => self.r10,
            11 => self.r11,
            12 => self.r12,
            13 => self.r13,
            14 => self.r14,
            15 => self.r15,
            16 => self.r16,
            17 => self.r17,
            18 => self.r18,
            19 => self.r19,
            20 => self.r20,
            21 => self.r21,
            22 => self.r22,
            23 => self.r23,
            24 => self.r24,
            25 => self.r25,
            26 => self.r26,
            27 => self.r27,
            28 => self.r28,
            29 => self.r29,
            30 => self.r30,
            31 => self.r31,
            32 => self.r32,
            33 => self.r33,
            34 => self.r34,
            35 => self.r35,
            36 => self.r36,
            37 => self.r37,
            38 => self.r38,
            39 => self.r39,
            40 => self.r40,
            41 => self.r41,
            42 => self.r42,
            43 => self.r43,
            44 => self.r44,
            45 => self.r45,
            46 => self.r46,
            47 => self.r47,
            48 => self.r48,
            49 => self.r49,
            50 => self.r50,
            51 => self.r51,
            52 => self.r52,
            53 => self.r53,
            54 => self.r54,
            55 => self.r55,
            56 => self.r56,
            _ => None,
        };
        value.map(|v| v == 1)
    }
}

/// Response from IPX800 V4 API for set/clear commands
#[allow(dead_code)]
#[derive(Debug, Deserialize)]
pub struct CommandResponse {
    #[serde(rename = "status")]
    pub status: Option<String>,
    #[serde(rename = "Success")]
    pub success: Option<String>,
}

pub struct Ipx800Client {
    client: Client,
    base_url: String,
    api_key: String,
}

impl Ipx800Client {
    pub fn new(config: &Ipx800Config) -> Self {
        let base_url = format!("http://{}:{}", config.host, config.port);
        Self {
            client: Client::new(),
            base_url,
            api_key: config.api_key.clone(),
        }
    }

    /// Build URL with optional API key
    fn build_url(&self, params: &str) -> String {
        if self.api_key.is_empty() {
            format!("{}/api/xdevices.json?{}", self.base_url, params)
        } else {
            format!(
                "{}/api/xdevices.json?key={}&{}",
                self.base_url, self.api_key, params
            )
        }
    }

    /// Get the state of all relays
    pub async fn get_relay_states(&self, count: u8) -> Result<Vec<bool>, Ipx800Error> {
        let url = self.build_url("Get=R");
        debug!("Fetching relay states from: {}", url);

        let response = self.client.get(&url).send().await?;
        let relay_response: RelayResponse = response.json().await?;

        let states: Vec<bool> = (1..=count)
            .map(|i| relay_response.get_relay(i).unwrap_or(false))
            .collect();

        debug!("Relay states: {:?}", states);
        Ok(states)
    }

    /// Set relay to ON
    pub async fn set_relay(&self, relay_num: u8) -> Result<(), Ipx800Error> {
        let param = format!("SetR={:02}", relay_num);
        let url = self.build_url(&param);
        info!("Setting relay {} ON: {}", relay_num, url);

        let response = self.client.get(&url).send().await?;
        let _: serde_json::Value = response.json().await?;

        Ok(())
    }

    /// Set relay to OFF
    pub async fn clear_relay(&self, relay_num: u8) -> Result<(), Ipx800Error> {
        let param = format!("ClearR={:02}", relay_num);
        let url = self.build_url(&param);
        info!("Setting relay {} OFF: {}", relay_num, url);

        let response = self.client.get(&url).send().await?;
        let _: serde_json::Value = response.json().await?;

        Ok(())
    }

    /// Get the current state of a single relay
    pub async fn get_relay_state(&self, relay_num: u8) -> Result<bool, Ipx800Error> {
        let url = self.build_url("Get=R");
        debug!("Fetching relay state for relay {} from: {}", relay_num, url);

        let response = self.client.get(&url).send().await?;
        let relay_response: RelayResponse = response.json().await?;

        let state = relay_response.get_relay(relay_num).unwrap_or(false);

        Ok(state)
    }
}
