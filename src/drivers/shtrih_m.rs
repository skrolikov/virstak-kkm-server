use crate::drivers::driver_trait::{DeviceDriver, DriverError, DriverInfo, DriverResult};
use crate::models::{
    Command, CommandResult, ConnectionParams, DeviceProtocol, DeviceStatus, ShtrihMConnectionParams,
};
use async_trait::async_trait;
use chrono::Utc;
use serde_json::json;

pub struct ShtrihMDriver {
    connected: bool,
    connection_params: Option<ShtrihMConnectionParams>,
}

impl ShtrihMDriver {
    pub fn new() -> Self {
        Self {
            connected: false,
            connection_params: None,
        }
    }

    fn validate_params(&self, params: &ConnectionParams) -> DriverResult<ShtrihMConnectionParams> {
        match params {
            ConnectionParams::ShtrihM(shtrih_params) => Ok(shtrih_params.clone()),
            _ => Err(DriverError::InvalidParameters(
                "Expected Shtrih-M connection parameters".to_string(),
            )),
        }
    }

    async fn execute_print_receipt(&mut self, params: serde_json::Value) -> DriverResult<CommandResult> {
        tracing::info!("Shtrih-M: Printing receipt with params: {:?}", params);
        tokio::time::sleep(tokio::time::Duration::from_millis(600)).await;

        let result_data = json!({
            "fiscal_document_number": 54321,
            "fiscal_document_attribute": 9876543210_u64,
            "fiscal_receipt_number": 23,
            "shift_number": 15,
            "receipt_datetime": Utc::now().to_rfc3339(),
            "total": params.get("total").and_then(|v| v.as_f64()).unwrap_or(0.0),
            "fn_number": "8888012300001234",
            "registration_number": "0009876543210987"
        });

        Ok(CommandResult::success(result_data, 600))
    }

    async fn execute_open_shift(&mut self, _params: serde_json::Value) -> DriverResult<CommandResult> {
        tracing::info!("Shtrih-M: Opening shift");
        tokio::time::sleep(tokio::time::Duration::from_millis(400)).await;

        let result_data = json!({
            "shift_number": 15,
            "shift_opened": true,
            "datetime": Utc::now().to_rfc3339()
        });

        Ok(CommandResult::success(result_data, 400))
    }

    async fn execute_close_shift(&mut self, _params: serde_json::Value) -> DriverResult<CommandResult> {
        tracing::info!("Shtrih-M: Closing shift");
        tokio::time::sleep(tokio::time::Duration::from_millis(2500)).await;

        let result_data = json!({
            "shift_number": 15,
            "shift_closed": true,
            "fiscal_document_number": 54322,
            "datetime": Utc::now().to_rfc3339()
        });

        Ok(CommandResult::success(result_data, 2500))
    }
}

#[async_trait]
impl DeviceDriver for ShtrihMDriver {
    fn get_info(&self) -> DriverInfo {
        DriverInfo {
            name: "Shtrih-M Driver".to_string(),
            version: "1.0.0".to_string(),
            manufacturer: "Shtrih-M".to_string(),
            supported_protocols: vec![DeviceProtocol::ShtrihM],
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
        matches!(protocol, DeviceProtocol::ShtrihM)
    }

    async fn connect(&mut self, params: &ConnectionParams) -> DriverResult<()> {
        let shtrih_params = self.validate_params(params)?;

        tracing::info!(
            "Shtrih-M: Connecting via {:?}",
            shtrih_params.connection_type
        );

        // TODO: Implement actual connection to Shtrih-M device
        tokio::time::sleep(tokio::time::Duration::from_millis(150)).await;

        self.connection_params = Some(shtrih_params);
        self.connected = true;

        tracing::info!("Shtrih-M: Connected successfully");
        Ok(())
    }

    async fn disconnect(&mut self) -> DriverResult<()> {
        if !self.connected {
            return Ok(());
        }

        tracing::info!("Shtrih-M: Disconnecting");
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

        self.connected = false;
        self.connection_params = None;

        tracing::info!("Shtrih-M: Disconnected");
        Ok(())
    }

    fn is_connected(&self) -> bool {
        self.connected
    }

    async fn execute_command(&mut self, command: &Command) -> DriverResult<CommandResult> {
        if !self.connected {
            return Err(DriverError::NotConnected);
        }

        let params = command.get_params();

        match command.command_type.as_str() {
            "print_receipt" => self.execute_print_receipt(params).await,
            "open_shift" => self.execute_open_shift(params).await,
            "close_shift" => self.execute_close_shift(params).await,
            "x_report" | "z_report" => self.execute_close_shift(params).await,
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

        Ok(DeviceStatus {
            device_id: String::new(),
            is_online: true,
            is_connected: self.connected,
            shift_opened: true,
            shift_number: Some(15),
            fiscal_mode: true,
            paper_present: true,
            errors: vec![],
            warnings: vec![],
            last_check_at: Utc::now(),
            additional_info: json!({
                "driver": "Shtrih-M"
            }),
        })
    }
}
