[![CI](https://github.com/acpiccolo/R413D08-Controller/actions/workflows/check.yml/badge.svg)](https://github.com/acpiccolo/R413D08-Controller/actions/workflows/check.yml)
[![dependency status](https://deps.rs/repo/github/acpiccolo/R413D08-Controller/status.svg)](https://deps.rs/repo/github/acpiccolo/R413D08-Controller)
[![CI](https://img.shields.io/badge/License-MIT-blue.svg)](https://github.com/acpiccolo/R413D08-Controller/blob/main/LICENSE-MIT)
[![CI](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://github.com/acpiccolo/R413D08-Controller/blob/main/LICENSE-APACHE)
[![CI](https://img.shields.io/badge/Conventional%20Commits-1.0.0-yellow.svg)](https://conventionalcommits.org)

# R413D08 Modbus Library and Tool

This Rust project enables communication with an **R413D08 8 Channel Module** using **Modbus RTU/TCP** from the command line. It should also work with the R421A08 relay card because it has the same Modbus commands.

## Table of Contents
- [Hardware Requirements](#hardware-requirements)
- [Technical Documentation](#technical-documentation)
- [Technical Specifications](#technical-specifications)
- [Installation & Compilation](#installation--compilation)
- [Configuration](#configuration)
- [Command-Line Usage](#command-line-usage)
- [Operating-System Service](#operating-system-service)
- [Library Usage](#library-usage)
- [Cargo Features](#cargo-features)
- [License](#license)

## Hardware Requirements
To use this tool, you need:
- One or more **R413D08 8 Channel Module**.
- One or more **1-8 Channel Relay Board**.
- A **USB-to-RS485 converter** (for serial connections).

![R413D08 8 Channel Module](/images/r413d08.png)

## Technical Documentation
For more detailed information, please refer to the official datasheets available in the [`docs/`](./docs/) directory:
- [`8.Channel.Multifunction.RS485.Module.command.pdf`](./docs/8.Channel.Multifunction.RS485.Module.command.pdf)

## Technical Specifications
| Feature | Details |
|---------|---------|
| **Operating Voltage** | 5V DC (5V version) or 6-24V DC (12V version) |
| **Operating Current** | 10-15mA |
| **Baud Rates** | 9600 |
| **Data Format** | N, 8, 1 (No parity, 8 data bits, 1 stop bit) |
| **Communication Protocol** | Modbus RTU/TCP |

## Installation & Compilation

### Prerequisites
Ensure you have the following dependencies installed before proceeding:
- **Rust and Cargo**: Install via [rustup](https://rustup.rs/)
- **Git**: To clone the repository

### Building from Source
1. **Clone the repository**:
   ```sh
   git clone https://github.com/acpiccolo/R413D08-Controller.git
   cd R413D08-Controller
   ```
2. **Compile the project**:
   ```sh
   cargo build --release
   ```
   The compiled binary will be available at:
   ```sh
   target/release/relay
   ```
3. **(Optional) Install the binary system-wide**:
   ```sh
   cargo install --path .
   ```
   This installs `relay` to `$HOME/.cargo/bin`, making it accessible from anywhere.

## Configuration

Runtime settings live in the tracked [`config.yml`](./config.yml). Pass
`--config <PATH>` to select another file. CLI connection options override the
configured connection. Running `relay` without a command starts the daemon using
the configured connection, output mode, and format. Invalid configuration is
reported as an error. TLS uses Rustls, and the daemon keeps running if the
broker is unavailable.

### config.yml Reference

| Section | Keys | Defaults |
|---|---|---|
| `connection` | `mode`, `timeout`, `tcp.address`, `tcp.slave`, `serial.device`, `serial.address` | `mode: serial`, `timeout: 200ms`, `tcp.address: 127.0.0.1:502`, `tcp.slave: 1`, `/dev/ttyUSB0` (Linux) or `COM1` (Windows), `serial.address: 1` |
| `daemon` | `poll_interval` | `5s` (valid range: `1s..=24h`) |
| `output` | `mode`, `format` | `mode: console`, `format: json` |
| `mqtt` | `host`, `port`, `tls`, `username`, `password`, `topic`, `client_id`, `qos`, `keep_alive`, `allow_daemon_control`, `allow_control` | `localhost`, `1883`, `false`, none, `r413d08`, `r413d08-controller`, `0`, `30s`, `false`, `false` |

R413D08 serial framing is fixed by the protocol at 9600 baud, 8N1.
Configuration durations use human-readable units such as `timeout: 200ms` and
`poll_interval: 5s`.

### Environment Overrides

MQTT settings can be overridden with `MQTT_HOST`, `MQTT_PORT`, `MQTT_TLS`,
`MQTT_USERNAME`, `MQTT_PASSWORD`, `MQTT_TOPIC`, `MQTT_CLIENT_ID`, `MQTT_QOS`,
`MQTT_KEEP_ALIVE`, `MQTT_KEEP_ALIVE_SECS`, `MQTT_ALLOW_CONTROL`, and
`MQTT_ALLOW_DAEMON_CONTROL`. `MQTT_KEEP_ALIVE_SECS` remains a
backward-compatible seconds-only override. Services use the saved config file
and do not inherit the environment of the shell that installed them.

## Command-Line Usage

The `relay` CLI uses Tokio's asynchronous Modbus clients for TCP and serial
connections (Modbus RTU over serial). To list all available commands and their
options, run `relay --help`.

### Connection Methods

- **Serial (Modbus RTU):**
  ```sh
  relay serial --device /dev/ttyUSB0 --address 1 <COMMAND>
  ```
- **TCP:**
  ```sh
  relay tcp 192.168.0.222:502 <COMMAND>
  # Or with a specific slave address:
  relay tcp --slave 1 192.168.0.222:502 <COMMAND>
  ```

Global options include `--config`, `--timeout`, `--no-json`, and
`-v`/`-vv`/`-vvv` verbosity.

### Available Commands

- **Read Relay Status (`status`):** Reads the ON/OFF status of all 8 relays.
  ```sh
  relay tcp 192.168.0.222:502 status
  ```
- **Turn a Relay ON (`on <RELAY>`):**
  ```sh
  relay serial --address 1 on 0
  ```
- **Turn a Relay OFF (`off <RELAY>`):**
  ```sh
  relay serial --address 1 off 3
  ```
- **Toggle a Relay (`toggle <RELAY>`).**
- **Turn All Relays ON/OFF (`all-on`, `all-off`).**
- **Latch a Relay (`latch <RELAY>`):** Turns one relay ON and all others OFF.
- **Momentary (`momentary <RELAY>`):** Turns a relay ON for about 1 second.
- **Delay (`delay <RELAY> <SECONDS>`):** Turns a relay ON, then OFF after the delay (0-255 seconds).
- **Query Address (`query-address`):** Reads the device address; ensure only one module is connected.
- **Set Address (`set-address <ADDRESS>`):** Changes the Modbus address (1-247).
- **Daemon:** Polls relays continuously (see below).
- **Scan:** Probes the bus or TCP endpoint for a module.

### Scanning

Scan a TCP endpoint or the serial bus for a module, checking the selected (or
configured) address first, then the broadcast address, then IDs through 247:

```sh
relay tcp 192.168.0.222:502 scan
relay serial --device /dev/ttyUSB0 scan --max-address 31
```

The scan asks for confirmation because it probes the broadcast address; use
`--force` to skip the prompt. R413D08 serial scans use the device's fixed
9600-baud, 8N1 settings. `--max-address` defaults to 247.

### Daemon Mode and MQTT

The daemon polls all eight relay states and reconnects to the device with an
increasing delay capped at 30 seconds if communication is lost. Press Ctrl-C to
stop it cleanly. The polling interval defaults to `daemon.poll_interval` in
`config.yml` and can be changed with `--poll-interval`. Select the destination
with `--output-mode console|mqtt` and the format with `--format json|individual`.

```sh
relay tcp 192.168.0.222:502 daemon --poll-interval 5s --output-mode console
relay serial --address 1 daemon --poll-interval 5s --output-mode mqtt
```

#### MQTT Topic Contract

The daemon uses the shared MQTT topics:

- `<topic>/daemon_state`: daemon status `online`/`offline`, retained at QoS 1;
  `offline` is also the MQTT Last Will.
- `<topic>/device_state`: device status `online`/`offline`/`unknown`,
  retained at QoS 1.
- `<topic>/daemon_config/poll_interval_secs`: current effective poll interval
  in seconds, retained at QoS 1.
- `<topic>/telemetry`: retained at the configured telemetry QoS in JSON mode,
  with an envelope containing `device`, `timestamp_unix_ms`, and `values`.
- `<topic>/telemetry/ports/<0..7>`: retained individual relay states in
  individual mode.
- `<topic>/command/result`: JSON command result.

Example envelope shape:

```json
{
  "device": "r413d08",
  "timestamp_unix_ms": 1730000000000,
  "values": {
    "ports": ["open", "close", "open", "close", "open", "close", "open", "close"]
  }
}
```

The public library exposes `R413d08Snapshot` for this payload and
`R413d08TelemetryEnvelope` for deserializing the complete MQTT envelope.

#### Device-Specific MQTT Behavior

The `values` object contains a `ports` array with the eight relay states.
Individual mode publishes each port at `<topic>/telemetry/ports/<0..7>`.
Control is disabled by default. With `allow_control: true`, send `open` or
`close` to `<topic>/command/device/port/<0..7>`. A JSON payload with `value`
and optional `request_id` is also accepted, for example
`{"value":"close","request_id":"relay-1"}`. Results are published to
`<topic>/command/result`; plain values receive `request_id: null`.
Restrict broker access with authentication and ACLs before enabling remote
switching.

#### Daemon Control Commands

With `allow_daemon_control: true`, the daemon accepts
`<topic>/command/daemon/poll_interval_secs/set` (integer seconds, either plain
or JSON with `seconds`) and `<topic>/command/daemon/read_now` (empty or JSON).
The shared result topic acknowledges the commands. Retained control messages
are ignored. Hardware reconnection uses exponential backoff capped at 30
seconds.

## Operating-System Service

The shared service manager supports `service install`, `uninstall`, `start`,
`stop`, `status`, and `list`. For example:

```sh
relay --config /etc/r413d08/config.yml service install --run-as relay
relay service status
```

Service scope defaults to `system`; system-wide installation requires an
explicit non-root account with `--run-as`. Use `--scope user` for a user
service. Installing a service uses the selected configuration file and its
directory as the service working directory. `service status` without `--name`
lists matching instances.

## Library Usage

This project can also be used as a library in your own Rust applications. It provides a high-level, thread-safe `SafeClient` for easy interaction with the R413D08 module, available in both synchronous and asynchronous versions.

### Quick Start: Synchronous Client

Here's a quick example of how to use the synchronous `SafeClient` to read relay statuses over a TCP connection.

#### Dependencies

First, add the required dependencies to your project:
```sh
cargo add R413D08@0.3 --no-default-features --features "tokio-tcp-sync,safe-client-sync,serde"
cargo add tokio-modbus@0.16
cargo add tokio@1 --features full
```

#### Example Usage

```rust,no_run
use r413d08_lib::{
    protocol::{Address, Port},
    tokio_sync_safe_client::SafeClient,
};
use tokio_modbus::client::sync::tcp;
use tokio_modbus::Slave;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Connect to the device and create a stateful, safe client
    let socket_addr = "192.168.1.100:502".parse()?;
    let ctx = tcp::connect_slave(socket_addr, Slave(*Address::default()))?;
    let client = SafeClient::new(ctx);

    // Use the client to interact with the device
    client.set_port_open(Port::try_from(0)?)?;
    let status = client.read_ports()?;

    println!("Successfully turned on relay 0. Current status: {}", status);

    Ok(())
}
```

### Quick Start: Asynchronous Client

```rust,no_run
use r413d08_lib::{
    protocol::{Address, Port},
    tokio_async_safe_client::SafeClient,
};
use tokio_modbus::client::tcp;
use tokio_modbus::Slave;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let socket_addr = "192.168.1.100:502".parse()?;
    let ctx = tcp::connect_slave(socket_addr, Slave(*Address::default())).await?;
    let client = SafeClient::new(ctx);

    client.set_port_open(Port::try_from(0)?).await?;
    let status = client.read_ports().await?;

    println!("Successfully turned on relay 0. Current status: {}", status);

    Ok(())
}
```

For more advanced use cases, the library also provides low-level, stateless functions in the `r413d08_lib::tokio_sync` and `r413d08_lib::tokio_async` modules.

## Cargo Features

This crate uses a feature-based system to minimize dependencies. When using it as a library, you should disable default features and select only the components you need.

- **`default`**: Enables `bin-dependencies`, intended for compiling the `relay` command-line tool.

### Client Features
- **`tokio-rtu-sync`**: Synchronous (blocking) RTU client.
- **`tokio-tcp-sync`**: Synchronous (blocking) TCP client.
- **`tokio-rtu`**: Asynchronous (non-blocking) RTU client.
- **`tokio-tcp`**: Asynchronous (non-blocking) TCP client.

### High-Level Wrappers
- **`safe-client-sync`**: A thread-safe, stateful wrapper for synchronous clients.
- **`safe-client-async`**: A thread-safe, stateful wrapper for asynchronous clients.

### Utility Features
- **`serde`**: Implements `serde::Serialize` and `serde::Deserialize` for protocol structs.
- **`telemetry`**: Exposes the public `telemetry` module with MQTT payload types without daemon dependencies.
- **`bin-dependencies`**: All features required to build the asynchronous `relay` binary.

## License
Licensed under either of:
* **Apache License, Version 2.0** ([LICENSE-APACHE](LICENSE-APACHE) or [Apache](http://www.apache.org/licenses/LICENSE-2.0))
* **MIT License** ([LICENSE-MIT](LICENSE-MIT) or [MIT](http://opensource.org/licenses/MIT))

at your option.
