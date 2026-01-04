use crate::drivers::driver_trait::{DeviceDriver, DriverError, DriverInfo, DriverResult};
use crate::drivers::fptr10_bindings::{
    Fptr10Library, LIBFPTR_MODEL_ATOL_AUTO, LIBFPTR_PORT_COM, LIBFPTR_PORT_TCPIP,
    LIBFPTR_PORT_USB, LIBFPTR_SETTING_BAUDRATE, LIBFPTR_SETTING_IPADDRESS,
    LIBFPTR_SETTING_IPPORT, LIBFPTR_SETTING_MODEL, LIBFPTR_SETTING_PORT,
    LIBFPTR_SETTING_ACCESS_PASSWORD, LIBFPTR_SETTING_USER_PASSWORD,
    LIBFPTR_SETTING_OFD_CHANNEL, LIBFPTR_PARAM_DATA_TYPE, LIBFPTR_PARAM_SERIAL_NUMBER,
    LIBFPTR_PARAM_MODEL_NAME, LIBFPTR_PARAM_SHIFT_STATE, LIBFPTR_PARAM_SHIFT_NUMBER,
    LIBFPTR_DT_STATUS, LIBFPTR_DT_SERIAL_NUMBER,
};
use crate::models::{
    AtolConnectionParams, Command, CommandResult, ConnectionParams, DeviceProtocol, DeviceStatus,
};
use async_trait::async_trait;
use chrono::Utc;
use serde_json::json;

pub struct AtolDriver {
    fptr: Option<Fptr10Library>,
    connection_params: Option<AtolConnectionParams>,
}

impl AtolDriver {
    pub fn new() -> Self {
        Self {
            fptr: None,
            connection_params: None,
        }
    }

    fn validate_params(&self, params: &ConnectionParams) -> DriverResult<AtolConnectionParams> {
        match params {
            ConnectionParams::Atol(atol_params) => Ok(atol_params.clone()),
            _ => Err(DriverError::InvalidParameters(
                "Expected Atol connection parameters".to_string(),
            )),
        }
    }
    
    fn check_connected(&self) -> bool {
        self.fptr.as_ref().map_or(false, |f| f.is_opened())
    }

    async fn execute_print_receipt(&mut self, params: serde_json::Value) -> DriverResult<CommandResult> {
        // TODO: Implement actual driver integration with fptr10.dll
        // This is a mock implementation
        
        tracing::info!("Atol: Printing receipt with params: {:?}", params);

        // Simulate processing time
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

        let result_data = json!({
            "fiscal_document_number": 12345,
            "fiscal_document_attribute": 3456789012_u64,
            "fiscal_receipt_number": 15,
            "shift_number": 42,
            "receipt_datetime": Utc::now().to_rfc3339(),
            "total": params.get("total").and_then(|v| v.as_f64()).unwrap_or(0.0),
            "fn_number": "9999078900004312",
            "registration_number": "0001234567891234",
            "qr_code": "t=20250104T1200&s=1500.00&fn=9999078900004312&i=12345&fp=3456789012&n=1"
        });

        Ok(CommandResult::success(result_data, 500))
    }

    async fn execute_open_shift(&mut self, _params: serde_json::Value) -> DriverResult<CommandResult> {
        tracing::info!("Atol: Opening shift");
        tokio::time::sleep(tokio::time::Duration::from_millis(300)).await;

        let result_data = json!({
            "shift_number": 42,
            "shift_opened": true,
            "datetime": Utc::now().to_rfc3339()
        });

        Ok(CommandResult::success(result_data, 300))
    }

    async fn execute_close_shift(&mut self, _params: serde_json::Value) -> DriverResult<CommandResult> {
        tracing::info!("Atol: Closing shift");
        tokio::time::sleep(tokio::time::Duration::from_millis(2000)).await;

        let result_data = json!({
            "shift_number": 42,
            "shift_closed": true,
            "fiscal_document_number": 12346,
            "datetime": Utc::now().to_rfc3339()
        });

        Ok(CommandResult::success(result_data, 2000))
    }

    async fn execute_x_report(&mut self, _params: serde_json::Value) -> DriverResult<CommandResult> {
        tracing::info!("Atol: Generating X-report");
        tokio::time::sleep(tokio::time::Duration::from_millis(1000)).await;

        let result_data = json!({
            "report_type": "x_report",
            "shift_number": 42,
            "datetime": Utc::now().to_rfc3339()
        });

        Ok(CommandResult::success(result_data, 1000))
    }

    async fn get_serial_number(&mut self) -> DriverResult<CommandResult> {
        tracing::info!("Atol: Getting serial number");
        
        let fptr = self.fptr.as_ref()
            .ok_or_else(|| DriverError::NotConnected)?;
        
        // Set data type parameter to query serial number
        fptr.set_param_int(LIBFPTR_PARAM_DATA_TYPE, LIBFPTR_DT_SERIAL_NUMBER as u32)
            .map_err(|e| DriverError::CommandError(format!("Failed to set data type: {}", e)))?;
        
        // Query data from device
        fptr.query_data()
            .map_err(|e| DriverError::CommandError(format!("Failed to query data: {}", e)))?;
        
        // Get serial number
        let serial_number = fptr.get_param_str(LIBFPTR_PARAM_SERIAL_NUMBER)
            .map_err(|e| DriverError::CommandError(format!("Failed to get serial number: {}", e)))?;
        
        let result_data = json!({
            "serial_number": serial_number,
            "model": self.connection_params.as_ref().map(|p| p.model.clone()).unwrap_or_default()
        });

        Ok(CommandResult::success(result_data, 200))
    }
}

#[async_trait]
impl DeviceDriver for AtolDriver {
    fn get_info(&self) -> DriverInfo {
        DriverInfo {
            name: "Atol Driver".to_string(),
            version: "1.0.0".to_string(),
            manufacturer: "Atol".to_string(),
            supported_protocols: vec![DeviceProtocol::Atol],
            supported_commands: vec![
                "print_receipt".to_string(),
                "open_shift".to_string(),
                "close_shift".to_string(),
                "x_report".to_string(),
                "z_report".to_string(),
                "cash_in".to_string(),
                "cash_out".to_string(),
                "get_status".to_string(),
                "get_serial_number".to_string(),
            ],
        }
    }

    fn supports_protocol(&self, protocol: &DeviceProtocol) -> bool {
        matches!(protocol, DeviceProtocol::Atol)
    }

    async fn connect(&mut self, params: &ConnectionParams) -> DriverResult<()> {
        let atol_params = self.validate_params(params)?;

        // Check if already connected with the same parameters
        if self.is_connected() {
            if let Some(current_params) = &self.connection_params {
                if current_params == &atol_params {
                    tracing::debug!("Atol: Already connected with the same parameters, reusing connection");
                    return Ok(());
                } else {
                    tracing::info!("Atol: Disconnecting to reconnect with new parameters");
                    self.disconnect().await?;
                }
            }
        }

        tracing::info!(
            "Atol: Connecting via {:?} (model: {})",
            atol_params.connection_type,
            atol_params.model
        );

        // Load fptr10.dll only if not already loaded
        let fptr = Fptr10Library::new()
            .map_err(|e| DriverError::DriverNotLoaded(e))?;
        
        // Configure model
        fptr.set_setting(LIBFPTR_SETTING_MODEL, &LIBFPTR_MODEL_ATOL_AUTO.to_string())
            .map_err(|e| DriverError::ConnectionError(format!("Failed to set model: {}", e)))?;
        
        // Configure connection type
        use crate::models::ConnectionType;
        match atol_params.connection_type {
            ConnectionType::Usb => {
                fptr.set_setting(LIBFPTR_SETTING_PORT, &LIBFPTR_PORT_USB.to_string())
                    .map_err(|e| DriverError::ConnectionError(format!("Failed to set port type: {}", e)))?;
                
                if let Some(usb_port) = &atol_params.usb_port {
                    if usb_port != "Автоматически" {
                        fptr.set_setting("UsbDevicePath", usb_port)
                            .map_err(|e| DriverError::ConnectionError(format!("Failed to set USB port: {}", e)))?;
                    }
                }
            }
            ConnectionType::Com => {
                fptr.set_setting(LIBFPTR_SETTING_PORT, &LIBFPTR_PORT_COM.to_string())
                    .map_err(|e| DriverError::ConnectionError(format!("Failed to set port type: {}", e)))?;
                
                if let Some(com_port) = &atol_params.com_port {
                    fptr.set_setting(LIBFPTR_SETTING_PORT, com_port)
                        .map_err(|e| DriverError::ConnectionError(format!("Failed to set COM port: {}", e)))?;
                }
                
                if let Some(com_speed) = atol_params.com_speed {
                    fptr.set_setting(LIBFPTR_SETTING_BAUDRATE, &com_speed.to_string())
                        .map_err(|e| DriverError::ConnectionError(format!("Failed to set baud rate: {}", e)))?;
                }
            }
            ConnectionType::Network => {
                fptr.set_setting(LIBFPTR_SETTING_PORT, &LIBFPTR_PORT_TCPIP.to_string())
                    .map_err(|e| DriverError::ConnectionError(format!("Failed to set port type: {}", e)))?;
                
                if let Some(ip_address) = &atol_params.ip_address {
                    fptr.set_setting(LIBFPTR_SETTING_IPADDRESS, ip_address)
                        .map_err(|e| DriverError::ConnectionError(format!("Failed to set IP address: {}", e)))?;
                }
                
                if let Some(ip_port) = atol_params.ip_port {
                    fptr.set_setting(LIBFPTR_SETTING_IPPORT, &ip_port.to_string())
                        .map_err(|e| DriverError::ConnectionError(format!("Failed to set IP port: {}", e)))?;
                }
            }
            ConnectionType::Bluetooth => {
                // TODO: Implement Bluetooth support
                return Err(DriverError::InvalidParameters(
                    "Bluetooth connection not yet supported".to_string()
                ));
            }
        }
        
        // Set passwords if provided
        if !atol_params.access_password.is_empty() {
            fptr.set_setting(LIBFPTR_SETTING_ACCESS_PASSWORD, &atol_params.access_password)
                .map_err(|e| DriverError::ConnectionError(format!("Failed to set access password: {}", e)))?;
        }
        
        fptr.set_setting(LIBFPTR_SETTING_USER_PASSWORD, &atol_params.admin_password.to_string())
            .map_err(|e| DriverError::ConnectionError(format!("Failed to set admin password: {}", e)))?;
        
        // Set OFD channel
        if atol_params.ofd_channel != "Автоматически" {
            fptr.set_setting(LIBFPTR_SETTING_OFD_CHANNEL, &atol_params.ofd_channel)
                .map_err(|e| DriverError::ConnectionError(format!("Failed to set OFD channel: {}", e)))?;
        }
        
        // Open connection
        fptr.open()
            .map_err(|e| DriverError::ConnectionError(format!("Failed to open connection: {}", e)))?;

        self.connection_params = Some(atol_params);
        self.fptr = Some(fptr);

        tracing::info!("Atol: Connected successfully");
        Ok(())
    }

    async fn disconnect(&mut self) -> DriverResult<()> {
        if let Some(fptr) = self.fptr.take() {
            tracing::info!("Atol: Disconnecting");
            
            fptr.close()
                .map_err(|e| DriverError::ConnectionError(format!("Failed to close connection: {}", e)))?;
            
            self.connection_params = None;
            tracing::info!("Atol: Disconnected");
        }
        
        Ok(())
    }

    fn is_connected(&self) -> bool {
        self.check_connected()
    }

    async fn execute_command(&mut self, command: &Command) -> DriverResult<CommandResult> {
        if !self.check_connected() {
            return Err(DriverError::NotConnected);
        }

        let params = command.get_params();

        match command.command_type.as_str() {
            "print_receipt" => self.execute_print_receipt(params).await,
            "open_shift" => self.execute_open_shift(params).await,
            "close_shift" => self.execute_close_shift(params).await,
            "x_report" => self.execute_x_report(params).await,
            "z_report" => self.execute_close_shift(params).await, // Z-report is similar to close shift
            "get_serial_number" => self.get_serial_number().await,
            cmd => Err(DriverError::CommandError(format!(
                "Unsupported command: {}",
                cmd
            ))),
        }
    }

    async fn get_device_status(&mut self) -> DriverResult<DeviceStatus> {
        if !self.check_connected() {
            return Err(DriverError::NotConnected);
        }

        let fptr = self.fptr.as_ref()
            .ok_or_else(|| DriverError::NotConnected)?;

        // Set data type parameter to query device status
        fptr.set_param_int(LIBFPTR_PARAM_DATA_TYPE, LIBFPTR_DT_STATUS as u32)
            .map_err(|e| DriverError::CommandError(format!("Failed to set data type: {}", e)))?;
        
        // Query data from device
        fptr.query_data()
            .map_err(|e| DriverError::CommandError(format!("Failed to query status: {}", e)))?;
        
        // Get shift state (0 - closed, 1 - opened, 2 - expired)
        let shift_state = fptr.get_param_int(LIBFPTR_PARAM_SHIFT_STATE)
            .unwrap_or(0);
        let shift_opened = shift_state == 1;
        
        // Get shift number
        let shift_number = fptr.get_param_int(LIBFPTR_PARAM_SHIFT_NUMBER).ok();
        
        // Get model name
        let model_name = fptr.get_param_str(LIBFPTR_PARAM_MODEL_NAME).ok();

        Ok(DeviceStatus {
            device_id: String::new(),
            is_online: true,
            is_connected: true,
            shift_opened,
            shift_number,
            fiscal_mode: true,
            paper_present: true, // TODO: Get from actual device
            errors: vec![],
            warnings: vec![],
            last_check_at: Utc::now(),
            additional_info: json!({
                "driver": "Atol DTO10",
                "model": model_name.unwrap_or_else(|| "Unknown".to_string())
            }),
        })
    }
}
