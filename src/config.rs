use anyhow::{bail, Result};
pub use device_daemon_core::config::{
    ConnectionMode, DaemonConfig, OutputConfig, ResolvedConnection as CoreResolvedConnection,
    TcpConfig,
};
pub use device_daemon_core::validate_poll_interval;
use device_daemon_core::{
    config::{
        load_yaml_config, resolve_connection, validate_modbus_address, ConnectionOverrides,
        SerialDefaults,
    },
    duration::deserialize_duration,
    MqttConfig,
};
use r413d08_lib::{protocol as proto, tokio_common::BAUD_RATE};
use serde::Deserialize;
use std::{path::Path, time::Duration};

pub const DEFAULT_CONFIG_FILE: &str = "config.yml";

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub connection: ConnectionConfig,
    pub daemon: DaemonConfig,
    pub output: OutputConfig,
    pub mqtt: MqttConfig,
}

impl Config {
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let mut config: Self = load_yaml_config(path)?;
        config.mqtt.apply_env_overrides()?;
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<()> {
        self.connection.validate()?;
        validate_poll_interval(self.daemon.poll_interval, "daemon.poll_interval")?;
        self.mqtt.validate()
    }

    pub fn resolve_connection(
        &self,
        cli_connection: Option<crate::commandline::Connection>,
    ) -> Result<(ResolvedConnection, Option<crate::commandline::Commands>)> {
        use crate::commandline::Connection;

        let serial = SerialDefaults {
            device: &self.connection.serial.device,
            baud_rate: BAUD_RATE as u16,
            address: self.connection.serial.address,
        };

        match cli_connection {
            Some(Connection::Tcp {
                address,
                slave,
                command,
            }) => {
                let overrides =
                    ConnectionOverrides::from_tcp(address.as_deref(), slave.map(|value| *value));
                let resolved = resolve_connection(
                    ConnectionMode::Tcp,
                    &self.connection.tcp,
                    serial,
                    overrides,
                    (),
                    |address| Ok(proto::Address::try_from(address)?),
                    |baud_rate| Ok(baud_rate as u32),
                )?;
                Ok((resolved, command))
            }
            Some(Connection::Serial {
                device,
                address,
                command,
            }) => {
                let overrides = ConnectionOverrides::from_serial(
                    device.as_deref(),
                    None,
                    address.map(|value| *value),
                );
                let resolved = resolve_connection(
                    ConnectionMode::Serial,
                    &self.connection.tcp,
                    serial,
                    overrides,
                    (),
                    |address| Ok(proto::Address::try_from(address)?),
                    |baud_rate| Ok(baud_rate as u32),
                )?;
                Ok((resolved, command))
            }
            Some(Connection::Service { .. }) => {
                bail!("Service commands do not open a Modbus connection")
            }
            None => {
                let resolved = resolve_connection(
                    self.connection.mode,
                    &self.connection.tcp,
                    serial,
                    ConnectionOverrides::default(),
                    (),
                    |address| Ok(proto::Address::try_from(address)?),
                    |baud_rate| Ok(baud_rate as u32),
                )?;
                Ok((resolved, None))
            }
        }
    }
}

pub type ResolvedConnection = CoreResolvedConnection<proto::Address, u32>;

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ConnectionConfig {
    pub mode: ConnectionMode,
    #[serde(deserialize_with = "deserialize_duration")]
    pub timeout: Duration,
    pub tcp: TcpConfig,
    pub serial: SerialConfig,
}

impl Default for ConnectionConfig {
    fn default() -> Self {
        Self {
            mode: ConnectionMode::Serial,
            timeout: Duration::from_millis(200),
            tcp: TcpConfig::default(),
            serial: SerialConfig::default(),
        }
    }
}

impl ConnectionConfig {
    fn validate(&self) -> Result<()> {
        if self.timeout.is_zero() {
            bail!("connection.timeout must be greater than zero");
        }
        if self.tcp.address.trim().is_empty() {
            bail!("connection.tcp.address must not be empty");
        }
        device_daemon_core::config::parse_tcp_address(&self.tcp.address)?;
        validate_modbus_address(self.tcp.slave, true, "connection.tcp.slave")?;
        if self.serial.device.trim().is_empty() {
            bail!("connection.serial.device must not be empty");
        }
        validate_modbus_address(self.serial.address, true, "connection.serial.address")
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SerialConfig {
    pub device: String,
    pub address: u8,
}

impl Default for SerialConfig {
    fn default() -> Self {
        Self {
            device: if cfg!(target_os = "windows") {
                "COM1".to_owned()
            } else {
                "/dev/ttyUSB0".to_owned()
            },
            address: 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use device_daemon_core::{OutputFormat, OutputMode};

    #[test]
    fn parses_runtime_configuration_with_shared_mqtt_settings() {
        let config: Config = yaml_serde::from_str(
            r#"
connection:
  mode: serial
  serial:
    device: /dev/ttyUSB1
    address: 3
daemon:
  poll_interval: 10s
output:
  mode: mqtt
  format: individual
mqtt:
  topic: relay/garage
  allow_control: true
  allow_daemon_control: true
"#,
        )
        .unwrap();
        assert_eq!(config.connection.mode, ConnectionMode::Serial);
        assert_eq!(config.connection.serial.device, "/dev/ttyUSB1");
        assert_eq!(config.connection.serial.address, 3);
        assert_eq!(config.daemon.poll_interval, Duration::from_secs(10));
        assert_eq!(config.output.mode, OutputMode::Mqtt);
        assert_eq!(config.output.format, OutputFormat::Individual);
        assert!(config.mqtt.allow_control);
        assert!(config.mqtt.allow_daemon_control);
        config.validate().unwrap();
    }

    #[test]
    fn rejects_invalid_runtime_settings() {
        let mut config = Config::default();
        config.connection.serial.address = 248;
        assert!(config.validate().is_err());
        config.connection.serial.address = 1;
        config.daemon.poll_interval = Duration::ZERO;
        assert!(config.validate().is_err());
    }

    #[test]
    fn bundled_configuration_is_valid() {
        let config: Config = yaml_serde::from_str(include_str!("../config.yml")).unwrap();
        config.validate().unwrap();
        assert_eq!(config.connection.tcp.address, "127.0.0.1:502");
        assert_eq!(config.daemon.poll_interval, Duration::from_secs(5));
    }
}
