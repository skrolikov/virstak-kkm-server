use crate::db::devices as db_devices;
use crate::service::AppState;
use crate::Result;
use axum::{extract::State, Json};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct DashboardStats {
    /// Всего устройств в системе
    pub total_devices: usize,
    /// Активных устройств (is_active = true)
    pub active_devices: usize,
    /// Неактивных устройств
    pub inactive_devices: usize,
    /// Устройств онлайн (подключены)
    pub online_devices: usize,
    /// Устройств оффлайн (не подключены)
    pub offline_devices: usize,
}

#[utoipa::path(
    get,
    path = "/api/dashboard/stats",
    tag = "dashboard",
    responses(
        (status = 200, description = "Статистика устройств", body = DashboardStats),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_dashboard_stats(
    State(state): State<AppState>,
) -> Result<Json<DashboardStats>> {
    // Get all devices
    let devices = db_devices::list_devices(&state.db_pool).await?;
    
    let total_devices = devices.len();
    let active_devices = devices.iter().filter(|d| d.is_active).count();
    let inactive_devices = total_devices - active_devices;
    
    // Check online/offline status for active devices
    let mut online_devices = 0;
    let mut offline_devices = 0;
    
    for device in devices.iter().filter(|d| d.is_active) {
        let protocol = device.get_protocol();
        
        // Get the shared driver instance for this device
        if let Ok(driver) = state.driver_manager.get_driver_for_device(&device.id, &protocol).await {
            let driver_guard = driver.lock().await;
            
            // Check if device is connected
            if driver_guard.is_connected() {
                online_devices += 1;
            } else {
                offline_devices += 1;
            }
        } else {
            // If can't get driver, consider offline
            offline_devices += 1;
        }
    }
    
    tracing::debug!(
        "Dashboard stats: total={}, active={}, inactive={}, online={}, offline={}",
        total_devices,
        active_devices,
        inactive_devices,
        online_devices,
        offline_devices
    );
    
    Ok(Json(DashboardStats {
        total_devices,
        active_devices,
        inactive_devices,
        online_devices,
        offline_devices,
    }))
}
