use crate::config::{AppConfig, Ipx800Config, MqttConfig};
use crate::ipx800::RelayResponse;
use crate::mqtt::parse_command_topic;
use serde_json::json;

// ---------------------------------------------------------------------------
// RelayResponse::get_relay tests
// ---------------------------------------------------------------------------

#[test]
fn test_get_relay_on() {
    let resp = RelayResponse {
        r1: Some(1),
        r2: None,
        r3: None,
        r4: None,
        r5: None,
        r6: None,
        r7: None,
        r8: None,
        r9: None,
        r10: None,
        r11: None,
        r12: None,
        r13: None,
        r14: None,
        r15: None,
        r16: None,
        r17: None,
        r18: None,
        r19: None,
        r20: None,
        r21: None,
        r22: None,
        r23: None,
        r24: None,
        r25: None,
        r26: None,
        r27: None,
        r28: None,
        r29: None,
        r30: None,
        r31: None,
        r32: None,
        r33: None,
        r34: None,
        r35: None,
        r36: None,
        r37: None,
        r38: None,
        r39: None,
        r40: None,
        r41: None,
        r42: None,
        r43: None,
        r44: None,
        r45: None,
        r46: None,
        r47: None,
        r48: None,
        r49: None,
        r50: None,
        r51: None,
        r52: None,
        r53: None,
        r54: None,
        r55: None,
        r56: None,
    };

    assert_eq!(resp.get_relay(1), Some(true));
    assert_eq!(resp.get_relay(2), None);
}

#[test]
fn test_get_relay_off() {
    let resp = RelayResponse {
        r1: Some(0),
        r2: Some(0),
        r3: Some(0),
        r4: None,
        r5: None,
        r6: None,
        r7: None,
        r8: None,
        r9: None,
        r10: None,
        r11: None,
        r12: None,
        r13: None,
        r14: None,
        r15: None,
        r16: None,
        r17: None,
        r18: None,
        r19: None,
        r20: None,
        r21: None,
        r22: None,
        r23: None,
        r24: None,
        r25: None,
        r26: None,
        r27: None,
        r28: None,
        r29: None,
        r30: None,
        r31: None,
        r32: None,
        r33: None,
        r34: None,
        r35: None,
        r36: None,
        r37: None,
        r38: None,
        r39: None,
        r40: None,
        r41: None,
        r42: None,
        r43: None,
        r44: None,
        r45: None,
        r46: None,
        r47: None,
        r48: None,
        r49: None,
        r50: None,
        r51: None,
        r52: None,
        r53: None,
        r54: None,
        r55: None,
        r56: None,
    };

    assert_eq!(resp.get_relay(1), Some(false));
    assert_eq!(resp.get_relay(2), Some(false));
    assert_eq!(resp.get_relay(3), Some(false));
    assert_eq!(resp.get_relay(4), None);
}

#[test]
fn test_get_relay_all_boundaries() {
    let mut resp = RelayResponse {
        r1: None,
        r2: None,
        r3: None,
        r4: None,
        r5: None,
        r6: None,
        r7: None,
        r8: None,
        r9: None,
        r10: None,
        r11: None,
        r12: None,
        r13: None,
        r14: None,
        r15: None,
        r16: None,
        r17: None,
        r18: None,
        r19: None,
        r20: None,
        r21: None,
        r22: None,
        r23: None,
        r24: None,
        r25: None,
        r26: None,
        r27: None,
        r28: None,
        r29: None,
        r30: None,
        r31: None,
        r32: None,
        r33: None,
        r34: None,
        r35: None,
        r36: None,
        r37: None,
        r38: None,
        r39: None,
        r40: None,
        r41: None,
        r42: None,
        r43: None,
        r44: None,
        r45: None,
        r46: None,
        r47: None,
        r48: None,
        r49: None,
        r50: None,
        r51: None,
        r52: None,
        r53: None,
        r54: None,
        r55: None,
        r56: None,
    };

    // Set every relay to 1
    resp.r1 = Some(1);
    resp.r2 = Some(1);
    resp.r3 = Some(1);
    resp.r4 = Some(1);
    resp.r5 = Some(1);
    resp.r6 = Some(1);
    resp.r7 = Some(1);
    resp.r8 = Some(1);
    resp.r9 = Some(1);
    resp.r10 = Some(1);
    resp.r11 = Some(1);
    resp.r12 = Some(1);
    resp.r13 = Some(1);
    resp.r14 = Some(1);
    resp.r15 = Some(1);
    resp.r16 = Some(1);
    resp.r17 = Some(1);
    resp.r18 = Some(1);
    resp.r19 = Some(1);
    resp.r20 = Some(1);
    resp.r21 = Some(1);
    resp.r22 = Some(1);
    resp.r23 = Some(1);
    resp.r24 = Some(1);
    resp.r25 = Some(1);
    resp.r26 = Some(1);
    resp.r27 = Some(1);
    resp.r28 = Some(1);
    resp.r29 = Some(1);
    resp.r30 = Some(1);
    resp.r31 = Some(1);
    resp.r32 = Some(1);
    resp.r33 = Some(1);
    resp.r34 = Some(1);
    resp.r35 = Some(1);
    resp.r36 = Some(1);
    resp.r37 = Some(1);
    resp.r38 = Some(1);
    resp.r39 = Some(1);
    resp.r40 = Some(1);
    resp.r41 = Some(1);
    resp.r42 = Some(1);
    resp.r43 = Some(1);
    resp.r44 = Some(1);
    resp.r45 = Some(1);
    resp.r46 = Some(1);
    resp.r47 = Some(1);
    resp.r48 = Some(1);
    resp.r49 = Some(1);
    resp.r50 = Some(1);
    resp.r51 = Some(1);
    resp.r52 = Some(1);
    resp.r53 = Some(1);
    resp.r54 = Some(1);
    resp.r55 = Some(1);
    resp.r56 = Some(1);

    for i in 1..=56 {
        assert_eq!(resp.get_relay(i), Some(true), "relay {i} should be true");
    }
}

#[test]
fn test_get_relay_out_of_range() {
    let resp = RelayResponse {
        r1: Some(1),
        r2: None,
        r3: None,
        r4: None,
        r5: None,
        r6: None,
        r7: None,
        r8: None,
        r9: None,
        r10: None,
        r11: None,
        r12: None,
        r13: None,
        r14: None,
        r15: None,
        r16: None,
        r17: None,
        r18: None,
        r19: None,
        r20: None,
        r21: None,
        r22: None,
        r23: None,
        r24: None,
        r25: None,
        r26: None,
        r27: None,
        r28: None,
        r29: None,
        r30: None,
        r31: None,
        r32: None,
        r33: None,
        r34: None,
        r35: None,
        r36: None,
        r37: None,
        r38: None,
        r39: None,
        r40: None,
        r41: None,
        r42: None,
        r43: None,
        r44: None,
        r45: None,
        r46: None,
        r47: None,
        r48: None,
        r49: None,
        r50: None,
        r51: None,
        r52: None,
        r53: None,
        r54: None,
        r55: None,
        r56: None,
    };

    assert_eq!(resp.get_relay(0), None);
    assert_eq!(resp.get_relay(57), None);
    assert_eq!(resp.get_relay(100), None);
}

// ---------------------------------------------------------------------------
// RelayResponse deserialization tests
// ---------------------------------------------------------------------------

#[test]
fn test_deserialize_relay_response() {
    let json = json!({
        "R1": 1,
        "R2": 0,
        "R3": 1,
        "R4": 0,
        "R5": 1,
        "R6": 0,
        "R7": 1,
        "R8": 0
    });

    let resp: RelayResponse = serde_json::from_value(json).unwrap();

    assert_eq!(resp.get_relay(1), Some(true));
    assert_eq!(resp.get_relay(2), Some(false));
    assert_eq!(resp.get_relay(3), Some(true));
    assert_eq!(resp.get_relay(4), Some(false));
    assert_eq!(resp.get_relay(5), Some(true));
    assert_eq!(resp.get_relay(6), Some(false));
    assert_eq!(resp.get_relay(7), Some(true));
    assert_eq!(resp.get_relay(8), Some(false));
}

#[test]
fn test_deserialize_relay_response_empty() {
    let json = json!({});
    let resp: RelayResponse = serde_json::from_value(json).unwrap();

    for i in 1..=56 {
        assert_eq!(
            resp.get_relay(i),
            None,
            "relay {i} should be None for empty response"
        );
    }
}

// ---------------------------------------------------------------------------
// parse_command_topic tests
// ---------------------------------------------------------------------------

#[test]
fn test_parse_command_topic_valid() {
    let base = "ipx800";

    assert_eq!(parse_command_topic("ipx800/relay/1/set", base), Some(1));
    assert_eq!(parse_command_topic("ipx800/relay/2/set", base), Some(2));
    assert_eq!(parse_command_topic("ipx800/relay/8/set", base), Some(8));
    assert_eq!(parse_command_topic("ipx800/relay/56/set", base), Some(56));
}

#[test]
fn test_parse_command_topic_invalid() {
    let base = "ipx800";

    // Wrong prefix
    assert_eq!(parse_command_topic("other/relay/1/set", base), None);

    // Wrong suffix
    assert_eq!(parse_command_topic("ipx800/relay/1/get", base), None);

    // Missing relay number
    assert_eq!(parse_command_topic("ipx800/relay//set", base), None);

    // Non-numeric relay number
    assert_eq!(parse_command_topic("ipx800/relay/abc/set", base), None);

    // Wrong base topic
    assert_eq!(parse_command_topic("other/relay/1/set", "ipx800"), None);

    // Completely wrong topic
    assert_eq!(parse_command_topic("random/topic", "ipx800"), None);

    // Relay 0 is technically parseable but the code allows it (it would be
    // filtered out later when indexing).  For our purposes it *is* parseable.
    assert_eq!(parse_command_topic("ipx800/relay/0/set", base), Some(0));
}

// ---------------------------------------------------------------------------
// AppConfig name resolution tests
// ---------------------------------------------------------------------------

fn test_app_config() -> AppConfig {
    AppConfig {
        ipx800: Ipx800Config {
            name: "Test IPX800".to_string(),
            host: "192.168.1.100".to_string(),
            port: 80,
            api_key: "testkey".to_string(),
            relay_count: 8,
            poll_interval: 5,
        },
        mqtt: MqttConfig {
            host: "192.168.1.50".to_string(),
            port: 1883,
            client_id: "test-client".to_string(),
            username: "".to_string(),
            password: "".to_string(),
            base_topic: "ipx800".to_string(),
            discovery_prefix: "homeassistant".to_string(),
        },
        relays: std::collections::HashMap::new(),
        lights: std::collections::HashMap::new(),
    }
}

#[test]
fn test_get_relay_name_custom() {
    let mut config = test_app_config();
    config
        .relays
        .insert("1".to_string(), "Garage Door".to_string());
    config.relays.insert("2".to_string(), "Gate".to_string());

    assert_eq!(config.get_relay_name(1), "Garage Door");
    assert_eq!(config.get_relay_name(2), "Gate");
    assert_eq!(config.get_relay_name(3), ""); // no custom name
}

#[test]
fn test_get_relay_name_empty() {
    let config = test_app_config();

    for i in 1..=8 {
        assert_eq!(config.get_relay_name(i), "");
    }
}

#[test]
fn test_get_light_name_custom() {
    let mut config = test_app_config();
    config
        .lights
        .insert("1".to_string(), "Porch Light".to_string());
    config
        .lights
        .insert("3".to_string(), "Driveway Light".to_string());

    assert_eq!(config.get_light_name(1), "Porch Light");
    assert_eq!(config.get_light_name(3), "Driveway Light");
    assert_eq!(config.get_light_name(2), ""); // no custom name
}

#[test]
fn test_get_light_name_empty() {
    let config = test_app_config();

    for i in 1..=8 {
        assert_eq!(config.get_light_name(i), "");
    }
}
