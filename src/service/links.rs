use chrono::{DateTime, Utc};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Last known link between this PC and a cash register.
#[derive(Debug, Clone, Serialize)]
pub struct DeviceLink {
    pub device_id: String,
    pub online: bool,
    pub detail: String,
    pub checked_at: DateTime<Utc>,
}

#[derive(Clone, Default)]
pub struct LinkBook {
    inner: Arc<Mutex<HashMap<String, DeviceLink>>>,
}

impl LinkBook {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn record(&self, device_id: &str, online: bool, detail: impl Into<String>) {
        let link = DeviceLink {
            device_id: device_id.to_string(),
            online,
            detail: detail.into(),
            checked_at: Utc::now(),
        };
        self.inner.lock().await.insert(device_id.to_string(), link);
    }

    pub async fn list(&self) -> Vec<DeviceLink> {
        let guard = self.inner.lock().await;
        let mut items: Vec<_> = guard.values().cloned().collect();
        items.sort_by(|a, b| a.device_id.cmp(&b.device_id));
        items
    }
}
