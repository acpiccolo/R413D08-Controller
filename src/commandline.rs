use crate::config::DEFAULT_CONFIG_FILE;
use anyhow::Result;
use clap::{Parser, Subcommand};
use clap_verbosity_flag::{InfoLevel, Verbosity};
pub use device_daemon_core::duration::parse_duration;
pub use device_daemon_core::{service_cli::ServiceAction, OutputFormat, OutputMode};
use r413d08_lib::protocol as proto;
use std::{path::PathBuf, time::Duration};

fn parse_relay(s: &str) -> Result<proto::Port, String> {
    proto::Port::try_from(clap_num::maybe_hex::<u8>(s)?).map_err(|e| format!("{e}"))
}

fn parse_address(s: &str) -> Result<proto::Address, String> {
    proto::Address::try_from(clap_num::maybe_hex::<u8>(s)?).map_err(|e| format!("{e}"))
}

/// Defines the connection type and parameters (Modbus TCP or RTU over serial).
#[derive(Subcommand, Debug, Clone, PartialEq)]
pub enum Connection {
    /// Connect via Modbus/TCP.
    Tcp {
        /// TCP address (e.g. 192.168.0.222:502)
        address: Option<String>,

        /// Modbus slave address from 1 to 247
        #[arg(short, long, value_parser = parse_address)]
        slave: Option<proto::Address>,

        #[command(subcommand)]
        command: Option<Commands>,
    },
    /// Connect via Modbus RTU over a serial port.
    Serial {
        /// The serial device path.
        #[arg(short, long)]
        device: Option<String>,

        /// RS485 address from 1 to 247
        #[arg(short, long, value_parser = parse_address)]
        address: Option<proto::Address>,

        #[command(subcommand)]
        command: Option<Commands>,
    },
    /// Manage an operating-system service for this configuration.
    Service {
        #[command(subcommand)]
        action: ServiceAction,
    },
}

#[derive(Subcommand, Debug, Clone, PartialEq)]
pub enum Commands {
    /// Poll relay states continuously and output them to the console or MQTT.
    Daemon {
        /// Polling interval (for example, "2s" or "1m").
        #[arg(value_parser = parse_duration, short, long)]
        poll_interval: Option<Duration>,
        /// Output as a JSON document or as individual values/topics.
        #[arg(long, value_enum)]
        format: Option<OutputFormat>,
        /// Console or MQTT output; defaults to config.yml.
        #[arg(long, value_enum)]
        output_mode: Option<OutputMode>,
    },

    /// Read and display the current state (ON/OFF) of all 8 relays.
    Status,

    /// Scan Modbus addresses for an R413D08 module.
    Scan {
        /// Highest Modbus address to scan (1-247).
        #[arg(long, default_value = "247")]
        max_address: u8,
        /// Skip the confirmation prompt.
        #[arg(short, long)]
        force: bool,
    },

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
    "A command-line tool to control R413D08 8-channel relay modules via Modbus TCP or RTU over serial."
}

#[derive(Parser, Debug)]
#[command(version, about=about_text(), long_about = None)]
pub struct Args {
    /// Path to the combined YAML configuration file.
    #[arg(short, long, global = true, default_value = DEFAULT_CONFIG_FILE)]
    pub config: PathBuf,

    /// Verbosity level (-v, -vv, -vvv).
    #[command(flatten)]
    pub verbose: Verbosity<InfoLevel>,

    /// Print console output as text; this does not change the MQTT output format.
    #[arg(long, default_value = "false", global = true)]
    pub no_json: bool,

    /// Connection type (TCP or serial) and associated command.
    #[command(subcommand)]
    pub connection: Option<Connection>,

    /// Modbus I/O timeout duration (e.g., "200ms", "1s").
    #[arg(value_parser = parse_duration, long, global = true)]
    pub timeout: Option<Duration>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use device_daemon_core::service_cli::ServiceScope;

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
        let args = Args::try_parse_from([
            "relay",
            "tcp",
            "127.0.0.1:502",
            "daemon",
            "--poll-interval",
            "5s",
            "--output-mode",
            "console",
        ])
        .unwrap();

        match args.connection.unwrap() {
            Connection::Tcp {
                command:
                    Some(Commands::Daemon {
                        poll_interval: Some(poll_interval),
                        output_mode: Some(OutputMode::Console),
                        ..
                    }),
                ..
            } => assert_eq!(poll_interval, Duration::from_secs(5)),
            _ => panic!("expected daemon console command"),
        }
    }

    #[test]
    fn parses_daemon_output_format() {
        let args = Args::try_parse_from([
            "relay",
            "tcp",
            "127.0.0.1:502",
            "daemon",
            "--format",
            "individual",
            "--output-mode",
            "console",
        ])
        .unwrap();
        match args.connection.unwrap() {
            Connection::Tcp {
                command:
                    Some(Commands::Daemon {
                        format: Some(OutputFormat::Individual),
                        output_mode: Some(OutputMode::Console),
                        ..
                    }),
                ..
            } => {}
            _ => panic!("expected daemon individual format"),
        }
    }

    #[test]
    fn config_can_start_default_daemon_without_connection_arguments() {
        let args = Args::try_parse_from(["relay", "--config", "relay.yml"]).unwrap();
        assert_eq!(args.config, PathBuf::from("relay.yml"));
        assert!(args.connection.is_none());
    }

    #[test]
    fn parses_service_status_with_default_system_scope() {
        let args = Args::try_parse_from(["relay", "service", "status"]).unwrap();
        let Some(Connection::Service {
            action: ServiceAction::Status(options),
        }) = args.connection
        else {
            panic!("expected service status");
        };
        assert_eq!(options.scope, ServiceScope::System);
    }

    #[test]
    fn parses_scan_limits_and_force_flag() {
        let args = Args::try_parse_from([
            "relay",
            "serial",
            "--device",
            "/dev/ttyUSB1",
            "scan",
            "--max-address",
            "42",
            "--force",
        ])
        .unwrap();
        let Some(Connection::Serial {
            command: Some(Commands::Scan { max_address, force }),
            ..
        }) = args.connection
        else {
            panic!("expected serial scan command");
        };
        assert_eq!(max_address, 42);
        assert!(force);
    }
}
