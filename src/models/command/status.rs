use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Статус выполнения команды
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CommandStatus {
    /// Команда в очереди, ожидает выполнения
    Queued,
    /// Команда выполняется
    Processing,
    /// Команда успешно выполнена
    Completed,
    /// Команда завершилась с ошибкой
    Failed,
    /// Превышен таймаут выполнения
    Timeout,
    /// Команда отменена
    Cancelled,
}
