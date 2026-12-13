use crate::config::Config;
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct Runtime {
    pub config: Arc<Mutex<Config>>,
    pub status: Arc<Mutex<Value>>,
    pub task: Arc<Mutex<Option<tokio::task::JoinHandle<()>>>>,
}

impl Runtime {
    pub fn new(config: Config) -> Self {
        Self {
            config: Arc::new(Mutex::new(config)),
            status: Arc::new(Mutex::new(
                json!({"online": false, "detail": "Связь с VIRSTAK ещё не установлена"}),
            )),
            task: Arc::new(Mutex::new(None)),
        }
    }
}
