# IPX800 V4 to Home Assistant MQTT Bridge

A Rust application that bridges an IPX800 V4 device to Home Assistant via MQTT, enabling control and monitoring of relays and lights.

## Credits

- **Created by**: Claude
- **Maintained by**: Qwen 3.6-35b-a3b
- **Fully vibecoded**

## Features

- **Regular Status Updates**: Polls the IPX800 V4 at configurable intervals to get relay states
- **Home Assistant Auto-Discovery**: Automatically registers relays as switches and lights as light entities in Home Assistant
- **Bidirectional Control**: Control relays from Home Assistant and receive state updates
- **Device Availability**: Publishes online/offline status via MQTT Last Will and Testament
- **Relay & Light Support**: Supports up to 56 relays (IPX800 V4 + extensions) with configurable relay or light entity types
- **Custom Names**: Assign custom names to relays and lights via configuration
- **Configurable**: Full configuration via `config.toml` or environment variables

## Requirements

- Rust 1.70 or later
- IPX800 V4 device with network access
- MQTT broker (e.g., Mosquitto)
- Home Assistant with MQTT integration

## Configuration

Copy `config.toml.example` to `config.toml` and edit it according to your setup:

```toml
# IPX800 V4 Configuration
[ipx800]
name = "IPX800V4 Kitchen"    # Device name shown in Home Assistant
host = "192.168.1.100"       # IP address or hostname of your IPX800 V4
port = 80                    # HTTP port (default: 80)
api_key = ""                 # API key if configured on IPX800
relay_count = 8              # Number of relays to monitor (1-56)
poll_interval = 5            # Polling interval in seconds

# MQTT Configuration
[mqtt]
host = "192.168.1.50"        # MQTT broker IP
port = 1883                  # MQTT broker port
client_id = "ipx800_bridge"  # MQTT client ID
username = ""                # MQTT username (optional)
password = ""                # MQTT password (optional)
base_topic = "ipx800"        # Base topic for MQTT messages
discovery_prefix = "homeassistant"  # Home Assistant discovery prefix

# Custom relay names (optional, leave empty to use default "Relay X")
[relays]
1 = "Living Room Light"
2 = "Kitchen Light"
3 = "Garage Door"

# Custom light names (optional, leave empty to use default "Light X")
[lights]
4 = "Porch Light"
5 = "Garden Light"
```

> **Note**: Configure each relay in either `[relays]` or `[lights]`. If a relay number appears in `[relays]`, it will be registered as a **switch** entity in Home Assistant. If it appears in `[lights]`, it will be registered as a **light** entity. Unconfigured relays default to "Relay X" (switch) or "Light X" (light).

## Building

```bash
cargo build --release
```

## Running

```bash
# Run with config.toml in current directory
cargo run --release

# Or run the binary directly
./target/release/ipx800-mqtt
```

### Environment Variables

Configuration values can be overridden via environment variables with the `IPX800_` prefix:

```bash
export IPX800_IPX800__HOST=192.168.1.100
export IPX800_MQTT__HOST=192.168.1.50
export IPX800_IPX800__RELAY_COUNT=16
```

### Logging

Control logging verbosity with the `RUST_LOG` environment variable:

```bash
RUST_LOG=debug cargo run   # Enable debug logging
RUST_LOG=info cargo run    # Normal logging (default)
RUST_LOG=warn cargo run    # Warnings and errors only
```

## MQTT Topics

### State Topics (Published by the bridge)

| Topic | Description |
|---|---|
| `ipx800/relay/{num}/state` | Current state of relay (``ON`` or ``OFF``) |
| `ipx800/status` | Bridge availability (``online`` or ``offline``) |

### Command Topics (Subscribe to control relays)

| Topic | Payload | Description |
|---|---|---|
| `ipx800/relay/{num}/set` | ``ON`` or ``OFF`` | Control relay {num} |

## Home Assistant Integration

The bridge automatically publishes [MQTT Discovery](https://www.home-assistant.io/integrations/mqtt/#mqtt-discovery) messages, so entities will appear automatically in Home Assistant under **Settings → Devices & Services → MQTT**.

### Entity Types

- **Relays** (configured in `[relays]`): Registered as **switch** entities
- **Lights** (configured in `[lights]`): Registered as **light** entities (with brightness support)

### Entity IDs

Entity IDs are derived from the configured names:

| Config | Home Assistant Entity ID |
|---|---|
| `1 = "Living Room Light"` | `switch.living_room_light` |
| `4 = "Porch Light"` (in `[lights]`) | `light.porch_light` |
| Unconfigured relay | `switch.ipx800_v4_relay_ipx800_7` (auto-generated) |

### Device Grouping

All entities are grouped under a single device in Home Assistant named after the `name` field in the `[ipx800]` section.

## IPX800 V4 API

This bridge uses the JSON API of the IPX800 V4:

| Action | API Call |
|---|---|
| Get relay states | `GET /api/xdevices.json?Get=R` |
| Turn ON relay | `GET /api/xdevices.json?SetR=XX` |
| Turn OFF relay | `GET /api/xdevices.json?ClearR=XX` |

If an API key is configured on the IPX800, it's passed as the `key=apikey` parameter.

## License

MIT
