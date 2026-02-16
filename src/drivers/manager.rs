use crate::drivers::{
    atol::AtolDriver, kkt_emulator::KktEmulatorDriver, shtrih_m::ShtrihMDriver, DeviceDriver,
    DriverError,
};
use crate::models::DeviceProtocol;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Driver manager that maintains one driver instance per device
/// This prevents multiple simultaneous connections to the same physical device (COM/USB port)
pub struct DriverManager {
    /// Map of device_id -> driver instance
    /// Each device gets exactly one driver instance, shared via Arc<Mutex<>>
    drivers: Arc<Mutex<HashMap<String, Arc<Mutex<Box<dyn DeviceDriver>>>>>>,
}

impl DriverManager {
    pub fn new() -> Self {
        Self {
            drivers: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn register_default_drivers(&self) -> Result<(), DriverError> {
        // Drivers are created on-demand per device
        Ok(())
    }

    /// Get or create a driver instance for a specific device
    /// Returns the same driver instance for subsequent calls with the same device_id
    /// This ensures only one connection to the physical device at a time
    pub async fn get_driver_for_device(
        &self,
        device_id: &str,
        protocol: &DeviceProtocol,
    ) -> Result<Arc<Mutex<Box<dyn DeviceDriver>>>, DriverError> {
        let mut drivers = self.drivers.lock().await;
        
        // Check if driver already exists for this device
        if let Some(driver) = drivers.get(device_id) {
            tracing::trace!("Reusing existing driver instance for device {}", device_id);
            return Ok(Arc::clone(driver));
        }
        
        // Create new driver instance for this device
        let driver: Box<dyn DeviceDriver> = match protocol {
            DeviceProtocol::Atol => Box::new(AtolDriver::new()),
            DeviceProtocol::ShtrihM => Box::new(ShtrihMDriver::new()),
            DeviceProtocol::KktEmulator => Box::new(KktEmulatorDriver::new()),
            _ => {
                return Err(DriverError::DriverNotLoaded(format!(
                    "No driver available for protocol: {:?}",
                    protocol
                )))
            }
        };

        let driver_arc = Arc::new(Mutex::new(driver));
        drivers.insert(device_id.to_string(), Arc::clone(&driver_arc));
        
        tracing::debug!("Created new driver instance for device {} with protocol {:?}", device_id, protocol);
        
        Ok(driver_arc)
    }
    
    /// Legacy method - WARNING: Creates a new instance each time!
    /// Use get_driver_for_device instead to prevent multiple connections to the same device
    #[allow(dead_code)]
    pub async fn get_driver(
        &self,
        protocol: &DeviceProtocol,
    ) -> Result<Arc<Mutex<Box<dyn DeviceDriver>>>, DriverError> {
        tracing::warn!("get_driver() called - this creates a new driver instance. Consider using get_driver_for_device()");
        
        let driver: Box<dyn DeviceDriver> = match protocol {
            DeviceProtocol::Atol => Box::new(AtolDriver::new()),
            DeviceProtocol::ShtrihM => Box::new(ShtrihMDriver::new()),
            DeviceProtocol::KktEmulator => Box::new(KktEmulatorDriver::new()),
            _ => {
                return Err(DriverError::DriverNotLoaded(format!(
                    "No driver available for protocol: {:?}",
                    protocol
                )))
            }
        };

        Ok(Arc::new(Mutex::new(driver)))
    }
    
    /// Remove driver instance for a device (e.g., when device is deleted or deactivated)
    pub async fn remove_driver(&self, device_id: &str) {
        let mut drivers = self.drivers.lock().await;
        if let Some(_) = drivers.remove(device_id) {
            tracing::info!("Removed driver instance for device {}", device_id);
        }
    }

    pub fn list_supported_protocols(&self) -> Vec<DeviceProtocol> {
        vec![
            DeviceProtocol::Atol,
            DeviceProtocol::ShtrihM,
            DeviceProtocol::KktEmulator,
        ]
    }
}

impl Default for DriverManager {
    fn default() -> Self {
        Self::new()
    }
}
