use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use super::{CommandResult, CommandStatus};

/// Команда для выполнения на устройстве
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Command {
    /// ID команды (UUID)
    pub id: String,
    
    /// ID устройства, на котором выполняется команда
    pub device_id: String,
    
    /// Тип команды (print_receipt, open_shift, close_shift, x_report, z_report, etc.)
    pub command_type: String,
    
    /// Параметры команды (JSON string)
    pub params: String,
    
    /// Статус выполнения (CommandStatus serialized)
    pub status: String,
    
    /// Приоритет команды (0-255, 0 = highest)
    pub priority: u8,
    
    /// Дата создания команды
    pub created_at: DateTime<Utc>,
    
    /// Дата начала выполнения
    pub started_at: Option<DateTime<Utc>>,
    
    /// Дата завершения выполнения
    pub completed_at: Option<DateTime<Utc>>,
    
    /// Время, после которого команда считается просроченной
    pub timeout_at: DateTime<Utc>,
    
    /// Результат выполнения (CommandResult as JSON)
    pub result: Option<String>,
}

impl Command {
    /// Создать новую команду
    pub fn new(
        device_id: String,
        command_type: String,
        params: serde_json::Value,
        timeout_seconds: u32,
    ) -> Self {
        let now = Utc::now();
        let timeout_at = now + chrono::Duration::seconds(timeout_seconds as i64);
        
        Self {
            id: Uuid::new_v4().to_string(),
            device_id,
            command_type,
            params: params.to_string(),
            status: serde_json::to_string(&CommandStatus::Queued).unwrap(),
            priority: 128, // default priority
            created_at: now,
            started_at: None,
            completed_at: None,
            timeout_at,
            result: None,
        }
    }

    /// Получить статус команды
    pub fn get_status(&self) -> CommandStatus {
        serde_json::from_str(&self.status).unwrap_or(CommandStatus::Queued)
    }

    /// Установить статус команды
    pub fn set_status(&mut self, status: CommandStatus) {
        self.status = serde_json::to_string(&status).unwrap();
    }

    /// Получить параметры команды
    pub fn get_params(&self) -> serde_json::Value {
        serde_json::from_str(&self.params).unwrap_or(serde_json::Value::Null)
    }

    /// Получить результат выполнения команды
    pub fn get_result(&self) -> Option<CommandResult> {
        self.result.as_ref().and_then(|r| serde_json::from_str(r).ok())
    }

    /// Установить результат выполнения команды
    pub fn set_result(&mut self, result: CommandResult) {
        self.result = Some(serde_json::to_string(&result).unwrap());
    }
}
