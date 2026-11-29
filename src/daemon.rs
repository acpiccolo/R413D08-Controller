use anyhow::{bail, Context, Result};
use log::{error, info, warn};
use r413d08_lib::tokio_async_safe_client::SafeClient;
use rumqttc::{Event, Incoming};
use std::time::Duration;

use crate::{commandline, mqtt};

const MAX_RECONNECT_DELAY: Duration = Duration::from_secs(30);

pub async fn run(
    connection: &commandline::CliConnection,
    output: commandline::DaemonOutput,
    interval: Duration,
    timeout: Duration,
) -> Result<()> {
    if interval.is_zero() {
        bail!("Polling interval must be greater than zero");
    }
    info!("Starting daemon mode: output={output:?}, interval={interval:?}");

    let (publisher, mqtt_task) = if let commandline::DaemonOutput::Mqtt { mqtt_config } = &output {
        let config = mqtt::MqttConfig::load(mqtt_config)
            .await
            .with_context(|| format!("Failed to load MQTT config file '{mqtt_config}'"))?;
        info!("Loaded MQTT config: {config:?}");
        let (publisher, mut event_loop) = config
            .create_client()
            .context("Failed to create MQTT client")?;
        let event_publisher = publisher.clone();
        let task = tokio::spawn(async move {
            loop {
                match event_loop.poll().await {
                    Ok(Event::Incoming(Incoming::ConnAck(_))) => {
                        info!("Connected to MQTT broker");
                        if let Err(error) =
                            event_publisher.publish_daemon_availability("online").await
                        {
                            warn!("{error}");
                        }
                        if let Err(error) = event_publisher
                            .publish_hardware_availability("unknown")
                            .await
                        {
                            warn!("{error}");
                        }
                    }
                    Ok(_) => {}
                    Err(error) => {
                        warn!("MQTT connection unavailable: {error}; retrying");
                        tokio::time::sleep(Duration::from_secs(1)).await;
                    }
                }
            }
        });
        (Some(publisher), Some(task))
    } else {
        (None, None)
    };

    let mut client: Option<SafeClient> = None;
    let mut reconnect_delay = Duration::from_secs(1);
    let ctrl_c = tokio::signal::ctrl_c();
    tokio::pin!(ctrl_c);

    loop {
        if client.is_none() {
            let connection_result =
                tokio::time::timeout(timeout, crate::connect_context(connection, None)).await;
            match connection_result {
                Ok(Ok(context)) => client = Some(SafeClient::new(context)),
                Ok(Err(error)) => {
                    error!("Hardware connection failed: {error:#}");
                    publish_hardware_availability(&publisher, "offline").await;
                }
                Err(_) => {
                    error!("Hardware connection timed out after {timeout:?}");
                    publish_hardware_availability(&publisher, "offline").await;
                }
            }
            if client.is_none() {
                let delay = reconnect_delay;
                reconnect_delay = (reconnect_delay * 2).min(MAX_RECONNECT_DELAY);
                tokio::select! {
                    result = &mut ctrl_c => {
                        result.context("Failed to listen for Ctrl-C")?;
                        break;
                    }
                    _ = tokio::time::sleep(delay) => {}
                }
                continue;
            }
        }

        let read_result = tokio::time::timeout(
            timeout,
            client
                .as_ref()
                .expect("client was just connected")
                .read_ports(),
        )
        .await;

        match read_result {
            Ok(Ok(states)) => {
                reconnect_delay = Duration::from_secs(1);
                if let Some(publisher) = &publisher {
                    if let Err(error) = publisher.publish_hardware_availability("online").await {
                        warn!("{error}");
                    }
                    if let Err(error) = publisher.publish_port_states(&states).await {
                        error!("{error:#}");
                    }
                } else {
                    println!("Relay Status: {states}");
                }
            }
            Ok(Err(error)) => {
                error!("Failed to read relay status: {error}");
                client = None;
                publish_hardware_availability(&publisher, "offline").await;
            }
            Err(_) => {
                error!("Reading relay status timed out after {timeout:?}");
                client = None;
                publish_hardware_availability(&publisher, "offline").await;
            }
        }

        let waiting = if client.is_some() {
            interval
        } else {
            let delay = reconnect_delay;
            reconnect_delay = (reconnect_delay * 2).min(MAX_RECONNECT_DELAY);
            delay
        };
        tokio::select! {
            result = &mut ctrl_c => {
                result.context("Failed to listen for Ctrl-C")?;
                break;
            }
            _ = tokio::time::sleep(waiting) => {}
        }
    }

    if let Some(publisher) = publisher {
        if let Err(error) = publisher.publish_daemon_availability("offline").await {
            warn!("{error}");
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
        if let Err(error) = publisher.disconnect().await {
            warn!("Failed to disconnect from MQTT broker cleanly: {error}");
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    if let Some(task) = mqtt_task {
        task.abort();
    }

    info!("Daemon stopped cleanly.");
    Ok(())
}

async fn publish_hardware_availability(publisher: &Option<mqtt::MqttPublisher>, status: &str) {
    if let Some(publisher) = publisher {
        if let Err(error) = publisher.publish_hardware_availability(status).await {
            warn!("{error}");
        }
    }
}
