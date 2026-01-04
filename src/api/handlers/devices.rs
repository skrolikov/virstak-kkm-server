use crate::db::devices as db_devices;
use crate::models::{Device, DeviceProtocol, DeviceType, ConnectionParams};
use crate::service::AppState;
use crate::{AppError, Result};
use axum::{
    extract::{Path, State},
    Json,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Запрос на создание/обновление устройства
#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateDeviceRequest {
    /// Название устройства
    #[schema(example = "Касса №1")]
    pub name: String,
    /// Тип устройства
    pub device_type: DeviceType,
    /// Протокол устройства
    pub protocol: DeviceProtocol,
    /// Параметры подключения
    pub connection_params: ConnectionParams,
    /// Серийный номер
    #[schema(example = "12345678")]
    pub serial_number: Option<String>,
    /// Активно
    #[schema(example = true)]
    pub is_active: bool,
}

/// Ответ с информацией об устройстве
#[derive(Debug, Serialize, ToSchema)]
pub struct DeviceResponse {
    /// ID устройства
    pub id: String,
    /// Название
    pub name: String,
    /// Тип устройства
    pub device_type: DeviceType,
    /// Протокол
    pub protocol: DeviceProtocol,
    /// Параметры подключения
    pub connection_params: ConnectionParams,
    /// Серийный номер
    pub serial_number: Option<String>,
    /// Активно
    pub is_active: bool,
    /// Дата создания
    pub created_at: String,
    /// Дата обновления
    pub updated_at: String,
}

impl From<Device> for DeviceResponse {
    fn from(device: Device) -> Self {
        let device_type = device.get_device_type();
        let protocol = device.get_protocol();
        let connection_params = device.get_connection_params();
        let created_at = device.created_at.to_rfc3339();
        let updated_at = device.updated_at.to_rfc3339();
        
        Self {
            id: device.id,
            name: device.name,
            device_type,
            protocol,
            connection_params,
            serial_number: device.serial_number,
            is_active: device.is_active,
            created_at,
            updated_at,
        }
    }
}

#[utoipa::path(
    get,
    path = "/api/devices",
    tag = "devices",
    responses(
        (status = 200, description = "Список устройств", body = Vec<DeviceResponse>),
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_devices(
    State(state): State<AppState>,
) -> Result<Json<Vec<DeviceResponse>>> {
    let devices = db_devices::list_devices(&state.db_pool).await?;
    let responses: Vec<DeviceResponse> = devices.into_iter().map(Into::into).collect();
    Ok(Json(responses))
}

#[utoipa::path(
    get,
    path = "/api/devices/{id}",
    tag = "devices",
    params(
        ("id" = String, Path, description = "ID устройства")
    ),
    responses(
        (status = 200, description = "Информация об устройстве", body = DeviceResponse),
        (status = 404, description = "Устройство не найдено"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_device(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<DeviceResponse>> {
    let device = db_devices::get_device_by_id(&state.db_pool, &id)
        .await?
        .ok_or_else(|| AppError::NotFound("Device not found".to_string()))?;

    Ok(Json(device.into()))
}

#[utoipa::path(
    post,
    path = "/api/devices",
    tag = "devices",
    request_body = CreateDeviceRequest,
    responses(
        (status = 200, description = "Устройство создано", body = DeviceResponse),
        (status = 400, description = "Неверные данные"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_device(
    State(state): State<AppState>,
    Json(payload): Json<CreateDeviceRequest>,
) -> Result<Json<DeviceResponse>> {
    let device = Device::new(
        payload.name,
        payload.device_type,
        payload.protocol,
        payload.connection_params,
        payload.serial_number,
    );

    db_devices::create_device(&state.db_pool, &device).await?;

    Ok(Json(device.into()))
}

#[utoipa::path(
    put,
    path = "/api/devices/{id}",
    tag = "devices",
    params(
        ("id" = String, Path, description = "ID устройства")
    ),
    request_body = CreateDeviceRequest,
    responses(
        (status = 200, description = "Устройство обновлено", body = DeviceResponse),
        (status = 404, description = "Устройство не найдено"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_device(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<CreateDeviceRequest>,
) -> Result<Json<DeviceResponse>> {
    let mut device = db_devices::get_device_by_id(&state.db_pool, &id)
        .await?
        .ok_or_else(|| AppError::NotFound("Device not found".to_string()))?;

    device.name = payload.name;
    device.device_type = serde_json::to_string(&payload.device_type).unwrap();
    device.protocol = serde_json::to_string(&payload.protocol).unwrap();
    device.connection_params = serde_json::to_string(&payload.connection_params).unwrap();
    device.serial_number = payload.serial_number;
    device.is_active = payload.is_active;
    device.updated_at = Utc::now();

    db_devices::update_device(&state.db_pool, &device).await?;
    
    // Remove old driver instance so a new one will be created with updated settings
    state.driver_manager.remove_driver(&id).await;

    Ok(Json(device.into()))
}

#[utoipa::path(
    delete,
    path = "/api/devices/{id}",
    tag = "devices",
    params(
        ("id" = String, Path, description = "ID устройства")
    ),
    responses(
        (status = 200, description = "Устройство удалено"),
        (status = 404, description = "Устройство не найдено"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn delete_device(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>> {
    // Delete device from database
    db_devices::delete_device(&state.db_pool, &id).await?;
    
    // Remove driver instance to free the COM/USB port
    state.driver_manager.remove_driver(&id).await;
    
    Ok(Json(serde_json::json!({ "success": true })))
}

#[utoipa::path(
    get,
    path = "/api/devices/{id}/status",
    tag = "devices",
    params(
        ("id" = String, Path, description = "ID устройства")
    ),
    responses(
        (status = 200, description = "Статус устройства", body = crate::models::DeviceStatus),
        (status = 404, description = "Устройство не найдено"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_device_status(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>> {
    let device = db_devices::get_device_by_id(&state.db_pool, &id)
        .await?
        .ok_or_else(|| AppError::NotFound("Device not found".to_string()))?;

    let protocol = device.get_protocol();
    let driver = state.driver_manager.get_driver_for_device(&device.id, &protocol).await
        .map_err(|e| AppError::Driver(format!("Failed to get driver: {}", e)))?;

    let mut driver_guard = driver.lock().await;
    
    // Connect if needed
    if !driver_guard.is_connected() {
        let conn_params = device.get_connection_params();
        driver_guard.connect(&conn_params).await
            .map_err(|e| AppError::Driver(format!("Failed to connect: {}", e)))?;
    }

    let mut status = driver_guard.get_device_status().await
        .map_err(|e| AppError::Driver(format!("Failed to get status: {}", e)))?;

    status.device_id = device.id;

    Ok(Json(serde_json::to_value(status).unwrap()))
}

#[utoipa::path(
    post,
    path = "/api/devices/{id}/test",
    tag = "devices",
    params(
        ("id" = String, Path, description = "ID устройства")
    ),
    responses(
        (status = 200, description = "Результат проверки подключения"),
        (status = 404, description = "Устройство не найдено"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn test_connection(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>> {
    let device = db_devices::get_device_by_id(&state.db_pool, &id)
        .await?
        .ok_or_else(|| AppError::NotFound("Device not found".to_string()))?;

    let protocol = device.get_protocol();
    let driver = state.driver_manager.get_driver_for_device(&device.id, &protocol).await
        .map_err(|e| AppError::Driver(format!("Failed to get driver: {}", e)))?;

    let mut driver_guard = driver.lock().await;
    let conn_params = device.get_connection_params();
    
    let success = driver_guard.test_connection(&conn_params).await
        .map_err(|e| AppError::Driver(format!("Connection test failed: {}", e)))?;

    Ok(Json(serde_json::json!({
        "success": success,
        "message": if success { "Connection successful" } else { "Connection failed" }
    })))
}
