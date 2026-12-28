//! A command-line interface (CLI) application for controlling an R413D08
//! 8-channel relay module via Modbus RTU over serial or Modbus TCP.
//!
//! This tool allows reading relay statuses, controlling individual or all relays
//! using various modes (On, Off, Toggle, Latch, Momentary, Delay), and managing
//! the device's Modbus address. It uses the asynchronous client from `r413d08_lib`.

use anyhow::{Context, Result};
use clap::Parser;
use device_daemon_core::modbus;
use log::*;
use r413d08_lib::{protocol as proto, telemetry::DEVICE_TYPE, tokio_async_safe_client::SafeClient};
use std::{future::Future, time::Duration};
use tokio::io::AsyncWriteExt;
use tokio_modbus::client::Context as ModbusContext;

mod commandline;
mod config;
mod daemon;
mod mqtt;
mod scan;

async fn print_line(line: impl AsRef<str>) -> Result<()> {
    let mut stdout = tokio::io::stdout();
    stdout
        .write_all(format!("{}\n", line.as_ref()).as_bytes())
        .await
        .context("Failed to write to stdout")?;
    stdout.flush().await.context("Failed to flush stdout")
}

async fn with_timeout<T, E>(
    timeout: Duration,
    operation: impl Future<Output = std::result::Result<T, E>>,
) -> Result<T>
where
    E: std::error::Error + Send + Sync + 'static,
{
    modbus::with_operation_timeout(timeout, operation).await
}

pub(crate) async fn connect_context(
    connection: &config::ResolvedConnection,
    timeout: Duration,
) -> Result<ModbusContext> {
    match connection {
        config::ResolvedConnection::Tcp { address, slave } => {
            trace!("Connecting via TCP to {address} slave {slave}...");
            modbus::connect_tcp(*address, **slave, timeout).await
        }
        config::ResolvedConnection::Serial {
            device,
            baud_rate,
            address,
            ..
        } => {
            trace!("Connecting via serial (Modbus RTU) to {device} address {address}");
            let settings = device_daemon_core::scan::SerialSettings::new(
                *baud_rate,
                device_daemon_core::scan::Parity::None,
                1,
            );
            modbus::connect_rtu(device, settings, **address, timeout).await
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let mut args = commandline::Args::parse();
    let _log_handle =
        device_daemon_core::logging::init_flexi_logger(args.verbose.log_level_filter())?;

    if let Some(commandline::Connection::Service { action }) = args.connection.as_ref() {
        return device_daemon_core::service_cli::handle_service_command(
            action,
            DEVICE_TYPE,
            &args.config,
            &[],
            |path| {
                config::Config::load(path)?;
                Ok(())
            },
        );
    }

    let config = config::Config::load(&args.config)?;
    let timeout = args.timeout.unwrap_or(config.connection.timeout);
    let (mut connection, command) = config.resolve_connection(args.connection.take())?;

    if let Some(commandline::Commands::Daemon {
        poll_interval,
        format,
        output_mode,
    }) = command.as_ref()
    {
        daemon::run(
            &connection,
            &config,
            *poll_interval,
            *output_mode,
            *format,
            args.no_json,
        )
        .await?;
        return Ok(());
    }
    if let Some(commandline::Commands::Scan { max_address, force }) = command.as_ref() {
        scan::run(&connection, &config, *max_address, *force).await?;
        return Ok(());
    }
    if command.is_none() {
        daemon::run(&connection, &config, None, None, None, args.no_json).await?;
        return Ok(());
    }

    let command = command.context("A command is required")?;
    if matches!(&command, commandline::Commands::QueryAddress) {
        if let config::ResolvedConnection::Serial { address, .. } = &mut connection {
            if !device_daemon_core::prompt::confirm_yes_no(
                "Ensure ONLY ONE device is connected to the RS485 bus.\nDo you want to continue? [y/N] ",
                Some("Please answer y or n.\n"),
            )
            .await?
            {
                return Ok(());
            }
            if *address != proto::Address::BROADCAST {
                info!("Ignore address {address} use broadcast address");
                *address = proto::Address::BROADCAST;
            }
        }
    }
    let ctx = connect_context(&connection, timeout).await?;
    let client = SafeClient::new(ctx);

    match command {
        commandline::Commands::Daemon { .. } => unreachable!(),
        commandline::Commands::Scan { .. } => unreachable!(),
        commandline::Commands::Status => {
            let rsp = with_timeout(timeout, client.read_ports())
                .await
                .context("Failed to read port status")?;
            print_line("Relay Status:").await?;
            for (idx, state) in rsp.iter().enumerate() {
                print_line(format!(
                    "  Relay {}: {}",
                    idx,
                    if state == &proto::PortState::Close {
                        "OFF"
                    } else {
                        "ON"
                    }
                ))
                .await?;
            }
        }
        commandline::Commands::On { relay } => {
            with_timeout(timeout, client.set_port_open(relay))
                .await
                .with_context(|| format!("Failed to turn ON relay {}", *relay))?;
            print_line(format!("Relay {} turned ON", *relay)).await?;
        }
        commandline::Commands::AllOn => {
            with_timeout(timeout, client.set_all_open())
                .await
                .context("Failed to turn ALL relays ON")?;
            print_line("All relays turned ON").await?;
        }
        commandline::Commands::Off { relay } => {
            with_timeout(timeout, client.set_port_close(relay))
                .await
                .with_context(|| format!("Failed to turn OFF relay {}", *relay))?;
            print_line(format!("Relay {} turned OFF", *relay)).await?;
        }
        commandline::Commands::AllOff => {
            with_timeout(timeout, client.set_all_close())
                .await
                .context("Failed to turn ALL relays OFF")?;
            print_line("All relays turned OFF").await?;
        }
        commandline::Commands::Toggle { relay } => {
            with_timeout(timeout, client.set_port_toggle(relay))
                .await
                .with_context(|| format!("Failed to toggle relay {}", *relay))?;
            print_line(format!("Relay {} toggled", *relay)).await?;
        }
        commandline::Commands::Latch { relay } => {
            with_timeout(timeout, client.set_port_latch(relay))
                .await
                .with_context(|| format!("Failed to latch relay {}", *relay))?;
            print_line(format!("Relay {} latched ON (others OFF)", *relay)).await?;
        }
        commandline::Commands::Momentary { relay } => {
            with_timeout(timeout, client.set_port_momentary(relay))
                .await
                .with_context(|| format!("Failed to activate momentary relay {}", *relay))?;
            print_line(format!("Relay {} activated momentarily", *relay)).await?;
        }
        commandline::Commands::Delay { relay, delay } => {
            with_timeout(timeout, client.set_port_delay(relay, delay))
                .await
                .with_context(|| format!("Failed to set delay for relay {}", *relay))?;
            print_line(format!(
                "Relay {} activated with {} second delay before turning OFF",
                *relay, delay
            ))
            .await?;
        }
        commandline::Commands::QueryAddress => {
            let address = with_timeout(timeout, client.read_address())
                .await
                .context("Failed to query device address (ensure only one device is connected)")?;
            print_line(format!("Device responded with address: {address}")).await?;
        }
        commandline::Commands::SetAddress { address } => {
            with_timeout(timeout, client.set_address(address))
                .await
                .with_context(|| format!("Failed to set new Modbus address to {address}"))?;
            print_line(format!(
                "Successfully sent command to set Modbus address to {address}. \
                 Remember to use this new address for future communication."
            ))
            .await?;
        }
    }

    Ok(())
}
