use crate::db::devices::list_devices;
use crate::drivers::manager::DriverManager;
use crate::error::AppError;
use crate::service::LinkBook;
use sqlx::SqlitePool;
use std::sync::Arc;
use tokio::time::{interval, Duration};

/// Health check service that monitors device status periodically
pub struct HealthCheckService {
    pool: SqlitePool,
    driver_manager: Arc<DriverManager>,
    links: LinkBook,
    check_interval: Duration,
}

impl HealthCheckService {
    /// Create a new health check service
    pub fn new(pool: SqlitePool, driver_manager: Arc<DriverManager>, links: LinkBook) -> Self {
        Self {
            pool,
            driver_manager,
            links,
            check_interval: Duration::from_secs(30),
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

        let driver = self.driver_manager.get_driver_for_device(&device.id, &protocol).await?;

        let mut driver_guard = driver.lock().await;

        let connection_params = device.get_connection_params();

        match driver_guard.connect(&connection_params).await {
            Ok(_) => {
                tracing::debug!("Connected to device {} ({}) for health check", device.name, device.id);
            }
            Err(e) => {
                let _ = driver_guard.disconnect().await;
                self.links
                    .record(&device.id, false, format!("нет связи: {e}"))
                    .await;
                tracing::warn!(
                    "Device {} ({}) is OFFLINE (connection failed: {}). Will retry.",
                    device.name,
                    device.id,
                    e
                );
                return Ok(());
            }
        }

        match driver_guard.get_device_status().await {
            Ok(status) => {
                let online = status.is_online && status.is_connected;
                let detail = if online {
                    if status.shift_opened {
                        "на связи, смена открыта".to_string()
                    } else {
                        "на связи".to_string()
                    }
                } else if !status.errors.is_empty() {
                    status.errors.join("; ")
                } else {
                    "касса не отвечает".to_string()
                };
                if !online {
                    let _ = driver_guard.disconnect().await;
                }
                self.links.record(&device.id, online, detail).await;
                tracing::info!(
                    "Health check: {} ({}) online={}",
                    device.name,
                    device.id,
                    online
                );
                Ok(())
            }
            Err(e) => {
                let _ = driver_guard.disconnect().await;
                self.links
                    .record(&device.id, false, format!("обрыв, переподключение: {e}"))
                    .await;
                tracing::warn!(
                    "Device {} ({}) dropped the link ({}). Connection closed and will be opened again.",
                    device.name,
                    device.id,
                    e
                );
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_health_check_service_creation() {
        let pool = SqlitePool::connect(":memory:").await.unwrap();
        let driver_manager = Arc::new(DriverManager::new());

        let service = HealthCheckService::new(pool, driver_manager, crate::service::LinkBook::new());
        assert_eq!(service.check_interval, Duration::from_secs(30));
    }
}
