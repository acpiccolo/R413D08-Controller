use crate::{config, mqtt};
use anyhow::{Context, Result};
use async_trait::async_trait;
use device_daemon_core::{
    mqtt::{MqttClient, MqttControlMessage},
    CommandEffect, ConsoleOutput, DaemonConfig as CoreDaemonConfig, Device, EitherOutput,
    OutputFormat, OutputMode,
};
use r413d08_lib::{telemetry::R413d08Snapshot, tokio_async_safe_client::SafeClient};
use std::time::Duration;

struct RelayDevice<'a> {
    connection: config::ResolvedConnection,
    timeout: Duration,
    client: Option<SafeClient>,
    mqtt_client: Option<MqttClient>,
    mqtt_config: &'a device_daemon_core::MqttConfig,
    poll_interval: Duration,
}

#[async_trait]
impl Device<MqttControlMessage> for RelayDevice<'_> {
    type Snapshot = R413d08Snapshot;

    async fn connect(&mut self) -> Result<()> {
        let context = crate::connect_context(&self.connection, self.timeout).await?;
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
            self.mqtt_config,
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
    connection: &config::ResolvedConnection,
    config: &config::Config,
    poll_interval: Option<Duration>,
    output_mode: Option<OutputMode>,
    output_format: Option<OutputFormat>,
    no_json: bool,
) -> Result<()> {
    let interval = poll_interval.unwrap_or(config.daemon.poll_interval);
    let output_mode = output_mode.unwrap_or(config.output.mode);
    let output_format = output_format.unwrap_or(if no_json && output_mode == OutputMode::Console {
        OutputFormat::Individual
    } else {
        config.output.format
    });

    let (output, mqtt_client, control_receiver) = match output_mode {
        OutputMode::Console => (
            EitherOutput::First(ConsoleOutput::new(output_format)),
            None,
            None,
        ),
        OutputMode::Mqtt => {
            let setup = mqtt::setup(&config.mqtt, output_format)?;
            (
                EitherOutput::Second(setup.output),
                Some(setup.client),
                setup.commands,
            )
        }
    };

    let device = RelayDevice {
        connection: connection.clone(),
        timeout: config.connection.timeout,
        mqtt_config: &config.mqtt,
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
