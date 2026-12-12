pub const PRODUCT_NAME: &str = "VIRSTAK KKM Server";

pub mod api;
pub mod bridge;
pub mod config;
pub mod db;
pub mod drivers;
pub mod models;
pub mod queue;
pub mod service;
pub mod error;
pub mod windows_service;

pub use error::{AppError, Result};
