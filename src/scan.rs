use anyhow::{bail, Context, Result};
use async_trait::async_trait;
use device_daemon_core::{
    minimum_modbus_rtu_delay,
    scan::{self, AddressPlan, ConfigureResult, Parity, ScanProfile, SerialProbe, SerialSettings},
    tcp_scan::{self, TcpProbe, TcpScanProfile},
};
use r413d08_lib::{protocol::Address, tokio_async::R413D08, tokio_common::BAUD_RATE};
use std::time::Duration;
use tokio_modbus::{client::Context as ModbusContext, prelude::SlaveContext, Slave};

use crate::config;

pub async fn run(
    connection: &config::ResolvedConnection,
    config: &config::Config,
    max_address: u8,
    force: bool,
) -> Result<()> {
    if !(Address::MIN..=Address::MAX).contains(&max_address) {
        bail!(
            "Maximum scan address must be in range {}..={}, got {max_address}",
            Address::MIN,
            Address::MAX
        );
    }

    match connection {
        config::ResolvedConnection::Tcp { slave, .. } => {
            let default_address = *slave;
            if !confirm_single_device(force, "TCP endpoint").await? {
                println!("TCP scan aborted.");
                return Ok(());
            }
            scan_tcp(connection, &config.connection, default_address, max_address).await
        }
        config::ResolvedConnection::Serial {
            device, address, ..
        } => {
            let default_address = *address;
            if !confirm_single_device(force, "RS485 bus").await? {
                println!("Serial scan aborted.");
                return Ok(());
            }
            scan_serial(
                device,
                default_address,
                max_address,
                config.connection.timeout,
            )
            .await
        }
    }
}

async fn confirm_single_device(force: bool, target: &str) -> Result<bool> {
    if force {
        return Ok(true);
    }
    println!("Address scanning may use the Modbus broadcast address.");
    println!("Ensure only ONE R413D08 module is connected to this {target}.");
    scan::confirm_yes_no(
        "Do you want to continue? [y/N] ",
        Some("Please answer y or n. "),
    )
    .await
}

async fn scan_tcp(
    connection: &config::ResolvedConnection,
    config: &config::ConnectionConfig,
    default_address: Address,
    max_address: u8,
) -> Result<()> {
    let context = crate::connect_context(connection, config.timeout).await?;
    let profile = TcpScanProfile {
        default_address: Some(*default_address),
        broadcast_address: Some(0),
        addresses: (1..=max_address).collect(),
        operation_timeout: config.timeout,
        delay_between_probes: Duration::ZERO,
        stop_after_first_match: true,
    };
    let mut probe = R413TcpProbe { context };
    let (shutdown, signal_task) = scan::ctrl_c_shutdown();
    let result = tcp_scan::scan(&profile, &mut probe, shutdown).await;
    scan::stop_signal_task(signal_task).await;
    let report = result?;
    if report.cancelled {
        println!("TCP scan cancelled.");
    } else if let Some(found) = report.matches.first() {
        println!(
            "R413D08 found at Modbus address {} ({} addresses checked).",
            found.details, report.probes_attempted
        );
    } else {
        bail!("No R413D08 module responded at addresses 0..={max_address}.");
    }
    Ok(())
}

async fn scan_serial(
    device: &str,
    default_address: Address,
    max_address: u8,
    timeout: Duration,
) -> Result<()> {
    let serial = r413_serial_settings();
    let profile = ScanProfile {
        default_serial: serial,
        supported_serial: Vec::new(),
        addresses: AddressPlan::from_range(1, max_address, Some(*default_address), Some(0), &[]),
        operation_timeout: timeout,
        delay_between_probes: minimum_modbus_rtu_delay(BAUD_RATE)?,
        stop_after_first_match: true,
    };
    let mut probe = R413SerialProbe {
        device: device.to_owned(),
        context: None,
    };
    let (shutdown, signal_task) = scan::ctrl_c_shutdown();
    let result = scan::scan(&profile, &mut probe, shutdown).await;
    scan::stop_signal_task(signal_task).await;
    let report = result?;
    if report.cancelled {
        println!("Serial scan cancelled.");
    } else if let Some(found) = report.matches.first() {
        println!(
            "R413D08 found at Modbus address {} ({} addresses checked; serial settings 9600 8N1).",
            found.details, report.probes_attempted
        );
    } else {
        bail!("No R413D08 module responded on {device} at addresses 0..={max_address}.");
    }
    Ok(())
}

struct R413TcpProbe {
    context: ModbusContext,
}

#[async_trait]
impl TcpProbe for R413TcpProbe {
    type Match = Address;

    async fn probe(&mut self, address: u8) -> Result<Option<Self::Match>> {
        scan::print_probe_progress(format_args!("Checking Modbus address {address} ... "))?;
        self.context.set_slave(Slave(address));
        match R413D08::read_address(&mut self.context).await {
            Ok(device_address) => {
                println!("found device at address {device_address}.");
                Ok(Some(device_address))
            }
            Err(error) => {
                log::debug!("No R413D08 response at TCP address {address}: {error}");
                scan::print_no_response();
                Ok(None)
            }
        }
    }
}

struct R413SerialProbe {
    device: String,
    context: Option<ModbusContext>,
}

#[async_trait]
impl SerialProbe for R413SerialProbe {
    type Match = Address;

    async fn configure(&mut self, settings: SerialSettings) -> Result<ConfigureResult> {
        if settings != r413_serial_settings() {
            return Ok(ConfigureResult::Unsupported);
        }
        let Some(serial) = scan::open_serial_port(&self.device, settings).await? else {
            return Ok(ConfigureResult::Unsupported);
        };
        self.context = Some(tokio_modbus::client::rtu::attach_slave(serial, Slave(1)));
        Ok(ConfigureResult::Ready)
    }

    async fn probe(&mut self, address: u8) -> Result<Option<Self::Match>> {
        scan::print_probe_progress(format_args!("Checking Modbus address {address} ... "))?;
        let context = self
            .context
            .as_mut()
            .context("Serial scan transport is not configured")?;
        context.set_slave(Slave(address));
        match R413D08::read_address(context).await {
            Ok(device_address) => {
                println!("found device at address {device_address}.");
                Ok(Some(device_address))
            }
            Err(error) => {
                log::debug!("No R413D08 response at serial address {address}: {error}");
                scan::print_no_response();
                Ok(None)
            }
        }
    }
}

const fn r413_serial_settings() -> SerialSettings {
    SerialSettings::new(BAUD_RATE, Parity::None, 1)
}
