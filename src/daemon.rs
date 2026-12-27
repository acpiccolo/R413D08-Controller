use crate::{commandline, config, mqtt};
use anyhow::{Context, Result};
use async_trait::async_trait;
use device_daemon_core::{
    mqtt::{MqttClient, MqttControlMessage, MqttOutput},
    CommandEffect, ConsoleOutput, DaemonConfig as CoreDaemonConfig, Device, EitherOutput,
};
use r413d08_lib::{
    telemetry::{R413d08Snapshot, DEVICE_TYPE},
    tokio_async_safe_client::SafeClient,
};
use std::time::Duration;

struct RelayDevice<'a> {
    cli_connection: Option<&'a commandline::CliConnection>,
    connection_config: config::ConnectionConfig,
    client: Option<SafeClient>,
    mqtt_client: Option<MqttClient>,
    mqtt_config: device_daemon_core::MqttConfig,
    poll_interval: Duration,
}

#[async_trait]
impl Device<MqttControlMessage> for RelayDevice<'_> {
    type Snapshot = R413d08Snapshot;

    async fn connect(&mut self) -> Result<()> {
        let context =
            crate::connect_context(self.cli_connection, &self.connection_config, None).await?;
        self.client = Some(SafeClient::new(context));
        if let Some(mqtt) = &self.mqtt_client {
            if let Err(error) = mqtt
                .publish_daemon_poll_interval(self.poll_interval.as_secs())
                .await
            {
                log::warn!("Failed to publish daemon poll interval: {error:#}");
            }
        }
        Ok(())
    }

    async fn poll(&mut self) -> Result<R413d08Snapshot> {
        let states = self
            .client
            .as_ref()
            .context("Relay client is not connected")?
            .read_ports()
            .await
            .context("Failed to read relay status")?;
        Ok(R413d08Snapshot::from(&states))
    }

    async fn handle_command(
        &mut self,
        command: MqttControlMessage,
        connected: bool,
    ) -> Result<CommandEffect> {
        let Some(mqtt_client) = &self.mqtt_client else {
            return Ok(CommandEffect::Continue);
        };
        mqtt::handle_command(
            &self.mqtt_config,
            mqtt_client,
            self.client.as_ref(),
            command,
            connected,
            &mut self.poll_interval,
        )
        .await
    }

    fn poll_interval(&self) -> Option<Duration> {
        Some(self.poll_interval)
    }
}

pub async fn run(
    cli_connection: Option<&commandline::CliConnection>,
    config: &config::Config,
    poll_interval: Option<Duration>,
    output_mode: Option<commandline::DaemonOutput>,
    output_format: Option<commandline::OutputFormat>,
) -> Result<()> {
    let interval = poll_interval.unwrap_or(config.daemon.poll_interval);
    let output_format = output_format.unwrap_or(config.output.format);
    let use_mqtt = match output_mode {
        Some(commandline::DaemonOutput::Console) => false,
        Some(commandline::DaemonOutput::Mqtt) => true,
        None => config.output.mode == config::OutputMode::Mqtt,
    };

    let (output, mqtt_client, control_receiver) = if use_mqtt {
        let filter = format!("{}/command/#", config.mqtt.topic);
        let mut mqtt_output =
            MqttOutput::new(&config.mqtt, DEVICE_TYPE, output_format, Some(filter), true)
                .context("Failed to initialize shared MQTT output")?;
        let mqtt_client = mqtt_output.client();
        let control_receiver = if config.mqtt.allow_control || config.mqtt.allow_daemon_control {
            mqtt_output.take_control_receiver()
        } else {
            None
        };
        (
            EitherOutput::Second(mqtt_output),
            Some(mqtt_client),
            control_receiver,
        )
    } else {
        (
            EitherOutput::First(ConsoleOutput::new(output_format)),
            None,
            None,
        )
    };

    let device = RelayDevice {
        cli_connection,
        connection_config: config.connection.clone(),
        mqtt_config: config.mqtt.clone(),
        mqtt_client,
        client: None,
        poll_interval: interval,
    };

    device_daemon_core::run(
        device,
        output,
        control_receiver,
        CoreDaemonConfig {
            poll_interval: interval,
            operation_timeout: Some(config.connection.timeout),
            ..CoreDaemonConfig::default()
        },
    )
    .await
    .context("Shared relay daemon stopped with an error")
}

#[cfg(test)]
mod tests {
    use super::*;
    use r413d08_lib::protocol::PortStates;

    #[test]
    fn relay_snapshot_has_ordered_values_for_all_ports() {
        let states = PortStates::decode_from_holding_registers(&[1, 0, 1, 0, 1, 0, 1, 0]);
        let snapshot = R413d08Snapshot::from(&states);
        assert_eq!(
            snapshot.ports,
            ["open", "close", "open", "close", "open", "close", "open", "close"]
        );
    }
}
