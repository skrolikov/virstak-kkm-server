use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Operation {
    pub id: String, // UUID as string
    pub device_id: String,
    pub command_id: Option<String>,
    pub operation_type: String, // OperationType serialized
    pub status: String,         // OperationStatus serialized
    pub request_data: String,   // JSON string
    pub response_data: Option<String>, // JSON string
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub execution_time_ms: Option<i64>,
    pub created_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

impl Operation {
    pub fn new(
        device_id: String,
        command_id: Option<String>,
        operation_type: OperationType,
        request_data: serde_json::Value,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            device_id,
            command_id,
            operation_type: serde_json::to_string(&operation_type).unwrap(),
            status: serde_json::to_string(&OperationStatus::Pending).unwrap(),
            request_data: request_data.to_string(),
            response_data: None,
            error_code: None,
            error_message: None,
            execution_time_ms: None,
            created_at: Utc::now(),
            completed_at: None,
        }
    }

    pub fn get_operation_type(&self) -> OperationType {
        serde_json::from_str(&self.operation_type).unwrap_or(OperationType::DeviceStatus)
    }

    pub fn get_status(&self) -> OperationStatus {
        serde_json::from_str(&self.status).unwrap_or(OperationStatus::Pending)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OperationType {
    // Fiscal operations
    PrintReceipt,
    OpenShift,
    CloseShift,
    XReport,
    ZReport,
    CashIn,
    CashOut,

    // Acquiring operations
    Payment,
    Refund,
    Cancellation,

    // Service operations
    DeviceStatus,
    TestConnection,
    Reboot,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OperationStatus {
    Success,
    Error,
    Pending,
    Timeout,
}
