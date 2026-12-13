use crate::config::Config;
use crate::db::DbPool;
use crate::drivers::DriverManager;
use crate::queue::QueueManager;
use std::sync::Arc;
use tokio::sync::Mutex;

pub mod command_executor;
pub mod health_check;
pub mod links;

pub use command_executor::CommandExecutor;
pub use health_check::HealthCheckService;
pub use links::LinkBook;

#[derive(Clone)]
pub struct AppState {
    pub bridge: crate::bridge::runtime::Runtime,
    pub db_pool: DbPool,
    pub driver_manager: Arc<DriverManager>,
    pub queue_manager: Arc<Mutex<QueueManager>>,
    pub config: Config,
    pub links: LinkBook,
}
