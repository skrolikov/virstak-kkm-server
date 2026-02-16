use super::{ConnectionParams, DeviceProtocol, DeviceType};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Device {
    pub id: String, // UUID as string for SQLite
    pub name: String,
    pub device_type: String,       // DeviceType serialized
    pub protocol: String,          // DeviceProtocol serialized
    pub connection_params: String, // JSON string
    pub serial_number: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Device {
    pub fn new(
        name: String,
        device_type: DeviceType,
        protocol: DeviceProtocol,
        connection_params: ConnectionParams,
        serial_number: Option<String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            device_type: serde_json::to_string(&device_type).unwrap(),
            protocol: serde_json::to_string(&protocol).unwrap(),
            connection_params: serde_json::to_string(&connection_params).unwrap(),
            serial_number,
            is_active: true,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn get_device_type(&self) -> DeviceType {
        serde_json::from_str(&self.device_type).unwrap_or(DeviceType::FiscalRegister)
    }

    pub fn get_protocol(&self) -> DeviceProtocol {
        serde_json::from_str(&self.protocol).unwrap_or(DeviceProtocol::Atol)
    }

    pub fn get_connection_params(&self) -> ConnectionParams {
        serde_json::from_str(&self.connection_params).unwrap_or_default()
    }
}
