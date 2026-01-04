use crate::db::devices as db_devices;
use crate::models::ConnectionParams;
use crate::service::AppState;
use crate::{AppError, Result};
use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct TestConnectionRequest {
    pub protocol: String,
    pub connection_params: ConnectionParams,
    pub device_id: Option<String>, // If testing existing device
}

#[derive(Debug, Serialize)]
pub struct TestConnectionResponse {
    pub success: bool,
    pub message: String,
    pub serial_number: Option<String>,
    pub model: Option<String>,
}

pub async fn test_connection_params(
    State(state): State<AppState>,
    Json(payload): Json<TestConnectionRequest>,
) -> Result<Json<TestConnectionResponse>> {
    use crate::models::{Command, DeviceProtocol};

    // Parse protocol
    let protocol: DeviceProtocol = serde_json::from_value(serde_json::json!(payload.protocol))
        .map_err(|e| AppError::Validation(format!("Invalid protocol: {}", e)))?;

    // Get driver
    // If device_id is provided (testing existing device), use shared driver instance
    // Otherwise create a new temporary driver for testing new device
    let driver = if let Some(device_id) = &payload.device_id {
        state
            .driver_manager
            .get_driver_for_device(device_id, &protocol)
            .await
            .map_err(|e| AppError::Driver(format!("Failed to get driver: {}", e)))?
    } else {
        state
            .driver_manager
            .get_driver(&protocol)
            .await
            .map_err(|e| AppError::Driver(format!("Failed to get driver: {}", e)))?
    };

    let mut driver_guard = driver.lock().await;

    // Test connection
    let connect_result = driver_guard.connect(&payload.connection_params).await;

    if let Err(e) = connect_result {
        return Ok(Json(TestConnectionResponse {
            success: false,
            message: format!("Ошибка подключения: {}", e),
            serial_number: None,
            model: None,
        }));
    }

    // Try to get serial number
    let serial_number_cmd = Command::new(
        "test-device".to_string(),
        "get_serial_number".to_string(),
        serde_json::json!({}),
        10,
    );

    let serial_info = match driver_guard.execute_command(&serial_number_cmd).await {
        Ok(result) => {
            if result.success {
                (
                    result
                        .data
                        .as_ref()
                        .and_then(|d| d.get("serial_number"))
                        .and_then(|s| s.as_str())
                        .map(String::from),
                    result
                        .data
                        .as_ref()
                        .and_then(|d| d.get("model"))
                        .and_then(|m| m.as_str())
                        .map(String::from),
                )
            } else {
                (None, None)
            }
        }
        Err(_) => (None, None),
    };

    // Disconnect (only if testing new device)
    if payload.device_id.is_none() {
        let _ = driver_guard.disconnect().await;
    }
    
    // Drop the driver guard before doing database operations
    drop(driver_guard);

    // If testing existing device and got serial number, save it to database
    let mut saved_to_db = false;
    if let (Some(device_id), Some(ref serial_number)) = (&payload.device_id, &serial_info.0) {
        match db_devices::update_device_serial_number(&state.db_pool, device_id, serial_number).await {
            Ok(_) => {
                tracing::info!(
                    "Updated serial number for device {}: {}",
                    device_id,
                    serial_number
                );
                saved_to_db = true;
            }
            Err(e) => {
                tracing::warn!(
                    "Failed to update serial number for device {}: {}",
                    device_id,
                    e
                );
            }
        }
    }

    let message = match (&serial_info.0, saved_to_db) {
        (Some(sn), true) => format!("Подключение успешно! Серийный номер: {}", sn),
        (Some(sn), false) => format!("Подключение успешно! Серийный номер: {}", sn),
        (None, _) => "Подключение успешно!".to_string(),
    };

    Ok(Json(TestConnectionResponse {
        success: true,
        message,
        serial_number: serial_info.0,
        model: serial_info.1,
    }))
}
