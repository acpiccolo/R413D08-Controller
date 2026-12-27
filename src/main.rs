//! A command-line interface (CLI) application for controlling an R413D08
//! 8-channel relay module via Modbus RTU over serial or Modbus TCP.
//!
//! This tool allows reading relay statuses, controlling individual or all relays
//! using various modes (On, Off, Toggle, Latch, Momentary, Delay), and managing
//! the device's Modbus address. It uses the asynchronous client from `r413d08_lib`.

use anyhow::{Context, Result};
use clap::Parser;
use device_daemon_core::service::ServiceAction as CoreServiceAction;
use log::*;
use r413d08_lib::{protocol as proto, telemetry::DEVICE_TYPE, tokio_async_safe_client::SafeClient};
use std::{future::Future, time::Duration};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio_modbus::{client::Context as ModbusContext, Slave};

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

async fn confirm_query_address() -> Result<bool> {
    print_line("Ensure ONLY ONE device is connected to the RS485 bus.").await?;
    let mut stdin = BufReader::new(tokio::io::stdin());

    loop {
        let mut stdout = tokio::io::stdout();
        stdout
            .write_all(b"Do you want to continue? [y/N] ")
            .await
            .context("Failed to write confirmation prompt")?;
        stdout
            .flush()
            .await
            .context("Failed to flush confirmation prompt")?;

        let mut response = String::new();
        if stdin
            .read_line(&mut response)
            .await
            .context("Failed to read user confirmation")?
            == 0
        {
            return Ok(false);
        }

        match response.trim().to_ascii_lowercase().as_str() {
            "y" | "yes" => return Ok(true),
            "" | "n" | "no" => return Ok(false),
            _ => print_line("Please answer y or n.").await?,
        }
    }
}

async fn with_timeout<T, E>(
    timeout: Duration,
    operation: impl Future<Output = std::result::Result<T, E>>,
) -> Result<T>
where
    E: std::error::Error + Send + Sync + 'static,
{
    tokio::time::timeout(timeout, operation)
        .await
        .with_context(|| format!("Modbus I/O timed out after {timeout:?}"))?
        .map_err(Into::into)
}

pub(crate) async fn connect_context(
    connection: Option<&commandline::CliConnection>,
    config: &config::ConnectionConfig,
    address_override: Option<proto::Address>,
) -> Result<ModbusContext> {
    match connection {
        Some(commandline::CliConnection::Tcp { address, slave, .. }) => {
            let address = address.as_deref().unwrap_or(&config.tcp.address);
            let slave = (*slave).unwrap_or(proto::Address::try_from(config.tcp.slave)?);
            let socket_addr = address
                .parse()
                .with_context(|| format!("Cannot parse TCP address '{address}'"))?;
            let slave = address_override.unwrap_or(slave);
            trace!("Connecting via TCP to {socket_addr} slave {slave}...");
            tokio_modbus::client::tcp::connect_slave(socket_addr, Slave(*slave))
                .await
                .with_context(|| format!("Cannot open {socket_addr:?}"))
        }
        Some(commandline::CliConnection::Serial {
            device, address, ..
        }) => {
            let device = device.as_deref().unwrap_or(&config.serial.device);
            let address = (*address).unwrap_or(proto::Address::try_from(config.serial.address)?);
            let address = address_override.unwrap_or(address);
            trace!("Connecting via serial (Modbus RTU) to {device} address {address}");
            let builder = r413d08_lib::tokio_common::serial_port_builder(device);
            let serial =
                tokio::task::spawn_blocking(move || tokio_serial::SerialStream::open(&builder))
                    .await
                    .context("Failed while opening serial port")?
                    .with_context(|| format!("Cannot open serial port {device}"))?;

            Ok(tokio_modbus::client::rtu::attach_slave(
                serial,
                Slave(*address),
            ))
        }
        Some(commandline::CliConnection::Service { .. }) => {
            anyhow::bail!("Service commands do not open a Modbus connection")
        }
        None => match config.mode {
            config::ConnectionMode::Tcp => {
                let socket_addr = config.tcp.address.parse().with_context(|| {
                    format!("Cannot parse TCP address '{}'", config.tcp.address)
                })?;
                let slave = address_override.unwrap_or(proto::Address::try_from(config.tcp.slave)?);
                trace!("Connecting via TCP to {socket_addr} slave {slave}...");
                tokio_modbus::client::tcp::connect_slave(socket_addr, Slave(*slave))
                    .await
                    .with_context(|| format!("Cannot open {socket_addr:?}"))
            }
            config::ConnectionMode::Serial => {
                let address =
                    address_override.unwrap_or(proto::Address::try_from(config.serial.address)?);
                let device = &config.serial.device;
                trace!("Connecting via serial (Modbus RTU) to {device} address {address}");
                let builder = r413d08_lib::tokio_common::serial_port_builder(device);
                let serial =
                    tokio::task::spawn_blocking(move || tokio_serial::SerialStream::open(&builder))
                        .await
                        .context("Failed while opening serial port")?
                        .with_context(|| format!("Cannot open serial port {device}"))?;

                Ok(tokio_modbus::client::rtu::attach_slave(
                    serial,
                    Slave(*address),
                ))
            }
        },
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = commandline::Args::parse();
    let _log_handle =
        device_daemon_core::logging::init_flexi_logger(args.verbose.log_level_filter())?;

    if let Some(commandline::CliConnection::Service { action }) = args.connection.as_ref() {
        let (core_action, options) = action.as_core_parts();
        if matches!(core_action, CoreServiceAction::Install) {
            config::Config::load(&args.config)?;
        }
        return device_daemon_core::service_cli::manage_configured_service(
            core_action,
            DEVICE_TYPE,
            options,
            &args.config,
            &[],
        );
    }

    let config = config::Config::load(&args.config)?;
    let timeout = args.timeout.unwrap_or(config.connection.timeout);
    let connection = args.connection.as_ref();
    let command = match connection {
        Some(commandline::CliConnection::Tcp { command, .. })
        | Some(commandline::CliConnection::Serial { command, .. }) => command.as_ref(),
        Some(commandline::CliConnection::Service { .. }) => unreachable!(),
        None => None,
    };

    if let Some(commandline::CliCommands::Daemon {
        poll_interval,
        format,
        output,
    }) = command
    {
        daemon::run(connection, &config, *poll_interval, output.clone(), *format).await?;
        return Ok(());
    }
    if let Some(commandline::CliCommands::Scan { max_address, force }) = command {
        scan::run(
            connection.context("A TCP or serial connection is required to scan")?,
            &config,
            *max_address,
            *force,
        )
        .await?;
        return Ok(());
    }
    if command.is_none() {
        daemon::run(connection, &config, None, None, None).await?;
        return Ok(());
    }

    let command = command.context("A command is required")?;
    let address_override = match (connection, command) {
        (
            Some(commandline::CliConnection::Serial { address, .. }),
            commandline::CliCommands::QueryAddress,
        ) => {
            if !confirm_query_address().await? {
                return Ok(());
            }
            let configured_address = (*address).unwrap_or(proto::Address::default());
            if configured_address != proto::Address::BROADCAST {
                info!("Ignore address {configured_address} use broadcast address");
            }
            Some(proto::Address::BROADCAST)
        }
        _ => None,
    };
    let ctx = connect_context(connection, &config.connection, address_override).await?;
    let client = SafeClient::new(ctx);

    match command {
        commandline::CliCommands::Daemon { .. } => unreachable!(),
        commandline::CliCommands::Scan { .. } => unreachable!(),
        commandline::CliCommands::Status => {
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
        commandline::CliCommands::On { relay } => {
            with_timeout(timeout, client.set_port_open(*relay))
                .await
                .with_context(|| format!("Failed to turn ON relay {}", **relay))?;
            print_line(format!("Relay {} turned ON", **relay)).await?;
        }
        commandline::CliCommands::AllOn => {
            with_timeout(timeout, client.set_all_open())
                .await
                .context("Failed to turn ALL relays ON")?;
            print_line("All relays turned ON").await?;
        }
        commandline::CliCommands::Off { relay } => {
            with_timeout(timeout, client.set_port_close(*relay))
                .await
                .with_context(|| format!("Failed to turn OFF relay {}", **relay))?;
            print_line(format!("Relay {} turned OFF", **relay)).await?;
        }
        commandline::CliCommands::AllOff => {
            with_timeout(timeout, client.set_all_close())
                .await
                .context("Failed to turn ALL relays OFF")?;
            print_line("All relays turned OFF").await?;
        }
        commandline::CliCommands::Toggle { relay } => {
            with_timeout(timeout, client.set_port_toggle(*relay))
                .await
                .with_context(|| format!("Failed to toggle relay {}", **relay))?;
            print_line(format!("Relay {} toggled", **relay)).await?;
        }
        commandline::CliCommands::Latch { relay } => {
            with_timeout(timeout, client.set_port_latch(*relay))
                .await
                .with_context(|| format!("Failed to latch relay {}", **relay))?;
            print_line(format!("Relay {} latched ON (others OFF)", **relay)).await?;
        }
        commandline::CliCommands::Momentary { relay } => {
            with_timeout(timeout, client.set_port_momentary(*relay))
                .await
                .with_context(|| format!("Failed to activate momentary relay {}", **relay))?;
            print_line(format!("Relay {} activated momentarily", **relay)).await?;
        }
        commandline::CliCommands::Delay { relay, delay } => {
            with_timeout(timeout, client.set_port_delay(*relay, *delay))
                .await
                .with_context(|| format!("Failed to set delay for relay {}", **relay))?;
            print_line(format!(
                "Relay {} activated with {} second delay before turning OFF",
                **relay, delay
            ))
            .await?;
        }
        commandline::CliCommands::QueryAddress => {
            let address = with_timeout(timeout, client.read_address())
                .await
                .context("Failed to query device address (ensure only one device is connected)")?;
            print_line(format!("Device responded with address: {address}")).await?;
        }
        commandline::CliCommands::SetAddress { address } => {
            with_timeout(timeout, client.set_address(*address))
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
