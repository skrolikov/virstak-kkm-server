use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Результат выполнения команды
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CommandResult {
    /// Команда выполнена успешно
    #[schema(example = true)]
    pub success: bool,
    
    /// Данные результата (JSON)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
    
    /// Код ошибки (если есть)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "DEVICE_ERROR")]
    pub error_code: Option<String>,
    
    /// Сообщение об ошибке (если есть)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = "Устройство не отвечает")]
    pub error_message: Option<String>,
    
    /// Время выполнения в миллисекундах
    #[schema(example = 1500)]
    pub execution_time_ms: i64,
}

impl CommandResult {
    /// Создать успешный результат
    pub fn success(data: serde_json::Value, execution_time_ms: i64) -> Self {
        Self {
            success: true,
            data: Some(data),
            error_code: None,
            error_message: None,
            execution_time_ms,
        }
    }

    /// Создать результат с ошибкой
    pub fn error(error_code: String, error_message: String, execution_time_ms: i64) -> Self {
        Self {
            success: false,
            data: None,
            error_code: Some(error_code),
            error_message: Some(error_message),
            execution_time_ms,
        }
    }
}
