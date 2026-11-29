use anyhow::Result;
use clap::{Parser, Subcommand};
use clap_verbosity_flag::{InfoLevel, Verbosity};
use fundu::{CustomDurationParser, CustomTimeUnit, Multiplier, TimeUnit::*};
use r413d08_lib::protocol as proto;
use std::time::Duration;

use crate::mqtt::MqttConfig;

static DURATION_PARSER: std::sync::LazyLock<CustomDurationParser<'static>> =
    std::sync::LazyLock::new(|| {
        CustomDurationParser::builder()
            .time_units(&[
                CustomTimeUnit::with_default(NanoSecond, &["ns", "nsec", "nanos"]),
                CustomTimeUnit::with_default(MicroSecond, &["us", "µs", "usec"]),
                CustomTimeUnit::with_default(MilliSecond, &["ms", "msec", "millis"]),
                CustomTimeUnit::with_default(Second, &["s", "sec", "secs", "second", "seconds"]),
                CustomTimeUnit::with_default(Minute, &["m", "min", "mins", "minute", "minutes"]),
                CustomTimeUnit::with_default(Hour, &["h", "hr", "hrs", "hour", "hours"]),
                CustomTimeUnit::with_default(Day, &["d", "day", "days"]),
                CustomTimeUnit::with_default(Week, &["w", "week", "weeks", "wk", "wks"]),
                CustomTimeUnit::new(
                    Second,
                    &["months", "month", "M"],
                    Some(Multiplier(2_630_016, 0)),
                ),
                CustomTimeUnit::new(
                    Second,
                    &["years", "year", "yr", "yrs", "y"],
                    Some(Multiplier(31_557_600, 0)),
                ),
            ])
            .allow_time_unit_delimiter()
            .parse_multiple(None)
            .build()
    });

fn parse_duration(s: &str) -> Result<Duration, String> {
    let parsed = DURATION_PARSER
        .parse(s)
        .map_err(|error| error.to_string())?;
    Duration::try_from(parsed).map_err(|error| error.to_string())
}

fn default_device_name() -> String {
    if cfg!(target_os = "windows") {
        String::from("COM1")
    } else {
        String::from("/dev/ttyUSB0")
    }
}

fn parse_relay(s: &str) -> Result<proto::Port, String> {
    proto::Port::try_from(clap_num::maybe_hex::<u8>(s)?).map_err(|e| format!("{e}"))
}

fn parse_address(s: &str) -> Result<proto::Address, String> {
    proto::Address::try_from(clap_num::maybe_hex::<u8>(s)?).map_err(|e| format!("{e}"))
}

/// Defines the connection type and parameters (Modbus TCP or RTU).
#[derive(Subcommand, Debug, Clone, PartialEq)]
pub enum CliConnection {
    /// Connect via Modbus/TCP.
    Tcp {
        /// TCP address (e.g. 192.168.0.222:502)
        address: String,

        /// Modbus slave address from 1 to 247
        #[arg(short, long, default_value_t = proto::Address::default(), value_parser = parse_address)]
        slave: proto::Address,

        #[command(subcommand)]
        command: CliCommands,
    },
    /// Connect via Modbus/RTU (Serial).
    Rtu {
        /// The serial device path.
        #[arg(short, long, default_value_t = default_device_name())]
        device: String,

        /// RS485 address from 1 to 247
        #[arg(short, long, default_value_t = proto::Address::default(), value_parser = parse_address)]
        address: proto::Address,

        #[command(subcommand)]
        command: CliCommands,
    },
}

#[derive(Subcommand, Debug, Clone, PartialEq)]
pub enum DaemonOutput {
    /// Continuously read relay states and print them to the console.
    Console,
    /// Continuously read relay states and publish them to an MQTT broker.
    Mqtt {
        /// MQTT broker configuration file.
        #[arg(long, default_value_t = MqttConfig::DEFAULT_CONFIG_FILE.to_string())]
        mqtt_config: String,
    },
}

#[derive(Subcommand, Debug, Clone, PartialEq)]
pub enum CliCommands {
    /// Poll relay states continuously and output them to the console or MQTT.
    Daemon {
        /// Polling interval (for example, "2s" or "1m").
        #[arg(value_parser = parse_duration, short, long, default_value = "5s")]
        poll_interval: Duration,
        #[command(subcommand)]
        output: DaemonOutput,
    },

    /// Read and display the current state (ON/OFF) of all 8 relays.
    Status,

    /// Turn a specific relay ON (Close circuit).
    On {
        /// Relay number 0 to 7
        #[arg(value_parser = parse_relay)]
        relay: proto::Port,
    },

    /// Turn a specific relay OFF (Open circuit).
    Off {
        /// Relay number 0 to 7
        #[arg(value_parser = parse_relay)]
        relay: proto::Port,
    },

    /// Toggle the state of a specific relay (ON->OFF, OFF->ON).
    Toggle {
        /// Relay number 0 to 7
        #[arg(value_parser = parse_relay)]
        relay: proto::Port,
    },

    /// Turn all 8 relays ON simultaneously.
    AllOn,

    /// Turn all 8 relays OFF simultaneously.
    AllOff,

    /// Latch a relay ON and turn all other relays OFF (Inter-locking).
    Latch {
        /// Relay number 0 to 7
        #[arg(value_parser = parse_relay)]
        relay: proto::Port,
    },

    /// Turn a relay ON momentarily (~1 second), then automatically OFF (Non-locking).
    Momentary {
        /// Relay number 0 to 7
        #[arg(value_parser = parse_relay)]
        relay: proto::Port,
    },

    /// Turn a relay ON, then automatically OFF after a specified delay.
    Delay {
        /// Relay number 0 to 7
        #[arg(value_parser = parse_relay)]
        relay: proto::Port,
        /// Delay duration in seconds (0-255).
        delay: u8,
    },

    /// Query the device's current Modbus address.
    /// IMPORTANT: Ensure only ONE device is connected to the bus!
    QueryAddress,

    /// Set a new Modbus address for the device.
    /// The new address must be unique on the bus. Requires addressing the device with its CURRENT address.
    SetAddress {
        /// The new Modbus address (1-247) or hex (0x01-0xF7).
        #[arg(value_parser = parse_address)]
        address: proto::Address,
    },
}

const fn about_text() -> &'static str {
    "A command-line tool to control R413D08 8-channel relay modules via Modbus TCP or RTU."
}

#[derive(Parser, Debug)]
#[command(version, about=about_text(), long_about = None)]
pub struct CliArgs {
    /// Verbosity level (-v, -vv, -vvv).
    #[command(flatten)]
    pub verbose: Verbosity<InfoLevel>,

    /// Connection type (TCP or RTU) and associated command.
    #[command(subcommand)]
    pub connection: CliConnection,

    /// Modbus I/O timeout duration (e.g., "200ms", "1s").
    #[arg(value_parser = parse_duration, long, default_value = "200ms")]
    pub timeout: Duration,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_human_duration_units_and_compounds() {
        assert_eq!(parse_duration("5sec").unwrap(), Duration::from_secs(5));
        assert_eq!(
            parse_duration("2s 500ms").unwrap(),
            Duration::from_millis(2500)
        );
        assert_eq!(parse_duration("2h30m").unwrap(), Duration::from_secs(9000));
        assert_eq!(
            parse_duration("1month").unwrap(),
            Duration::from_secs(2_630_016)
        );
        assert_eq!(
            parse_duration("1year").unwrap(),
            Duration::from_secs(31_557_600)
        );
    }

    #[test]
    fn parses_console_daemon_with_interval() {
        let args = CliArgs::try_parse_from([
            "relay",
            "tcp",
            "127.0.0.1:502",
            "daemon",
            "--poll-interval",
            "5s",
            "console",
        ])
        .unwrap();

        match args.connection {
            CliConnection::Tcp {
                command:
                    CliCommands::Daemon {
                        poll_interval,
                        output: DaemonOutput::Console,
                    },
                ..
            } => assert_eq!(poll_interval, Duration::from_secs(5)),
            _ => panic!("expected daemon console command"),
        }
    }
}
