use anyhow::Result;
use open_kkm_server::{
    api,
    config::Config,
    db,
    drivers::DriverManager,
    queue::QueueManager,
    service::{AppState, HealthCheckService},
};
use std::env;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

#[cfg(target_os = "windows")]
use open_kkm_server::windows_service;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    // Parse command line arguments
    let args: Vec<String> = env::args().collect();

    #[cfg(target_os = "windows")]
    {
        // Handle Windows Service commands
        if args.len() > 1 {
            match args[1].as_str() {
                "--service" => {
                    info!("Running as Windows Service");
                    return windows_service::run_service();
                }
                "--install-service" => {
                    return windows_service::install_service();
                }
                "--uninstall-service" => {
                    return windows_service::uninstall_service();
                }
                "--tray" => {
                    info!("Starting with System Tray icon");
                    tokio::spawn(async {
                        run_server().await.ok();
                    });
                    return windows_service::create_tray_icon();
                }
                _ => {}
            }
        }
    }

    // Normal mode - run server directly
    info!("Starting Open KKM Server in console mode...");
    run_server().await
}

async fn run_server() -> Result<()> {
    info!("Starting Open KKM Server...");

    // Load configuration
    let config = Config::load()?;
    info!("Configuration loaded");

    // Initialize database
    let db_pool = db::init_database(&config.database.url).await?;
    info!("Database initialized");

    // Run migrations
    db::run_migrations(&db_pool).await?;
    info!("Database migrations completed");

    // Create default admin user if not exists
    db::create_default_user(&db_pool).await?;

    // Initialize driver manager
    let driver_manager = Arc::new(DriverManager::new());
    driver_manager.register_default_drivers()?;
    info!("Driver manager initialized");

    // Initialize queue manager
    let queue_manager = Arc::new(Mutex::new(QueueManager::new()));
    info!("Queue manager initialized");

    // Start health check service
    let health_check_service = HealthCheckService::new(
        db_pool.clone(),
        driver_manager.clone(),
    );
    let _health_check_handle = health_check_service.start();
    info!("Health check service started (checking every 30 seconds)");

    // Create application state
    let app_state = AppState {
        db_pool: db_pool.clone(),
        driver_manager: driver_manager.clone(),
        queue_manager: queue_manager.clone(),
        config: config.clone(),
    };

    // Start web server
    info!("Starting web server on {}:{}", config.server.host, config.server.port);
    info!("Open http://{}:{} in your browser", config.server.host, config.server.port);
    api::start_server(app_state, &config.server.host, config.server.port).await?;

    Ok(())
}
