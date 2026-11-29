use anyhow::{bail, Context, Result};
use r413d08_lib::protocol::{PortState, PortStates};
use rumqttc::{AsyncClient, EventLoop, LastWill, MqttOptions, PublishOptions, QoS, Transport};
use std::{
    fmt,
    time::{SystemTime, UNIX_EPOCH},
};

const DEVICE_NAME: &str = "r413d08";

#[derive(serde::Deserialize, Clone)]
pub struct MqttConfig {
    #[serde(default = "default_host")]
    host: String,
    #[serde(default = "default_port")]
    port: u16,
    #[serde(default)]
    tls: bool,
    username: Option<String>,
    password: Option<String>,
    #[serde(default = "default_topic")]
    topic: String,
    #[serde(default = "default_client_id")]
    client_id: String,
    #[serde(default)]
    qos: u8,
    #[serde(default = "default_keep_alive_secs")]
    keep_alive_secs: u16,
}

fn default_host() -> String {
    "localhost".into()
}

impl fmt::Debug for MqttConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MqttConfig")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("tls", &self.tls)
            .field("username", &self.username)
            .field("password", &self.password.as_ref().map(|_| "********"))
            .field("topic", &self.topic)
            .field("client_id", &self.client_id)
            .field("qos", &self.qos)
            .field("keep_alive_secs", &self.keep_alive_secs)
            .finish()
    }
}

fn default_port() -> u16 {
    1883
}

fn default_topic() -> String {
    "r413d08".into()
}

fn default_client_id() -> String {
    "r413d08-controller".into()
}

fn default_keep_alive_secs() -> u16 {
    30
}

fn override_from_env<T>(name: &str, value: &mut T) -> Result<()>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    if let Ok(env_value) = std::env::var(name) {
        *value = env_value
            .parse()
            .map_err(|error| anyhow::anyhow!("Invalid value for {name}: {error}"))?;
    }
    Ok(())
}

impl MqttConfig {
    pub const DEFAULT_CONFIG_FILE: &str = "mqtt.yaml";

    pub async fn load(config_file_path: &str) -> Result<Self> {
        let contents = tokio::fs::read_to_string(config_file_path)
            .await
            .with_context(|| format!("Cannot open MQTT config file {config_file_path:?}"))?;
        let mut config: Self = yaml_serde::from_str(&contents)
            .with_context(|| format!("Cannot parse MQTT config file {config_file_path:?}"))?;

        if let Ok(host) = std::env::var("MQTT_HOST") {
            config.host = host;
        }
        override_from_env("MQTT_PORT", &mut config.port)?;
        override_from_env("MQTT_TLS", &mut config.tls)?;
        if let Ok(username) = std::env::var("MQTT_USERNAME") {
            config.username = Some(username);
        }
        if let Ok(password) = std::env::var("MQTT_PASSWORD") {
            config.password = Some(password);
        }
        if let Ok(topic) = std::env::var("MQTT_TOPIC") {
            config.topic = topic;
        }
        if let Ok(client_id) = std::env::var("MQTT_CLIENT_ID") {
            config.client_id = client_id;
        }
        override_from_env("MQTT_QOS", &mut config.qos)?;
        override_from_env("MQTT_KEEP_ALIVE_SECS", &mut config.keep_alive_secs)?;

        if config.host.trim().is_empty() {
            bail!("MQTT host must not be empty");
        }
        if config.port == 0 {
            bail!("MQTT port must be greater than zero");
        }
        if config.topic.trim().is_empty()
            || config.topic.contains('+')
            || config.topic.contains('#')
        {
            bail!("MQTT topic must be non-empty and cannot contain wildcards");
        }
        if config.client_id.trim().is_empty() {
            bail!("MQTT client_id must not be empty");
        }
        if config.keep_alive_secs == 0 {
            bail!("MQTT_KEEP_ALIVE_SECS must be greater than zero");
        }
        if config.username.is_none() && config.password.is_some() {
            bail!("MQTT password requires a username");
        }
        if config.qos > 2 {
            bail!("MQTT QoS must be 0, 1, or 2");
        }
        Ok(config)
    }

    fn qos(&self) -> QoS {
        match self.qos {
            0 => QoS::AtMostOnce,
            1 => QoS::AtLeastOnce,
            _ => QoS::ExactlyOnce,
        }
    }

    pub fn create_client(&self) -> Result<(MqttPublisher, EventLoop)> {
        let availability_topic = format!("{}/availability", self.topic);
        let mut options = MqttOptions::new(&self.client_id, (self.host.as_str(), self.port));
        options.set_keep_alive(self.keep_alive_secs);
        options.set_last_will(LastWill::new(
            availability_topic,
            "offline",
            QoS::AtLeastOnce,
            true,
        ));
        if self.username.is_some() || self.password.is_some() {
            options.set_credentials(
                self.username.clone().unwrap_or_default(),
                self.password.clone().unwrap_or_default(),
            );
        }
        if self.tls {
            options.set_transport(Transport::tls_with_default_config());
        }

        let (client, event_loop) = AsyncClient::builder(options)
            .capacity(100)
            .try_build()
            .context("Failed to create MQTT client")?;
        Ok((
            MqttPublisher {
                client,
                topic: self.topic.clone(),
                qos: self.qos(),
            },
            event_loop,
        ))
    }
}

#[derive(Clone)]
pub struct MqttPublisher {
    client: AsyncClient,
    topic: String,
    qos: QoS,
}

impl MqttPublisher {
    pub async fn disconnect(&self) -> Result<()> {
        self.client
            .disconnect()
            .await
            .context("Failed to disconnect from MQTT broker")
    }

    pub async fn publish_daemon_availability(&self, status: &str) -> Result<()> {
        self.client
            .publish(
                format!("{}/availability", self.topic),
                status,
                PublishOptions::new(QoS::AtLeastOnce).retained(),
            )
            .await
            .context("Failed to publish daemon availability")
    }

    pub async fn publish_hardware_availability(&self, status: &str) -> Result<()> {
        self.client
            .publish(
                format!("{}/device/availability", self.topic),
                status,
                PublishOptions::new(QoS::AtLeastOnce).retained(),
            )
            .await
            .context("Failed to publish hardware availability")
    }

    pub async fn publish_port_states(&self, states: &PortStates) -> Result<()> {
        let values = serde_json::json!({
            "ports": states.iter().map(state_payload).collect::<Vec<_>>(),
        });
        let payload = state_payload_envelope(DEVICE_NAME, values)?;
        self.client
            .publish(
                format!("{}/state", self.topic),
                payload,
                PublishOptions::new(self.qos).retained(),
            )
            .await
            .context("Failed to publish R413D08 state")
    }
}

fn state_payload_envelope(device: &str, values: serde_json::Value) -> Result<String> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("System clock is before the Unix epoch")?
        .as_millis() as u64;
    Ok(serde_json::json!({
        "schema_version": 1,
        "device": device,
        "timestamp_unix_ms": timestamp,
        "values": values,
    })
    .to_string())
}

fn state_payload(state: &PortState) -> &'static str {
    match state {
        PortState::Open => "open",
        PortState::Close => "close",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn port_state_payload_is_stable() {
        assert_eq!(state_payload(&PortState::Open), "open");
        assert_eq!(state_payload(&PortState::Close), "close");
    }

    #[test]
    fn mqtt_config_uses_expected_defaults() {
        let config: MqttConfig = yaml_serde::from_str("").unwrap();

        assert_eq!(config.port, 1883);
        assert_eq!(config.host, "localhost");
        assert!(!config.tls);
        assert_eq!(config.topic, "r413d08");
        assert_eq!(config.client_id, "r413d08-controller");
        assert_eq!(config.qos, 0);
        assert_eq!(config.keep_alive_secs, 30);
    }

    #[test]
    fn shared_state_envelope_contains_device_values_and_timestamp() {
        let payload =
            state_payload_envelope("r413d08", serde_json::json!({"ports": ["open"]})).unwrap();
        let value: serde_json::Value = serde_json::from_str(&payload).unwrap();
        assert_eq!(value["schema_version"], 1);
        assert_eq!(value["device"], "r413d08");
        assert!(value["timestamp_unix_ms"].is_u64());
        assert_eq!(value["values"]["ports"][0], "open");
    }
}
