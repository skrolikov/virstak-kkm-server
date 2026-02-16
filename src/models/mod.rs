pub mod device;
pub mod command; // теперь это модуль (directory с mod.rs)
pub mod operation;
pub mod user;

pub use device::{
    Device, DeviceType, DeviceProtocol, ConnectionParams,
    DeviceStatus, AtolConnectionParams, KktEmulatorConnectionParams, ShtrihMConnectionParams,
    ConnectionType, GenericConnectionParams,
};
pub use command::{Command, CommandStatus, CommandResult};
pub use operation::{Operation, OperationType, OperationStatus};
pub use user::{User, UserRole, UserInfo, LoginRequest, LoginResponse, RefreshTokenRequest, RefreshTokenResponse};
