use anyhow::{bail, Context, Result};
use device_daemon_core::{duration::deserialize_duration, validate_poll_interval, MqttConfig};
pub use device_daemon_core::{OutputFormat, OutputMode};
use serde::Deserialize;
use std::{path::Path, time::Duration};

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
        let path = path.as_ref();
        log::info!("Loading configuration from {}", path.display());
        let contents = std::fs::read_to_string(path)
            .with_context(|| format!("Cannot read configuration file {}", path.display()))?;
        let mut config: Self = yaml_serde::from_str(&contents)
            .with_context(|| format!("Cannot parse configuration file {}", path.display()))?;
        config.mqtt.apply_env_overrides()?;
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<()> {
        self.connection.validate()?;
        validate_poll_interval(self.daemon.poll_interval, "daemon.poll_interval")?;
        self.mqtt.validate()
    }
}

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
        validate_address(self.tcp.slave, "connection.tcp.slave")?;
        if self.serial.device.trim().is_empty() {
            bail!("connection.serial.device must not be empty");
        }
        validate_address(self.serial.address, "connection.serial.address")
    }
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionMode {
    Serial,
    #[default]
    Tcp,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TcpConfig {
    pub address: String,
    pub slave: u8,
}

impl Default for TcpConfig {
    fn default() -> Self {
        Self {
            address: "127.0.0.1:502".to_owned(),
            slave: 1,
        }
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

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DaemonConfig {
    #[serde(deserialize_with = "deserialize_duration")]
    pub poll_interval: Duration,
}

impl Default for DaemonConfig {
    fn default() -> Self {
        Self {
            poll_interval: Duration::from_secs(5),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct OutputConfig {
    pub mode: OutputMode,
    pub format: OutputFormat,
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            mode: OutputMode::Console,
            format: OutputFormat::Json,
        }
    }
}

fn validate_address(address: u8, name: &str) -> Result<()> {
    if address == 0 || (1..=247).contains(&address) {
        Ok(())
    } else {
        bail!("{name} must be in range 0..=247, got {address}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
