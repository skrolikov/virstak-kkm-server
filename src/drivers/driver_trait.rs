use crate::models::{Command, CommandResult, ConnectionParams, DeviceProtocol, DeviceStatus};
use async_trait::async_trait;
use std::fmt;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DriverError {
    #[error("Connection error: {0}")]
    ConnectionError(String),

    #[error("Command error: {0}")]
    CommandError(String),

    #[error("Timeout error: {0}")]
    TimeoutError(String),

    #[error("Not connected")]
    NotConnected,

    #[error("Invalid parameters: {0}")]
    InvalidParameters(String),

    #[error("Device error: {0}")]
    DeviceError(String),

    #[error("Driver not loaded: {0}")]
    DriverNotLoaded(String),

    #[error("Not implemented: {0}")]
    NotImplemented(String),
}

pub type DriverResult<T> = Result<T, DriverError>;

/// Information about a driver
#[derive(Debug, Clone)]
pub struct DriverInfo {
    pub name: String,
    pub version: String,
    pub manufacturer: String,
    pub supported_protocols: Vec<DeviceProtocol>,
    pub supported_commands: Vec<String>,
}

/// Main trait that all device drivers must implement
#[async_trait]
pub trait DeviceDriver: Send + Sync {
    /// Get information about this driver
    fn get_info(&self) -> DriverInfo;

    /// Check if this driver supports the given protocol
    fn supports_protocol(&self, protocol: &DeviceProtocol) -> bool;

    /// Connect to the device
    async fn connect(&mut self, params: &ConnectionParams) -> DriverResult<()>;

    /// Disconnect from the device
    async fn disconnect(&mut self) -> DriverResult<()>;

    /// Check if currently connected to the device
    fn is_connected(&self) -> bool;

    /// Execute a command on the device
    async fn execute_command(&mut self, command: &Command) -> DriverResult<CommandResult>;

    /// Get the current status of the device
    async fn get_device_status(&mut self) -> DriverResult<DeviceStatus>;

    /// Test connection to the device
    async fn test_connection(&mut self, params: &ConnectionParams) -> DriverResult<bool> {
        self.connect(params).await?;
        let is_ok = self.is_connected();
        self.disconnect().await?;
        Ok(is_ok)
    }
}

impl fmt::Debug for dyn DeviceDriver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DeviceDriver({})", self.get_info().name)
    }
}
