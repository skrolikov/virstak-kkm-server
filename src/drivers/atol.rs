use crate::drivers::driver_trait::{DeviceDriver, DriverError, DriverInfo, DriverResult};
use crate::drivers::fptr10_bindings::{
    Fptr10Library, LIBFPTR_MODEL_ATOL_AUTO, LIBFPTR_PORT_COM, LIBFPTR_PORT_TCPIP,
    LIBFPTR_PORT_USB, LIBFPTR_SETTING_BAUDRATE, LIBFPTR_SETTING_IPADDRESS,
    LIBFPTR_SETTING_IPPORT, LIBFPTR_SETTING_MODEL, LIBFPTR_SETTING_PORT,
    LIBFPTR_SETTING_ACCESS_PASSWORD, LIBFPTR_SETTING_USER_PASSWORD,
    LIBFPTR_SETTING_OFD_CHANNEL, LIBFPTR_PARAM_DATA_TYPE, LIBFPTR_PARAM_SERIAL_NUMBER,
    LIBFPTR_PARAM_MODEL_NAME, LIBFPTR_PARAM_SHIFT_STATE, LIBFPTR_PARAM_SHIFT_NUMBER,
    LIBFPTR_PARAM_DOCUMENT_NUMBER, LIBFPTR_PARAM_REPORT_TYPE,
    LIBFPTR_PARAM_RECEIPT_TYPE, LIBFPTR_PARAM_COMMODITY_NAME, LIBFPTR_PARAM_QUANTITY,
    LIBFPTR_PARAM_PRICE, LIBFPTR_PARAM_TAX_TYPE, LIBFPTR_PARAM_PAYMENT_TYPE,
    LIBFPTR_PARAM_PAYMENT_SUM, LIBFPTR_PARAM_PAYMENT_METHOD_TYPE, LIBFPTR_PARAM_PAYMENT_OBJECT,
    LIBFPTR_PARAM_RECEIPT_NUMBER, LIBFPTR_PARAM_FISCAL_SIGN, LIBFPTR_PARAM_FN_NUMBER,
    LIBFPTR_PARAM_REGISTRATION_NUMBER,
    LIBFPTR_DT_STATUS, LIBFPTR_DT_SERIAL_NUMBER,
    LIBFPTR_RT_CLOSE_SHIFT, LIBFPTR_RT_X, LIBFPTR_RT_SELL,
    LIBFPTR_PT_CASH, LIBFPTR_PT_ELECTRONICALLY,
    LIBFPTR_TAX_NO, LIBFPTR_TAX_VAT0, LIBFPTR_TAX_VAT10, LIBFPTR_TAX_VAT20,
    LIBFPTR_TAX_VAT22, LIBFPTR_TAX_VAT10_110, LIBFPTR_TAX_VAT20_120,
    LIBFPTR_TAX_VAT22_122,
    LIBFPTR_PMT_FULL_PAYMENT, LIBFPTR_PMT_PREPAYMENT, LIBFPTR_PMT_ADVANCE,
    LIBFPTR_PMT_CREDIT, LIBFPTR_PMT_PARTIAL_PAYMENT, LIBFPTR_PMT_CREDIT_PAYMENT,
    LIBFPTR_PO_COMMODITY, LIBFPTR_PO_SERVICE, LIBFPTR_PO_JOB,
    LIBFPTR_PO_GAMBLING_BET, LIBFPTR_PO_GAMBLING_PRIZE, LIBFPTR_PO_LOTTERY_BET,
    LIBFPTR_PO_LOTTERY_PRIZE, LIBFPTR_PO_INTELLECTUAL_ACTIVITY, LIBFPTR_PO_PAYMENT,
    LIBFPTR_PO_AGENT_COMMISSION, LIBFPTR_PO_COMPOSITE, LIBFPTR_PO_ANOTHER,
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
        tracing::info!("Atol: Printing receipt with params: {:?}", params);
        
        let fptr = self.fptr.as_ref()
            .ok_or_else(|| DriverError::NotConnected)?;
        
        let start_time = std::time::Instant::now();
        
        let items = params.get("items")
            .and_then(|v| v.as_array())
            .ok_or_else(|| DriverError::InvalidParameters("Missing or invalid 'items' array".to_string()))?;
        
        let total = params.get("total")
            .and_then(|v| v.as_f64())
            .ok_or_else(|| DriverError::InvalidParameters("Missing or invalid 'total'".to_string()))?;
        
        let payment_type_str = params.get("payment_type")
            .and_then(|v| v.as_str())
            .unwrap_or("card");
        
        let payment_type = match payment_type_str {
            "cash" => LIBFPTR_PT_CASH,
            "card" | "electronically" => LIBFPTR_PT_ELECTRONICALLY,
            _ => LIBFPTR_PT_ELECTRONICALLY,
        };
        
        fptr.set_param_int(LIBFPTR_PARAM_RECEIPT_TYPE, LIBFPTR_RT_SELL as u32)
            .map_err(|e| DriverError::CommandError(format!("Failed to set receipt type: {}", e)))?;
        
        fptr.open_receipt()
            .map_err(|e| DriverError::CommandError(format!("Failed to open receipt: {}", e)))?;
        
        for (index, item) in items.iter().enumerate() {
            let name = item.get("name")
                .and_then(|v| v.as_str())
                .ok_or_else(|| DriverError::InvalidParameters(format!("Item {}: missing 'name'", index)))?;
            
            let quantity = item.get("quantity")
                .and_then(|v| v.as_f64())
                .ok_or_else(|| DriverError::InvalidParameters(format!("Item {}: missing 'quantity'", index)))?;
            
            let price = item.get("price")
                .and_then(|v| v.as_f64())
                .ok_or_else(|| DriverError::InvalidParameters(format!("Item {}: missing 'price'", index)))?;
            
            let vat_type_str = item.get("vat_type")
                .and_then(|v| v.as_str())
                .unwrap_or("vat20");
            
            let vat_type = match vat_type_str {
                "vat0" => LIBFPTR_TAX_VAT0,
                "vat10" => LIBFPTR_TAX_VAT10,
                "vat20" => LIBFPTR_TAX_VAT20,
                "vat22" => LIBFPTR_TAX_VAT22,
                "vat10_110" => LIBFPTR_TAX_VAT10_110,
                "vat20_120" => LIBFPTR_TAX_VAT20_120,
                "vat22_122" => LIBFPTR_TAX_VAT22_122,
                "no_vat" => LIBFPTR_TAX_NO,
                _ => LIBFPTR_TAX_VAT22,
            };
            
            let payment_method_type_str = item.get("payment_method_type")
                .and_then(|v| v.as_str())
                .unwrap_or("full_payment");
            
            let payment_method_type = match payment_method_type_str {
                "full_payment" => LIBFPTR_PMT_FULL_PAYMENT,
                "prepayment" => LIBFPTR_PMT_PREPAYMENT,
                "advance" => LIBFPTR_PMT_ADVANCE,
                "credit" => LIBFPTR_PMT_CREDIT,
                "partial_payment" => LIBFPTR_PMT_PARTIAL_PAYMENT,
                "credit_payment" => LIBFPTR_PMT_CREDIT_PAYMENT,
                _ => LIBFPTR_PMT_FULL_PAYMENT,
            };
            
            let payment_object_str = item.get("payment_object")
                .and_then(|v| v.as_str())
                .unwrap_or("commodity");
            
            let payment_object = match payment_object_str {
                "commodity" => LIBFPTR_PO_COMMODITY,
                "service" => LIBFPTR_PO_SERVICE,
                "job" => LIBFPTR_PO_JOB,
                "gambling_bet" => LIBFPTR_PO_GAMBLING_BET,
                "gambling_prize" => LIBFPTR_PO_GAMBLING_PRIZE,
                "lottery_bet" => LIBFPTR_PO_LOTTERY_BET,
                "lottery_prize" => LIBFPTR_PO_LOTTERY_PRIZE,
                "intellectual_activity" => LIBFPTR_PO_INTELLECTUAL_ACTIVITY,
                "payment" => LIBFPTR_PO_PAYMENT,
                "agent_commission" => LIBFPTR_PO_AGENT_COMMISSION,
                "composite" => LIBFPTR_PO_COMPOSITE,
                "another" => LIBFPTR_PO_ANOTHER,
                _ => LIBFPTR_PO_COMMODITY,
            };
            
            fptr.set_param_str(LIBFPTR_PARAM_COMMODITY_NAME, name)
                .map_err(|e| DriverError::CommandError(format!("Failed to set commodity name: {}", e)))?;
            
            fptr.set_param_double(LIBFPTR_PARAM_QUANTITY, quantity)
                .map_err(|e| DriverError::CommandError(format!("Failed to set quantity: {}", e)))?;
            
            fptr.set_param_double(LIBFPTR_PARAM_PRICE, price)
                .map_err(|e| DriverError::CommandError(format!("Failed to set price: {}", e)))?;
            
            fptr.set_param_int(LIBFPTR_PARAM_TAX_TYPE, vat_type as u32)
                .map_err(|e| DriverError::CommandError(format!("Failed to set tax type: {}", e)))?;
            
            fptr.set_param_int(LIBFPTR_PARAM_PAYMENT_METHOD_TYPE, payment_method_type as u32)
                .map_err(|e| DriverError::CommandError(format!("Failed to set payment method type: {}", e)))?;
            
            fptr.set_param_int(LIBFPTR_PARAM_PAYMENT_OBJECT, payment_object as u32)
                .map_err(|e| DriverError::CommandError(format!("Failed to set payment object: {}", e)))?;
            
            fptr.registration()
                .map_err(|e| DriverError::CommandError(format!("Failed to register item: {}", e)))?;
        }
        
        fptr.set_param_int(LIBFPTR_PARAM_PAYMENT_TYPE, payment_type as u32)
            .map_err(|e| DriverError::CommandError(format!("Failed to set payment type: {}", e)))?;
        
        fptr.set_param_double(LIBFPTR_PARAM_PAYMENT_SUM, total)
            .map_err(|e| DriverError::CommandError(format!("Failed to set payment sum: {}", e)))?;
        
        fptr.payment()
            .map_err(|e| DriverError::CommandError(format!("Failed to process payment: {}", e)))?;
        
        fptr.close_receipt()
            .map_err(|e| DriverError::CommandError(format!("Failed to close receipt: {}", e)))?;
        
        let fiscal_document_number = fptr.get_param_int(LIBFPTR_PARAM_DOCUMENT_NUMBER)
            .map_err(|e| DriverError::CommandError(format!("Failed to get document number: {}", e)))?;
        
        let fiscal_sign = fptr.get_param_int(LIBFPTR_PARAM_FISCAL_SIGN)
            .map_err(|e| DriverError::CommandError(format!("Failed to get fiscal sign: {}", e)))?;
        
        let receipt_number = fptr.get_param_int(LIBFPTR_PARAM_RECEIPT_NUMBER)
            .map_err(|e| DriverError::CommandError(format!("Failed to get receipt number: {}", e)))?;
        
        fptr.set_param_int(LIBFPTR_PARAM_DATA_TYPE, LIBFPTR_DT_STATUS as u32)
            .map_err(|e| DriverError::CommandError(format!("Failed to set data type: {}", e)))?;
        
        fptr.query_data()
            .map_err(|e| DriverError::CommandError(format!("Failed to query status: {}", e)))?;
        
        let shift_number = fptr.get_param_int(LIBFPTR_PARAM_SHIFT_NUMBER)
            .map_err(|e| DriverError::CommandError(format!("Failed to get shift number: {}", e)))?;
        
        let fn_number = fptr.get_param_str(LIBFPTR_PARAM_FN_NUMBER).ok();
        let registration_number = fptr.get_param_str(LIBFPTR_PARAM_REGISTRATION_NUMBER).ok();
        
        let execution_time = start_time.elapsed().as_millis() as i64;
        
        let qr_code = if let Some(fn_num) = fn_number.as_ref() {
            format!("t={}&s={:.2}&fn={}&i={}&fp={}&n=1",
                Utc::now().format("%Y%m%dT%H%M"),
                total,
                fn_num,
                fiscal_document_number,
                fiscal_sign
            )
        } else {
            String::new()
        };
        
        let result_data = json!({
            "fiscal_document_number": fiscal_document_number,
            "fiscal_document_attribute": fiscal_sign,
            "fiscal_receipt_number": receipt_number,
            "shift_number": shift_number,
            "receipt_datetime": Utc::now().to_rfc3339(),
            "total": total,
            "fn_number": fn_number.unwrap_or_else(|| String::new()),
            "registration_number": registration_number.unwrap_or_else(|| String::new()),
            "qr_code": qr_code
        });

        Ok(CommandResult::success(result_data, execution_time))
    }

    async fn execute_open_shift(&mut self, _params: serde_json::Value) -> DriverResult<CommandResult> {
        tracing::info!("Atol: Opening shift");
        
        let fptr = self.fptr.as_ref()
            .ok_or_else(|| DriverError::NotConnected)?;
        
        let start_time = std::time::Instant::now();
        
        fptr.open_shift()
            .map_err(|e| DriverError::CommandError(format!("Failed to open shift: {}", e)))?;
        
        fptr.set_param_int(LIBFPTR_PARAM_DATA_TYPE, LIBFPTR_DT_STATUS as u32)
            .map_err(|e| DriverError::CommandError(format!("Failed to set data type: {}", e)))?;
        
        fptr.query_data()
            .map_err(|e| DriverError::CommandError(format!("Failed to query status: {}", e)))?;
        
        let shift_number = fptr.get_param_int(LIBFPTR_PARAM_SHIFT_NUMBER)
            .map_err(|e| DriverError::CommandError(format!("Failed to get shift number: {}", e)))?;
        
        let execution_time = start_time.elapsed().as_millis() as i64;
        
        let result_data = json!({
            "shift_number": shift_number,
            "shift_opened": true,
            "datetime": Utc::now().to_rfc3339()
        });

        Ok(CommandResult::success(result_data, execution_time))
    }

    async fn execute_close_shift(&mut self, _params: serde_json::Value) -> DriverResult<CommandResult> {
        tracing::info!("Atol: Closing shift");
        
        let fptr = self.fptr.as_ref()
            .ok_or_else(|| DriverError::NotConnected)?;
        
        let start_time = std::time::Instant::now();
        
        fptr.set_param_int(LIBFPTR_PARAM_REPORT_TYPE, LIBFPTR_RT_CLOSE_SHIFT as u32)
            .map_err(|e| DriverError::CommandError(format!("Failed to set report type: {}", e)))?;
        
        fptr.report()
            .map_err(|e| DriverError::CommandError(format!("Failed to close shift: {}", e)))?;
        
        let fiscal_document_number = fptr.get_param_int(LIBFPTR_PARAM_DOCUMENT_NUMBER)
            .map_err(|e| DriverError::CommandError(format!("Failed to get document number: {}", e)))?;
        
        fptr.set_param_int(LIBFPTR_PARAM_DATA_TYPE, LIBFPTR_DT_STATUS as u32)
            .map_err(|e| DriverError::CommandError(format!("Failed to set data type: {}", e)))?;
        
        fptr.query_data()
            .map_err(|e| DriverError::CommandError(format!("Failed to query status: {}", e)))?;
        
        let shift_number = fptr.get_param_int(LIBFPTR_PARAM_SHIFT_NUMBER)
            .map_err(|e| DriverError::CommandError(format!("Failed to get shift number: {}", e)))?;
        
        let execution_time = start_time.elapsed().as_millis() as i64;
        
        let result_data = json!({
            "shift_number": shift_number,
            "shift_closed": true,
            "fiscal_document_number": fiscal_document_number,
            "datetime": Utc::now().to_rfc3339()
        });

        Ok(CommandResult::success(result_data, execution_time))
    }

    async fn execute_x_report(&mut self, _params: serde_json::Value) -> DriverResult<CommandResult> {
        tracing::info!("Atol: Generating X-report");
        
        let fptr = self.fptr.as_ref()
            .ok_or_else(|| DriverError::NotConnected)?;
        
        let start_time = std::time::Instant::now();
        
        fptr.set_param_int(LIBFPTR_PARAM_REPORT_TYPE, LIBFPTR_RT_X as u32)
            .map_err(|e| DriverError::CommandError(format!("Failed to set report type: {}", e)))?;
        
        fptr.report()
            .map_err(|e| DriverError::CommandError(format!("Failed to generate X-report: {}", e)))?;
        
        fptr.set_param_int(LIBFPTR_PARAM_DATA_TYPE, LIBFPTR_DT_STATUS as u32)
            .map_err(|e| DriverError::CommandError(format!("Failed to set data type: {}", e)))?;
        
        fptr.query_data()
            .map_err(|e| DriverError::CommandError(format!("Failed to query status: {}", e)))?;
        
        let shift_number = fptr.get_param_int(LIBFPTR_PARAM_SHIFT_NUMBER)
            .map_err(|e| DriverError::CommandError(format!("Failed to get shift number: {}", e)))?;
        
        let execution_time = start_time.elapsed().as_millis() as i64;
        
        let result_data = json!({
            "report_type": "x_report",
            "shift_number": shift_number,
            "datetime": Utc::now().to_rfc3339()
        });

        Ok(CommandResult::success(result_data, execution_time))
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
