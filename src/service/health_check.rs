use crate::db::devices::list_devices;
use crate::drivers::manager::DriverManager;
use crate::error::AppError;
use sqlx::SqlitePool;
use std::sync::Arc;
use tokio::time::{interval, Duration};

/// Health check service that monitors device status periodically
pub struct HealthCheckService {
    pool: SqlitePool,
    driver_manager: Arc<DriverManager>,
    check_interval: Duration,
}

impl HealthCheckService {
    /// Create a new health check service
    pub fn new(pool: SqlitePool, driver_manager: Arc<DriverManager>) -> Self {
        Self {
            pool,
            driver_manager,
            check_interval: Duration::from_secs(30), // 30 seconds
        }
    }

    /// Start the health check service in the background
    pub fn start(self) -> tokio::task::JoinHandle<()> {
        tokio::spawn(async move {
            self.run().await;
        })
    }

    /// Main health check loop
    async fn run(self) {
        let mut ticker = interval(self.check_interval);
        tracing::info!("Health check service started (interval: {:?})", self.check_interval);

        loop {
            ticker.tick().await;
            tracing::trace!("Health check tick - starting device check");
            
            if let Err(e) = self.check_all_devices().await {
                tracing::error!("Health check failed: {}", e);
            }
        }
    }

    /// Check health of all active devices
    async fn check_all_devices(&self) -> Result<(), AppError> {
        // Get all active devices from database
        let devices = list_devices(&self.pool).await?;
        
        let active_devices: Vec<_> = devices.into_iter()
            .filter(|d| d.is_active)
            .collect();

        if active_devices.is_empty() {
            tracing::debug!("Health check: No active devices to check");
            return Ok(());
        }

        tracing::info!("Health check: Checking {} active device(s)", active_devices.len());

        for device in active_devices {
            if let Err(e) = self.check_device_health(&device).await {
                tracing::warn!(
                    "Health check failed for device {} ({}): {}",
                    device.name,
                    device.id,
                    e
                );
            }
        }

        Ok(())
    }

    /// Check health of a single device
    async fn check_device_health(&self, device: &crate::models::Device) -> Result<(), AppError> {
        let protocol = device.get_protocol();
        
        // Get the shared driver instance for this device
        // This ensures we don't create multiple connections to the same physical device
        let driver = self.driver_manager.get_driver_for_device(&device.id, &protocol).await?;
        
        // Lock the driver and get device status
        let mut driver_guard = driver.lock().await;
        
        // Connect to device for health check
        let connection_params = device.get_connection_params();
        
        match driver_guard.connect(&connection_params).await {
            Ok(_) => {
                tracing::debug!("Connected to device {} ({}) for health check", device.name, device.id);
            }
            Err(e) => {
                tracing::debug!(
                    "Failed to connect to device {} ({}): {}",
                    device.name,
                    device.id,
                    e
                );
                // Device is offline, log and return
                tracing::warn!(
                    "Device {} ({}) is OFFLINE (connection failed: {})",
                    device.name,
                    device.id,
                    e
                );
                return Ok(()); // Don't fail the entire health check
            }
        }
        
        // Try to get device status
        match driver_guard.get_device_status().await {
            Ok(status) => {
                tracing::info!(
                    "Health check OK: {} ({}) - online={}, connected={}, shift_opened={}",
                    device.name,
                    device.id,
                    status.is_online,
                    status.is_connected,
                    status.shift_opened
                );

                // Log status changes
                if !status.is_online {
                    tracing::warn!(
                        "Device {} ({}) is OFFLINE",
                        device.name,
                        device.id
                    );
                }

                if !status.errors.is_empty() {
                    tracing::warn!(
                        "Device {} ({}) has errors: {:?}",
                        device.name,
                        device.id,
                        status.errors
                    );
                }

                if !status.warnings.is_empty() {
                    tracing::info!(
                        "Device {} ({}) has warnings: {:?}",
                        device.name,
                        device.id,
                        status.warnings
                    );
                }

                // Note: We don't disconnect here - connection is reused
                // The shared driver instance stays connected for subsequent operations
                
                Ok(())
            }
            Err(e) => {
                tracing::warn!(
                    "Failed to get status for device {} ({}): {}",
                    device.name,
                    device.id,
                    e
                );
                
                // Don't disconnect on error either - let Drop handle it
                
                Ok(()) // Return Ok to not fail the entire health check
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_health_check_service_creation() {
        // This is a basic test to ensure the service can be created
        // More comprehensive tests would require mocking the database and driver manager
        let pool = SqlitePool::connect(":memory:").await.unwrap();
        let driver_manager = Arc::new(DriverManager::new());
        
        let service = HealthCheckService::new(pool, driver_manager);
        assert_eq!(service.check_interval, Duration::from_secs(30));
    }
}
