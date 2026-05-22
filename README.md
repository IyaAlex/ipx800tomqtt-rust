# IPX800 V4 to Home Assistant MQTT Bridge

A Rust application that bridges an IPX800 V4 device to Home Assistant via MQTT, enabling control and monitoring of relays.

## Features

- **Regular Status Updates**: Polls the IPX800 V4 at configurable intervals to get relay states
- **Home Assistant Auto-Discovery**: Automatically registers relays as switches in Home Assistant
- **Bidirectional Control**: Control relays from Home Assistant and receive state updates
- **Relay Support**: Supports up to 56 relays (IPX800 V4 + extensions)

## Requirements

- Rust 1.70 or later
- IPX800 V4 device with network access
- MQTT broker (e.g., Mosquitto)
- Home Assistant with MQTT integration

## Configuration

Copy the `config.toml` file and edit it according to your setup:

```toml
# IPX800 V4 Configuration
[ipx800]
host = "192.168.1.100"      # IP address of your IPX800 V4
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

# Custom relay names (optional)
[relays]
1 = "Living Room Light"
2 = "Kitchen Light"
3 = "Garage Door"
```

## Building

```bash
cargo build --release
```

## Running

```bash
# Run with default config.toml in current directory
cargo run --release

# Or run the binary directly
./target/release/ipx800-mqtt
```

### Environment Variables

You can also configure the application using environment variables with the `IPX800_` prefix:

```bash
IPX800_IPX800__HOST=192.168.1.100
IPX800_MQTT__HOST=192.168.1.50
```

### Logging

Set the `RUST_LOG` environment variable to control logging:

```bash
RUST_LOG=debug cargo run  # Enable debug logging
RUST_LOG=info cargo run   # Normal logging (default)
```

## MQTT Topics

### State Topics (Published by the bridge)

- `ipx800/relay/{num}/state` - Current state of relay (`ON` or `OFF`)
- `ipx800/status` - Bridge availability (`online` or `offline`)

### Command Topics (Subscribe to control relays)

- `ipx800/relay/{num}/set` - Send `ON` or `OFF` to control relay

## Home Assistant Integration

The bridge automatically publishes MQTT discovery messages, so relays will appear automatically in Home Assistant under **Settings → Devices & Services → MQTT**.

Each relay appears as a switch entity:
- `switch.ipx800_relay_1`
- `switch.ipx800_relay_2`
- etc.

Custom names configured in `config.toml` will be used as the entity friendly names.

## IPX800 V4 API

This bridge uses the JSON API of the IPX800 V4:

- `GET /api/xdevices.json?Get=R` - Get all relay states
- `GET /api/xdevices.json?SetR=XX` - Turn ON relay XX
- `GET /api/xdevices.json?ClearR=XX` - Turn OFF relay XX

If an API key is configured on the IPX800, it's passed as `key=apikey` parameter.

## License

MIT
