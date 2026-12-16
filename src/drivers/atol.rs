use crate::drivers::driver_trait::{DeviceDriver, DriverError, DriverInfo, DriverResult};
use crate::drivers::fptr10_bindings::{
    Fptr10Library, LIBFPTR_MODEL_ATOL_AUTO, LIBFPTR_PORT_COM, LIBFPTR_PORT_TCPIP,
    LIBFPTR_PORT_USB, LIBFPTR_SETTING_BAUDRATE, LIBFPTR_SETTING_IPADDRESS,
    LIBFPTR_SETTING_IPPORT, LIBFPTR_SETTING_MODEL, LIBFPTR_SETTING_PORT,
    LIBFPTR_SETTING_ACCESS_PASSWORD, LIBFPTR_SETTING_USER_PASSWORD,
    LIBFPTR_SETTING_OFD_CHANNEL, LIBFPTR_PARAM_DATA_TYPE, LIBFPTR_PARAM_SERIAL_NUMBER,
    LIBFPTR_PARAM_MODEL_NAME, LIBFPTR_PARAM_SHIFT_STATE, LIBFPTR_PARAM_SHIFT_NUMBER,
    LIBFPTR_PARAM_DOCUMENT_NUMBER, LIBFPTR_PARAM_REPORT_TYPE,
    LIBFPTR_PARAM_REPORT_ELECTRONICALLY,
    LIBFPTR_PARAM_RECEIPT_TYPE, LIBFPTR_PARAM_COMMODITY_NAME, LIBFPTR_PARAM_QUANTITY,
    LIBFPTR_PARAM_PRICE, LIBFPTR_PARAM_TAX_TYPE, LIBFPTR_PARAM_PAYMENT_TYPE,
    LIBFPTR_PARAM_PAYMENT_SUM, LIBFPTR_PARAM_PAYMENT_METHOD_TYPE, LIBFPTR_PARAM_PAYMENT_OBJECT,
    LIBFPTR_PARAM_RECEIPT_NUMBER, LIBFPTR_PARAM_FISCAL_SIGN,
    LIBFPTR_PARAM_CASHIER_NAME, LIBFPTR_PARAM_CASHIER_VATIN,
    LIBFPTR_DT_STATUS, LIBFPTR_DT_SERIAL_NUMBER,
    LIBFPTR_RT_CLOSE_SHIFT, LIBFPTR_RT_X, LIBFPTR_RT_SELL,
    LIBFPTR_RPF_ELECTRONIC_AND_PRINT, LIBFPTR_RPF_ONLY_ELECTRONIC,
    LIBFPTR_PT_CASH, LIBFPTR_PT_ELECTRONICALLY,
    LIBFPTR_TAX_NO, LIBFPTR_TAX_VAT0, LIBFPTR_TAX_VAT10, LIBFPTR_TAX_VAT20,
    LIBFPTR_TAX_VAT22, LIBFPTR_TAX_VAT18, LIBFPTR_TAX_VAT118, LIBFPTR_TAX_VAT110,
    LIBFPTR_TAX_VAT120, LIBFPTR_TAX_VAT5, LIBFPTR_TAX_VAT7, LIBFPTR_TAX_VAT105,
    LIBFPTR_TAX_VAT107, LIBFPTR_TAX_VAT122, LIBFPTR_TAX_VAT10_110, LIBFPTR_TAX_VAT20_120,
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

    fn is_shift_already_closed_error(error: &str) -> bool {
        let lower = error.to_lowercase();
        lower.contains("error 73") || lower.contains("смена закрыта")
    }

    fn is_shift_already_open_error(error: &str) -> bool {
        error.contains("error 83:") || error.to_lowercase().contains("смена открыта")
    }

    fn recover_document(fptr: &Fptr10Library) -> DriverResult<()> {
        super::atol_document::recover(fptr).map_err(DriverError::CommandError)
    }

    fn finish_document(fptr: &Fptr10Library) -> DriverResult<()> {
        super::atol_document::finish(fptr).map_err(DriverError::CommandError)
    }

    fn query_fn(fptr: &Fptr10Library, data_type: u32) -> DriverResult<()> {
        fptr.reset_error();
        fptr.set_param_int(65622, data_type).map_err(DriverError::CommandError)?;
        fptr.fn_query_data().map_err(|e| DriverError::CommandError(
            format!("Не удалось прочитать документ из ФН; повторно не пробивайте чек: {}", e)))
    }

    fn validate_fiscal_document(previous: u32, current: u32, expected_sum: f64, actual_sum: f64, sign: &str) -> DriverResult<()> {
        if current <= previous || !actual_sum.is_finite() || (actual_sum - expected_sum).abs() > 0.011 ||
            sign.parse::<u64>().ok().filter(|value| *value > 0).is_none() {
            return Err(DriverError::CommandError("ФН не подтвердил новый чек с ожидаемой суммой; повторно не пробивайте продажу, проверьте последний документ на ККТ".into()));
        }
        Ok(())
    }

    fn validate_receipt(params: &serde_json::Value) -> DriverResult<()> {
        let items = params.get("items").and_then(|v| v.as_array())
            .filter(|v| !v.is_empty()).ok_or_else(|| DriverError::InvalidParameters("Чек должен содержать позиции".into()))?;
        let total = params.get("total").and_then(|v| v.as_f64())
            .filter(|v| v.is_finite() && *v > 0.0)
            .ok_or_else(|| DriverError::InvalidParameters("Некорректная сумма чека".into()))?;
        let mut sum = 0.0;
        for (index, item) in items.iter().enumerate() {
            let vat = item.get("vat_type").and_then(|v| v.as_str()).unwrap_or("");
            if !matches!(vat, "department" | "no_vat" | "vat0" | "vat5" | "vat7" | "vat10" | "vat20" | "vat22" |
                "vat110" | "vat120" | "vat122" | "vat105" | "vat107" | "vat18" | "vat118" | "vat10_110" | "vat20_120" | "vat22_122") {
                return Err(DriverError::InvalidParameters(format!("Позиция {}: укажите ставку НДС или налоговую группу ККТ", index + 1)));
            }
            let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let quantity = item.get("quantity").and_then(|v| v.as_f64()).unwrap_or(f64::NAN);
            let price = item.get("price").and_then(|v| v.as_f64()).unwrap_or(f64::NAN);
            if name.trim().is_empty() || !quantity.is_finite() || quantity <= 0.0 || !price.is_finite() || price < 0.0 {
                return Err(DriverError::InvalidParameters(format!("Некорректная позиция {}", index + 1)));
            }
            sum += (quantity * price * 100.0).round() / 100.0;
        }
        if !sum.is_finite() || (sum - total).abs() > 0.011 {
            return Err(DriverError::InvalidParameters("Сумма позиций не совпадает с суммой чека".into()));
        }
        Ok(())
    }

    fn extract_non_empty_string(params: &serde_json::Value, key: &str) -> Option<String> {
        params
            .get(key)
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(ToString::to_string)
    }

    fn extract_cashier_meta(params: &serde_json::Value) -> (Option<String>, Option<String>) {
        (
            Self::extract_non_empty_string(params, "cashier_name")
                .or_else(|| Self::extract_non_empty_string(params, "cashierName")),
            Self::extract_non_empty_string(params, "cashier_vatin")
                .or_else(|| Self::extract_non_empty_string(params, "cashierVATIN")),
        )
    }

    fn apply_cashier_meta(
        &self,
        cashier_name: Option<&str>,
        cashier_vatin: Option<&str>,
    ) -> DriverResult<()> {
        let fptr = self
            .fptr
            .as_ref()
            .ok_or_else(|| DriverError::NotConnected)?;

        let mut has_any = false;
        if let Some(name) = cashier_name {
            fptr.set_param_str(LIBFPTR_PARAM_CASHIER_NAME, name)
                .map_err(|e| DriverError::CommandError(format!("Failed to set cashier name: {}", e)))?;
            has_any = true;
        }
        if let Some(vatin) = cashier_vatin {
            fptr.set_param_str(LIBFPTR_PARAM_CASHIER_VATIN, vatin)
                .map_err(|e| DriverError::CommandError(format!("Failed to set cashier VATIN: {}", e)))?;
            has_any = true;
        }

        if has_any {
            fptr.operator_login()
                .map_err(|e| DriverError::CommandError(format!("Failed to login operator: {}", e)))?;
        }

        Ok(())
    }

    fn resolve_close_shift_print_on_tape(&self) -> bool {
        self.connection_params
            .as_ref()
            .map(|p| p.print_close_shift_report)
            .unwrap_or(false)
    }

    async fn execute_print_receipt(&mut self, params: serde_json::Value) -> DriverResult<CommandResult> {
        Self::validate_receipt(&params)?;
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
        let print_on_tape = match self.connection_params.as_ref().map(|p| p.print_receipt_on_tape.as_str()) {
            Some("never_print" | "Не печатать") => false,
            Some("always_print") => true,
            _ => params.get("print_on_tape").and_then(|v| v.as_bool()).unwrap_or(true),
        };

        Self::query_fn(fptr, 5)?; // FNDT_LAST_DOCUMENT; includes reports, not only receipts.
        let previous_document_number = fptr.get_param_int(LIBFPTR_PARAM_DOCUMENT_NUMBER)
            .map_err(DriverError::CommandError)?;
        
        fptr.set_param_int(LIBFPTR_PARAM_RECEIPT_TYPE, LIBFPTR_RT_SELL as u32)
            .map_err(|e| DriverError::CommandError(format!("Failed to set receipt type: {}", e)))?;
        
        super::atol_document::open_receipt(fptr, || {
            fptr.reset_error();
            fptr.set_param_int(LIBFPTR_PARAM_RECEIPT_TYPE, LIBFPTR_RT_SELL as u32)?;
            fptr.set_param_bool(65572, !print_on_tape)?; // RECEIPT_ELECTRONICALLY
            fptr.open_receipt()
        })
            .map_err(|e| {
                if e.contains("error 68:") || e.to_lowercase().contains("смена превысила 24 часа") {
                    DriverError::CommandError(format!(
                        "Смена ККТ старше 24 часов. Сначала выполните закрытие смены (Z-отчёт), затем повторите печать чека. Ошибка ATOL: {}",
                        e
                    ))
                } else {
                    DriverError::CommandError(format!("Failed to open receipt: {}", e))
                }
            })?;

        let registration_result: DriverResult<()> = (|| {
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
                "vat18" => LIBFPTR_TAX_VAT18,
                "vat0" => LIBFPTR_TAX_VAT0,
                "vat10" => LIBFPTR_TAX_VAT10,
                "vat118" => LIBFPTR_TAX_VAT118,
                "vat110" => LIBFPTR_TAX_VAT110,
                "vat20" => LIBFPTR_TAX_VAT20,
                "vat120" => LIBFPTR_TAX_VAT120,
                "vat5" => LIBFPTR_TAX_VAT5,
                "vat7" => LIBFPTR_TAX_VAT7,
                "vat105" => LIBFPTR_TAX_VAT105,
                "vat107" => LIBFPTR_TAX_VAT107,
                "vat22" => LIBFPTR_TAX_VAT22,
                "vat122" => LIBFPTR_TAX_VAT122,
                "vat10_110" => LIBFPTR_TAX_VAT10_110,
                "vat20_120" => LIBFPTR_TAX_VAT20_120,
                "vat22_122" => LIBFPTR_TAX_VAT22_122,
                "no_vat" => LIBFPTR_TAX_NO,
                "department" => 0,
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
        Ok(())
        })();
        if let Err(error) = registration_result {
            if let Err(recovery) = Self::recover_document(fptr) {
                return Err(DriverError::CommandError(format!("{}; {}", error, recovery)));
            }
            return Err(error);
        }

        // A close error can be a paper failure after successful fiscalization.
        // Check the FN state before deciding whether this receipt failed.
        let close_error = fptr.close_receipt().err();
        if let Err(error) = Self::finish_document(fptr) {
            return Err(DriverError::CommandError(format!("{}{}", close_error
                .map(|e| format!("Failed to close receipt: {}; ", e)).unwrap_or_default(), error)));
        }
        
        // checkDocumentClosed returns document flags; it does not populate FN receipt requisites.
        Self::query_fn(fptr, 4)?; // FNDT_LAST_RECEIPT
        let fiscal_document_number = fptr.get_param_int(LIBFPTR_PARAM_DOCUMENT_NUMBER)
            .map_err(|e| DriverError::CommandError(format!("Failed to get document number: {}", e)))?;
        
        let fiscal_sign = fptr.get_param_str(LIBFPTR_PARAM_FISCAL_SIGN)
            .map_err(|e| DriverError::CommandError(format!("Failed to get fiscal sign: {}", e)))?;

        let fiscal_sum = fptr.get_param_double(crate::drivers::fptr10_bindings::LIBFPTR_PARAM_RECEIPT_SUM)
            .map_err(DriverError::CommandError)?;
        Self::validate_fiscal_document(previous_document_number, fiscal_document_number, total, fiscal_sum, &fiscal_sign)?;
        
        let receipt_number = fptr.get_param_int(LIBFPTR_PARAM_RECEIPT_NUMBER)
            .map_err(|e| DriverError::CommandError(format!("Failed to get receipt number: {}", e)))?;
        
        fptr.set_param_int(LIBFPTR_PARAM_DATA_TYPE, LIBFPTR_DT_STATUS as u32)
            .map_err(|e| DriverError::CommandError(format!("Failed to set data type: {}", e)))?;
        
        fptr.query_data()
            .map_err(|e| DriverError::CommandError(format!("Failed to query status: {}", e)))?;
        
        let shift_number = fptr.get_param_int(LIBFPTR_PARAM_SHIFT_NUMBER)
            .map_err(|e| DriverError::CommandError(format!("Failed to get shift number: {}", e)))?;
        
        Self::query_fn(fptr, 2)?; // FNDT_FN_INFO
        let fn_number = fptr.get_param_str(LIBFPTR_PARAM_SERIAL_NUMBER).ok();
        Self::query_fn(fptr, 3)?; // FNDT_LAST_REGISTRATION
        let registration_number = fptr.get_param_str(1037).ok(); // RNM fiscal tag
        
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
            ,"print_on_tape": print_on_tape
            ,"requisites_source": "fn_last_receipt"
        });

        Ok(CommandResult::success(result_data, execution_time))
    }

    async fn execute_open_shift(&mut self, _params: serde_json::Value) -> DriverResult<CommandResult> {
        tracing::info!("Atol: Opening shift");
        
        let fptr = self.fptr.as_ref()
            .ok_or_else(|| DriverError::NotConnected)?;
        
        let start_time = std::time::Instant::now();
        
        let mut already_open = false;
        if let Err(error) = fptr.open_shift() {
            if !Self::is_shift_already_open_error(&error) {
                return Err(DriverError::CommandError(format!("Failed to open shift: {}", error)));
            }
            already_open = true;
            fptr.reset_error();
        } else {
            Self::finish_document(fptr)?;
        }
        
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
            "already_open": already_open,
            "datetime": Utc::now().to_rfc3339()
        });

        Ok(CommandResult::success(result_data, execution_time))
    }

    async fn execute_close_shift(&mut self, _params: serde_json::Value) -> DriverResult<CommandResult> {
        tracing::info!("Atol: Closing shift");
        
        let fptr = self.fptr.as_ref()
            .ok_or_else(|| DriverError::NotConnected)?;
        
        let start_time = std::time::Instant::now();
        let print_on_tape = self.resolve_close_shift_print_on_tape();

        // Recover a receipt left by an interrupted command before the Z report.
        // This does not create a new receipt or refiscalize a closed document.
        Self::recover_document(fptr)?;
        
        fptr.set_param_int(LIBFPTR_PARAM_REPORT_TYPE, LIBFPTR_RT_CLOSE_SHIFT as u32)
            .map_err(|e| DriverError::CommandError(format!("Failed to set report type: {}", e)))?;

        let report_format = if print_on_tape {
            LIBFPTR_RPF_ELECTRONIC_AND_PRINT
        } else {
            LIBFPTR_RPF_ONLY_ELECTRONIC
        };
        fptr.set_param_int(LIBFPTR_PARAM_REPORT_ELECTRONICALLY, report_format as u32)
            .map_err(|e| DriverError::CommandError(format!("Failed to set report print format: {}", e)))?;
        
        if let Err(e) = fptr.report() {
            if Self::is_shift_already_closed_error(&e) {
                let execution_time = start_time.elapsed().as_millis() as i64;
                tracing::info!("Atol: Shift is already closed, treating close shift as successful");
                return Ok(CommandResult::success(json!({
                    "shift_closed": true,
                    "already_closed": true,
                    "print_on_tape": print_on_tape,
                    "datetime": Utc::now().to_rfc3339()
                }), execution_time));
            }
            return Err(DriverError::CommandError(format!("Failed to close shift: {}", e)));
        }

        Self::finish_document(fptr)?;
        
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
            "print_on_tape": print_on_tape,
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
        
        fptr.set_param_int(LIBFPTR_PARAM_DATA_TYPE, LIBFPTR_DT_SERIAL_NUMBER as u32)
            .map_err(|e| DriverError::CommandError(format!("Failed to set data type: {}", e)))?;

        fptr.query_data()
            .map_err(|e| DriverError::CommandError(format!("Failed to query data: {}", e)))?;

        let serial_number = fptr.get_param_str(LIBFPTR_PARAM_SERIAL_NUMBER)
            .map_err(|e| DriverError::CommandError(format!("Failed to get serial number: {}", e)))?;
        
        let result_data = json!({
            "serial_number": serial_number,
            "model": self.connection_params.as_ref().map(|p| p.model.clone()).unwrap_or_default()
        });

        Ok(CommandResult::success(result_data, 200))
    }

    async fn get_tax_info(&mut self) -> DriverResult<CommandResult> {
        let fptr = self.fptr.as_ref().ok_or(DriverError::NotConnected)?;
        let mut warnings = Vec::<String>::new();
        let firmware = (|| -> Result<String, String> {
            fptr.reset_error();
            fptr.set_param_int(LIBFPTR_PARAM_DATA_TYPE, 2)?; // DT_UNIT_VERSION
            fptr.set_param_int(65609, 0)?; // UNIT_TYPE = UT_FIRMWARE
            fptr.query_data()?;
            fptr.get_param_str(65604) // UNIT_VERSION
        })();
        if let Err(error) = &firmware { warnings.push(format!("Не удалось прочитать прошивку: {}", error)); }
        let taxation = (|| -> Result<u32, String> {
            fptr.reset_error();
            fptr.set_param_int(65622, 3)?; // FN_DATA_TYPE = FNDT_LAST_REGISTRATION
            fptr.fn_query_data()?;
            fptr.get_param_int(1062) // registered taxation systems bitmask
        })();
        if let Err(error) = &taxation { warnings.push(format!("Не удалось прочитать СНО: {}", error)); }
        fptr.reset_error();
        Ok(CommandResult::success(json!({
            "driverVersion": fptr.driver_version(),
            "firmwareVersion": firmware.ok(),
            "taxationSystems": taxation.ok(),
            "vatSelection": "department",
            "vatSelectionDescription": "Режим department применяет ставку налоговой группы ККТ. СНО из регистрации не определяет НДС каждого товара.",
            "supportedVatRates": serde_json::Value::Null,
            "warnings": warnings,
        }), 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fiscal_confirmation_requires_new_document_sum_and_sign() {
        assert!(AtolDriver::validate_fiscal_document(100, 101, 1.0, 1.0, "4294967295").is_ok());
        for (previous, current, sum, sign) in [(100, 100, 1.0, "123"), (100, 0, 1.0, "123"),
            (100, 101, 2.0, "123"), (100, 101, 1.0, "0"), (100, 101, 1.0, "")] {
            assert!(AtolDriver::validate_fiscal_document(previous, current, 1.0, sum, sign).is_err());
        }
    }

    #[test]
    fn receipt_is_validated_before_opening_document() {
        for params in [
            json!({"items":[],"total":1}),
            json!({"items":[{"name":"Товар","quantity":1}],"total":1}),
            json!({"items":[{"name":"Товар","quantity":1,"price":2}],"total":1}),
            json!({"items":[{"name":"Товар","quantity":0,"price":1}],"total":1}),
        ] {
            assert!(AtolDriver::validate_receipt(&params).is_err());
        }
        assert!(AtolDriver::validate_receipt(&json!({"items":[{"name":"Товар","quantity":1,"price":1,"vat_type":"vat20"}],"total":1})).is_ok());
        assert!(AtolDriver::validate_receipt(&json!({"items":[{"name":"Товар","quantity":1,"price":1,"vat_type":"department"}],"total":1})).is_ok());
        assert!(AtolDriver::validate_receipt(&json!({"items":[{"name":"Товар","quantity":1,"price":1,"vat_type":"vat21"}],"total":1})).is_err());
    }

    #[test]
    fn already_open_shift_is_recognized_without_hiding_document_errors() {
        assert!(AtolDriver::is_shift_already_open_error("Atol driver error 83: Смена открыта, операция невозможна"));
        assert!(!AtolDriver::is_shift_already_open_error("Atol driver error 82: Документ открыт"));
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
                "get_tax_info".to_string(),
            ],
        }
    }

    fn supports_protocol(&self, protocol: &DeviceProtocol) -> bool {
        matches!(protocol, DeviceProtocol::Atol)
    }

    async fn connect(&mut self, params: &ConnectionParams) -> DriverResult<()> {
        let atol_params = self.validate_params(params)?;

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

        let fptr = Fptr10Library::new()
            .map_err(|e| DriverError::DriverNotLoaded(e))?;

        fptr.set_setting(LIBFPTR_SETTING_MODEL, &LIBFPTR_MODEL_ATOL_AUTO.to_string())
            .map_err(|e| DriverError::ConnectionError(format!("Failed to set model: {}", e)))?;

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
                return Err(DriverError::InvalidParameters(
                    "Bluetooth connection not yet supported".to_string()
                ));
            }
        }

        if !atol_params.access_password.is_empty() {
            fptr.set_setting(LIBFPTR_SETTING_ACCESS_PASSWORD, &atol_params.access_password)
                .map_err(|e| DriverError::ConnectionError(format!("Failed to set access password: {}", e)))?;
        }
        
        fptr.set_setting(LIBFPTR_SETTING_USER_PASSWORD, &atol_params.admin_password.to_string())
            .map_err(|e| DriverError::ConnectionError(format!("Failed to set admin password: {}", e)))?;
        
        if atol_params.ofd_channel != "Автоматически" {
            fptr.set_setting(LIBFPTR_SETTING_OFD_CHANNEL, &atol_params.ofd_channel)
                .map_err(|e| DriverError::ConnectionError(format!("Failed to set OFD channel: {}", e)))?;
        }

        fptr.apply_single_settings()
            .map_err(|e| DriverError::ConnectionError(format!("Failed to apply settings: {}", e)))?;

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

        let command_type = command.command_type.clone();
        let close_port_after_command = self
            .connection_params
            .as_ref()
            .map(|p| p.close_port_after_command)
            .unwrap_or(false);
        let params = command.get_params();
        let (cashier_name, cashier_vatin) = Self::extract_cashier_meta(&params);
        if cashier_name.is_some() || cashier_vatin.is_some() {
            tracing::info!(
                "Atol: cashier meta provided for {} (cashierName={}, cashierVATIN={})",
                command_type,
                cashier_name.as_deref().unwrap_or(""),
                cashier_vatin.as_deref().unwrap_or("")
            );
        }
        self.apply_cashier_meta(cashier_name.as_deref(), cashier_vatin.as_deref())?;

        let mut result = match command.command_type.as_str() {
            "print_receipt" => self.execute_print_receipt(params).await,
            "open_shift" => self.execute_open_shift(params).await,
            "close_shift" => self.execute_close_shift(params).await,
            "x_report" => self.execute_x_report(params).await,
            "z_report" => self.execute_close_shift(params).await, // Z-report is similar to close shift
            "get_serial_number" => self.get_serial_number().await,
            "get_tax_info" => self.get_tax_info().await,
            cmd => Err(DriverError::CommandError(format!(
                "Unsupported command: {}",
                cmd
            ))),
        };

        if let Ok(command_result) = &mut result {
            if cashier_name.is_some() || cashier_vatin.is_some() {
                let mut data = command_result
                    .data
                    .clone()
                    .unwrap_or_else(|| json!({}));
                if !data.is_object() {
                    data = json!({ "value": data });
                }
                if let Some(obj) = data.as_object_mut() {
                    if let Some(name) = cashier_name {
                        obj.insert("cashier_name".to_string(), json!(name));
                    }
                    if let Some(vatin) = cashier_vatin {
                        obj.insert("cashier_vatin".to_string(), json!(vatin));
                    }
                }
                command_result.data = Some(data);
            }
        }

        let should_reset_connection = close_port_after_command
            || matches!(command_type.as_str(), "close_shift" | "z_report")
            || matches!(&result, Err(DriverError::CommandError(_)));

        if should_reset_connection {
            if close_port_after_command {
                tracing::info!(
                    "Atol: close_port_after_command enabled, closing connection after {}",
                    command_type
                );
            } else if matches!(&result, Err(DriverError::CommandError(_))) {
                tracing::warn!(
                    "Atol: Command failed with command error, resetting connection for next command"
                );
            } else {
                tracing::info!(
                    "Atol: Finalizing {} with connection reset to avoid stale driver state",
                    command_type
                );
            }
            if let Err(e) = self.disconnect().await {
                tracing::warn!(
                    "Atol: Failed to reset connection after {}: {}",
                    command_type,
                    e
                );
            }
        }

        result
    }

    async fn get_device_status(&mut self) -> DriverResult<DeviceStatus> {
        if !self.check_connected() {
            return Err(DriverError::NotConnected);
        }

        let fptr = self.fptr.as_ref()
            .ok_or_else(|| DriverError::NotConnected)?;

        fptr.set_param_int(LIBFPTR_PARAM_DATA_TYPE, LIBFPTR_DT_STATUS as u32)
            .map_err(|e| DriverError::CommandError(format!("Failed to set data type: {}", e)))?;

        fptr.query_data()
            .map_err(|e| DriverError::CommandError(format!("Failed to query status: {}", e)))?;

        let shift_state = fptr.get_param_int(LIBFPTR_PARAM_SHIFT_STATE)
            .unwrap_or(0);
        let shift_opened = shift_state == 1 || shift_state == 2;

        let shift_number = fptr.get_param_int(LIBFPTR_PARAM_SHIFT_NUMBER).ok();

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
