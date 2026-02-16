use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Статус устройства
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DeviceStatus {
    /// ID устройства
    #[schema(example = "device-123")]
    pub device_id: String,
    /// Устройство онлайн
    #[schema(example = true)]
    pub is_online: bool,
    /// Устройство подключено
    #[schema(example = true)]
    pub is_connected: bool,
    /// Смена открыта
    #[schema(example = true)]
    pub shift_opened: bool,
    /// Номер смены
    #[schema(example = 42)]
    pub shift_number: Option<u32>,
    /// Фискальный режим
    #[schema(example = true)]
    pub fiscal_mode: bool,
    /// Бумага в наличии
    #[schema(example = true)]
    pub paper_present: bool,
    /// Ошибки
    pub errors: Vec<String>,
    /// Предупреждения
    pub warnings: Vec<String>,
    /// Время последней проверки
    pub last_check_at: DateTime<Utc>,
    /// Дополнительная информация
    pub additional_info: serde_json::Value,
}
