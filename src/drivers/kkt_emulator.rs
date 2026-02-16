use crate::drivers::driver_trait::{DeviceDriver, DriverError, DriverInfo, DriverResult};
use crate::models::{
    Command, CommandResult, ConnectionParams, DeviceProtocol, DeviceStatus, KktEmulatorConnectionParams,
};
use async_trait::async_trait;
use chrono::Utc;
use serde_json::json;

pub struct KktEmulatorDriver {
    connected: bool,
    connection_params: Option<KktEmulatorConnectionParams>,
    shift_opened: bool,
    shift_number: u32,
    receipt_number: u32,
    document_number: u32,
}

impl KktEmulatorDriver {
    pub fn new() -> Self {
        Self {
            connected: false,
            connection_params: None,
            shift_opened: false,
            shift_number: 1,
            receipt_number: 0,
            document_number: 1000,
        }
    }

    fn validate_params(&self, params: &ConnectionParams) -> DriverResult<KktEmulatorConnectionParams> {
        match params {
            ConnectionParams::KktEmulator(emulator_params) => Ok(emulator_params.clone()),
            _ => Err(DriverError::InvalidParameters(
                "Expected KKT emulator connection parameters".to_string(),
            )),
        }
    }

    fn params(&self) -> DriverResult<&KktEmulatorConnectionParams> {
        self.connection_params
            .as_ref()
            .ok_or(DriverError::NotConnected)
    }

    async fn execute_open_shift(&mut self) -> DriverResult<CommandResult> {
        let start = std::time::Instant::now();
        self.shift_opened = true;
        self.document_number += 1;

        Ok(CommandResult::success(
            json!({
                "shift_number": self.shift_number,
                "shift_opened": true,
                "datetime": Utc::now().to_rfc3339(),
            }),
            start.elapsed().as_millis() as i64,
        ))
    }

    async fn execute_close_shift(&mut self) -> DriverResult<CommandResult> {
        let start = std::time::Instant::now();
        let already_closed = !self.shift_opened;
        self.shift_opened = false;
        self.document_number += 1;

        Ok(CommandResult::success(
            json!({
                "shift_number": self.shift_number,
                "shift_closed": true,
                "already_closed": already_closed,
                "fiscal_document_number": self.document_number,
                "datetime": Utc::now().to_rfc3339(),
            }),
            start.elapsed().as_millis() as i64,
        ))
    }

    async fn execute_print_receipt(&mut self, params: serde_json::Value) -> DriverResult<CommandResult> {
        let start = std::time::Instant::now();
        let p = self.params()?.clone();

        if !self.shift_opened {
            self.shift_opened = true;
        }

        self.receipt_number += 1;
        self.document_number += 1;
        let total = params.get("total").and_then(|v| v.as_f64()).unwrap_or(0.0);
        let fiscal_sign = format!("EM{:010}", self.document_number);
        let qr_code = format!(
            "t={}&s={:.2}&fn={}&i={}&fp={}&n=1",
            Utc::now().format("%Y%m%dT%H%M"),
            total,
            p.fn_number,
            self.document_number,
            fiscal_sign
        );

        Ok(CommandResult::success(
            json!({
                "fiscal_document_number": self.document_number,
                "fiscal_document_attribute": fiscal_sign,
                "fiscal_receipt_number": self.receipt_number,
                "shift_number": self.shift_number,
                "receipt_datetime": Utc::now().to_rfc3339(),
                "total": total,
                "fn_number": p.fn_number,
                "registration_number": p.registration_number,
                "serial_number": p.serial_number,
                "organization_name": p.organization_name,
                "organization_inn": p.organization_inn,
                "installation_address": p.installation_address,
                "installation_place": p.installation_place,
                "shop_email": p.shop_email,
                "ffd_version": p.ffd_version,
                "qr_code": qr_code,
                "emulator": true,
            }),
            start.elapsed().as_millis() as i64,
        ))
    }
}

#[async_trait]
impl DeviceDriver for KktEmulatorDriver {
    fn get_info(&self) -> DriverInfo {
        DriverInfo {
            name: "KKT Emulator Driver".to_string(),
            version: "1.0.0".to_string(),
            manufacturer: "Open KKM".to_string(),
            supported_protocols: vec![DeviceProtocol::KktEmulator],
            supported_commands: vec![
                "print_receipt".to_string(),
                "open_shift".to_string(),
                "close_shift".to_string(),
                "x_report".to_string(),
                "z_report".to_string(),
                "get_status".to_string(),
                "get_serial_number".to_string(),
            ],
        }
    }

    fn supports_protocol(&self, protocol: &DeviceProtocol) -> bool {
        matches!(protocol, DeviceProtocol::KktEmulator)
    }

    async fn connect(&mut self, params: &ConnectionParams) -> DriverResult<()> {
        let atol_like = self.validate_params(params)?;
        self.connection_params = Some(atol_like);
        self.connected = true;
        Ok(())
    }

    async fn disconnect(&mut self) -> DriverResult<()> {
        self.connected = false;
        self.connection_params = None;
        Ok(())
    }

    fn is_connected(&self) -> bool {
        self.connected
    }

    async fn execute_command(&mut self, command: &Command) -> DriverResult<CommandResult> {
        if !self.connected {
            return Err(DriverError::NotConnected);
        }

        match command.command_type.as_str() {
            "print_receipt" => self.execute_print_receipt(command.get_params()).await,
            "open_shift" => self.execute_open_shift().await,
            "close_shift" | "z_report" => self.execute_close_shift().await,
            "x_report" => Ok(CommandResult::success(
                json!({
                    "report_type": "x_report",
                    "shift_number": self.shift_number,
                    "shift_opened": self.shift_opened,
                    "datetime": Utc::now().to_rfc3339(),
                }),
                50,
            )),
            "get_serial_number" => {
                let p = self.params()?;
                Ok(CommandResult::success(
                    json!({
                        "serial_number": p.serial_number,
                        "model": "kkt_emulator",
                    }),
                    10,
                ))
            }
            cmd => Err(DriverError::CommandError(format!(
                "Unsupported command: {}",
                cmd
            ))),
        }
    }

    async fn get_device_status(&mut self) -> DriverResult<DeviceStatus> {
        if !self.connected {
            return Err(DriverError::NotConnected);
        }
        let p = self.params()?;
        Ok(DeviceStatus {
            device_id: String::new(),
            is_online: true,
            is_connected: true,
            shift_opened: self.shift_opened,
            shift_number: Some(self.shift_number),
            fiscal_mode: true,
            paper_present: true,
            errors: vec![],
            warnings: vec![],
            last_check_at: Utc::now(),
            additional_info: json!({
                "driver": "KKT Emulator",
                "model": "kkt_emulator",
                "organization": p.organization_name,
                "registration_number": p.registration_number,
            }),
        })
    }
}
