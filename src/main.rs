//! A command-line interface (CLI) application for controlling an R413D08
//! 8-channel relay module via Modbus RTU (Serial) or Modbus TCP.
//!
//! This tool allows reading relay statuses, controlling individual or all relays
//! using various modes (On, Off, Toggle, Latch, Momentary, Delay), and managing
//! the device's Modbus address. It uses the asynchronous client from `r413d08_lib`.

use anyhow::{Context, Result};
use clap::Parser;
use flexi_logger::{Logger, LoggerHandle};
use log::*;
use r413d08_lib::{protocol as proto, tokio_async_safe_client::SafeClient};
use std::{future::Future, ops::Deref, panic, time::Duration};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio_modbus::{client::Context as ModbusContext, Slave};

mod commandline;
mod daemon;
mod mqtt;

fn logging_init(loglevel: LevelFilter) -> LoggerHandle {
    let log_handle = Logger::try_with_env_or_str(loglevel.as_str())
        .expect("Cannot initialize logging")
        .start()
        .expect("Cannot start logging");

    panic::set_hook(Box::new(|panic_info| {
        let (filename, line, column) = panic_info
            .location()
            .map(|loc| (loc.file(), loc.line(), loc.column()))
            .unwrap_or(("<unknown>", 0, 0));
        let cause = panic_info
            .payload()
            .downcast_ref::<String>()
            .map(String::deref)
            .or_else(|| panic_info.payload().downcast_ref::<&str>().copied())
            .unwrap_or("<cause unknown>");

        error!(
            "Thread '{}' panicked at {}:{}:{}: {}",
            std::thread::current().name().unwrap_or("<unknown>"),
            filename,
            line,
            column,
            cause
        );
    }));
    log_handle
}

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
    connection: &commandline::CliConnection,
    address_override: Option<proto::Address>,
) -> Result<ModbusContext> {
    match connection {
        commandline::CliConnection::Tcp { address, slave, .. } => {
            let socket_addr = address
                .parse()
                .with_context(|| format!("Cannot parse TCP address '{address}'"))?;
            let slave = address_override.unwrap_or(*slave);
            trace!("Connecting via TCP to {socket_addr} slave {slave}...");
            tokio_modbus::client::tcp::connect_slave(socket_addr, Slave(*slave))
                .await
                .with_context(|| format!("Cannot open {socket_addr:?}"))
        }
        commandline::CliConnection::Rtu {
            device, address, ..
        } => {
            let address = address_override.unwrap_or(*address);
            trace!("Connecting via RTU to {device} address {address}");
            let builder = r413d08_lib::tokio_common::serial_port_builder(device);
            let serial =
                tokio::task::spawn_blocking(move || tokio_serial::SerialStream::open(&builder))
                    .await
                    .context("Failed while opening RTU device")?
                    .with_context(|| format!("Cannot open RTU device {device}"))?;

            Ok(tokio_modbus::client::rtu::attach_slave(
                serial,
                Slave(*address),
            ))
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = commandline::CliArgs::parse();

    let _log_handle = logging_init(args.verbose.log_level_filter());

    let command = match &args.connection {
        commandline::CliConnection::Tcp { command, .. }
        | commandline::CliConnection::Rtu { command, .. } => command,
    };

    if let commandline::CliCommands::Daemon {
        poll_interval,
        output,
    } = command
    {
        daemon::run(
            &args.connection,
            output.clone(),
            *poll_interval,
            args.timeout,
        )
        .await?;
        return Ok(());
    }

    let address_override = match &args.connection {
        commandline::CliConnection::Rtu { address, .. }
            if command == &commandline::CliCommands::QueryAddress =>
        {
            if !confirm_query_address().await? {
                return Ok(());
            }
            if address != &proto::Address::BROADCAST {
                info!("Ignore address {address} use broadcast address");
            }
            Some(proto::Address::BROADCAST)
        }
        _ => None,
    };
    let ctx = connect_context(&args.connection, address_override).await?;
    let client = SafeClient::new(ctx);

    match command {
        commandline::CliCommands::Daemon { .. } => unreachable!(),
        commandline::CliCommands::Status => {
            let rsp = with_timeout(args.timeout, client.read_ports())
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
            with_timeout(args.timeout, client.set_port_open(*relay))
                .await
                .with_context(|| format!("Failed to turn ON relay {}", **relay))?;
            print_line(format!("Relay {} turned ON", **relay)).await?;
        }
        commandline::CliCommands::AllOn => {
            with_timeout(args.timeout, client.set_all_open())
                .await
                .context("Failed to turn ALL relays ON")?;
            print_line("All relays turned ON").await?;
        }
        commandline::CliCommands::Off { relay } => {
            with_timeout(args.timeout, client.set_port_close(*relay))
                .await
                .with_context(|| format!("Failed to turn OFF relay {}", **relay))?;
            print_line(format!("Relay {} turned OFF", **relay)).await?;
        }
        commandline::CliCommands::AllOff => {
            with_timeout(args.timeout, client.set_all_close())
                .await
                .context("Failed to turn ALL relays OFF")?;
            print_line("All relays turned OFF").await?;
        }
        commandline::CliCommands::Toggle { relay } => {
            with_timeout(args.timeout, client.set_port_toggle(*relay))
                .await
                .with_context(|| format!("Failed to toggle relay {}", **relay))?;
            print_line(format!("Relay {} toggled", **relay)).await?;
        }
        commandline::CliCommands::Latch { relay } => {
            with_timeout(args.timeout, client.set_port_latch(*relay))
                .await
                .with_context(|| format!("Failed to latch relay {}", **relay))?;
            print_line(format!("Relay {} latched ON (others OFF)", **relay)).await?;
        }
        commandline::CliCommands::Momentary { relay } => {
            with_timeout(args.timeout, client.set_port_momentary(*relay))
                .await
                .with_context(|| format!("Failed to activate momentary relay {}", **relay))?;
            print_line(format!("Relay {} activated momentarily", **relay)).await?;
        }
        commandline::CliCommands::Delay { relay, delay } => {
            with_timeout(args.timeout, client.set_port_delay(*relay, *delay))
                .await
                .with_context(|| format!("Failed to set delay for relay {}", **relay))?;
            print_line(format!(
                "Relay {} activated with {} second delay before turning OFF",
                **relay, delay
            ))
            .await?;
        }
        commandline::CliCommands::QueryAddress => {
            let address = with_timeout(args.timeout, client.read_address())
                .await
                .context("Failed to query device address (ensure only one device is connected)")?;
            print_line(format!("Device responded with address: {address}")).await?;
        }
        commandline::CliCommands::SetAddress { address } => {
            with_timeout(args.timeout, client.set_address(*address))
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
