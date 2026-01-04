//! Модуль команд для управления устройствами
//!
//! Этот модуль содержит типы, связанные с выполнением команд на устройствах:
//! - `Command` - основная модель команды
//! - `CommandStatus` - статус выполнения команды
//! - `CommandResult` - результат выполнения команды

mod command;
mod status;
mod result;

pub use command::Command;
pub use status::CommandStatus;
pub use result::CommandResult;
