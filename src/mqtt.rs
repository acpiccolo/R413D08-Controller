use anyhow::{Context, Result};
use device_daemon_core::{
    mqtt::{
        parse_mqtt_set_payload, process_daemon_command, MqttClient, MqttCommandResult,
        MqttControlMessage, MqttOutput,
    },
    CommandEffect, MqttConfig, OutputFormat,
};
use r413d08_lib::{
    protocol::{Port, PortState},
    telemetry::DEVICE_TYPE,
    tokio_async_safe_client::SafeClient,
};
use std::time::Duration;
use tokio::sync::mpsc;

pub struct MqttSetup {
    pub output: MqttOutput,
    pub client: MqttClient,
    pub commands: Option<mpsc::Receiver<MqttControlMessage>>,
}

pub fn setup(config: &MqttConfig, format: OutputFormat) -> Result<MqttSetup> {
    let filter = Some(format!("{}/command/#", config.topic));
    let mut output = MqttOutput::new(config, DEVICE_TYPE, format, filter, true)?;
    let client = output.client();
    let commands = if config.allow_control || config.allow_daemon_control {
        output.take_control_receiver()
    } else {
        None
    };
    Ok(MqttSetup {
        output,
        client,
        commands,
    })
}

pub async fn handle_command(
    config: &MqttConfig,
    mqtt: &MqttClient,
    client: Option<&SafeClient>,
    message: MqttControlMessage,
    connected: bool,
    poll_interval: &mut Duration,
) -> Result<CommandEffect> {
    if let Some(command) = mqtt.command_name(&message.topic, "daemon") {
        return handle_daemon_control(config, mqtt, command, &message.payload, poll_interval).await;
    }

    if let Some(command) = mqtt.command_name(&message.topic, "device") {
        return handle_device_command(config, mqtt, client, command, &message.payload, connected)
            .await;
    }

    publish_result(
        mqtt,
        None,
        "unknown",
        "rejected",
        None,
        Some("unsupported command topic".to_owned()),
    )
    .await?;
    Ok(CommandEffect::Continue)
}

async fn handle_daemon_control(
    config: &MqttConfig,
    mqtt: &MqttClient,
    command: &str,
    payload: &[u8],
    poll_interval: &mut Duration,
) -> Result<CommandEffect> {
    let outcome = process_daemon_command(
        command,
        payload,
        config.allow_daemon_control,
        "daemon/",
        poll_interval,
    );
    if let Some(seconds) = outcome.poll_interval_secs {
        mqtt.publish_daemon_poll_interval(seconds).await?;
    }
    publish_result_message(mqtt, &outcome.result).await?;
    Ok(outcome.effect)
}

async fn handle_device_command(
    config: &MqttConfig,
    mqtt: &MqttClient,
    client: Option<&SafeClient>,
    command: &str,
    payload: &[u8],
    connected: bool,
) -> Result<CommandEffect> {
    let request = match parse_mqtt_set_payload(payload, "value") {
        Ok(request) => request,
        Err(error) => {
            publish_result(
                mqtt,
                None,
                &format!("device/{command}"),
                "rejected",
                None,
                Some(format!(
                    "payload must be a scalar value or JSON with a `value` field: {error:#}"
                )),
            )
            .await?;
            return Ok(CommandEffect::Continue);
        }
    };

    if !config.allow_control {
        publish_result(
            mqtt,
            request.request_id,
            &format!("device/{command}"),
            "rejected",
            None,
            Some("device control is disabled; set allow_control: true to enable it".to_owned()),
        )
        .await?;
        return Ok(CommandEffect::Continue);
    }
    if !connected {
        publish_result(
            mqtt,
            request.request_id,
            &format!("device/{command}"),
            "rejected",
            None,
            Some("relay controller is offline".to_owned()),
        )
        .await?;
        return Ok(CommandEffect::Continue);
    }

    let Some((port, state)) = parse_port_command(command, &request.value) else {
        publish_result(
            mqtt,
            request.request_id,
            &format!("device/{command}"),
            "rejected",
            None,
            Some("expected topic port/<0..7> and value open or close".to_owned()),
        )
        .await?;
        return Ok(CommandEffect::Continue);
    };
    let client = client.context("Connected relay client is unavailable")?;
    let result = match state {
        PortState::Open => client.set_port_open(port).await,
        PortState::Close => client.set_port_close(port).await,
    };
    match result {
        Ok(()) => {
            publish_result(
                mqtt,
                request.request_id,
                &format!("device/{command}"),
                "applied",
                None,
                None,
            )
            .await?;
            Ok(CommandEffect::Continue)
        }
        Err(error) => {
            publish_result(
                mqtt,
                request.request_id,
                &format!("device/{command}"),
                "failed",
                None,
                Some(format!("{error:#}")),
            )
            .await?;
            Ok(CommandEffect::Reconnect)
        }
    }
}

fn parse_port_command(command: &str, value: &str) -> Option<(Port, PortState)> {
    let port = command.strip_prefix("port/")?.parse::<u8>().ok()?;
    let port = Port::try_from(port).ok()?;
    let state = match value.trim().to_ascii_lowercase().as_str() {
        "open" => PortState::Open,
        "close" => PortState::Close,
        _ => return None,
    };
    Some((port, state))
}

async fn publish_result(
    mqtt: &MqttClient,
    request_id: Option<String>,
    command: &str,
    status: &str,
    poll_interval_secs: Option<u64>,
    error: Option<String>,
) -> Result<()> {
    publish_result_message(
        mqtt,
        &MqttCommandResult {
            request_id,
            command: command.to_owned(),
            status: status.to_owned(),
            poll_interval_secs,
            error,
        },
    )
    .await
}

async fn publish_result_message(mqtt: &MqttClient, result: &MqttCommandResult) -> Result<()> {
    mqtt.publish_command_result(result).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_port_commands_and_validates_relay_values() {
        assert_eq!(
            parse_port_command("port/3", "close"),
            Some((Port::try_from(3).unwrap(), PortState::Close))
        );
        assert!(parse_port_command("port/8", "open").is_none());
        assert!(parse_port_command("port/3", "toggle").is_none());
        assert!(parse_port_command("ports/3", "open").is_none());
    }
}
