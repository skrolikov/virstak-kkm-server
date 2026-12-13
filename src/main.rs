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
async fn main() {
    if let Err(err) = async_main().await {
        report_startup_failure(&err);
        std::process::exit(1);
    }
}

async fn async_main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let is_service_mode = args.get(1).is_some_and(|arg| arg == "--service");

    use std::path::PathBuf;
    use tracing_appender::rolling;

    let log_dir = if is_service_mode {
        let program_data = std::env::var("ProgramData")
            .unwrap_or_else(|_| ".".to_string());
        PathBuf::from(program_data).join("OpenKKMServer").join("logs")
    } else if let Ok(appdata) = std::env::var("APPDATA") {
        PathBuf::from(appdata).join("OpenKKMServer").join("logs")
    } else {
        PathBuf::from("logs")
    };

    std::fs::create_dir_all(&log_dir)?;
    let file_appender = rolling::daily(log_dir, "app.log");

    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .with_writer(std::io::stdout)
        .with_writer(file_appender)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    #[cfg(target_os = "windows")]
    {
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
                _ => {}
            }
        }
    }

    info!("Starting {} in console mode...", open_kkm_server::PRODUCT_NAME);
    run_server().await
}

fn report_startup_failure(err: &anyhow::Error) {
    let text = format!("{err:#}");
    eprintln!("{text}");
    let _ = tracing::error!("{text}");

    #[cfg(target_os = "windows")]
    if console_belongs_only_to_us() {
        show_startup_error(&text);
    }
}

#[cfg(target_os = "windows")]
fn console_belongs_only_to_us() -> bool {
    use windows::Win32::System::Console::GetConsoleProcessList;
    let mut pids = [0u32; 16];
    let count = unsafe { GetConsoleProcessList(&mut pids) };
    count == 1
}

#[cfg(target_os = "windows")]
fn show_startup_error(message: &str) {
    use windows::core::HSTRING;
    use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
    let text = HSTRING::from(message);
    let title = HSTRING::from(open_kkm_server::PRODUCT_NAME);
    unsafe {
        let _ = MessageBoxW(None, &text, &title, MB_OK | MB_ICONERROR);
    }
}

async fn run_server() -> Result<()> {
    info!("Starting {}...", open_kkm_server::PRODUCT_NAME);

    let config = Config::load()?;
    info!("Configuration loaded");

    let db_pool = db::init_database(&config.database.url).await?;
    info!("Database initialized");

    db::run_migrations(&db_pool).await?;
    info!("Database migrations completed");

    db::create_default_user(&db_pool).await?;

    let driver_manager = Arc::new(DriverManager::new());
    driver_manager.register_default_drivers()?;
    info!("Driver manager initialized");

    let queue_manager = Arc::new(Mutex::new(QueueManager::new()));
    info!("Queue manager initialized");

    let links = open_kkm_server::service::LinkBook::new();
    let health_check_service = HealthCheckService::new(
        db_pool.clone(),
        driver_manager.clone(),
        links.clone(),
    );
    let _health_check_handle = health_check_service.start();
    info!("Health check service started (checking every 30 seconds)");

    let app_state = AppState {
        bridge: open_kkm_server::bridge::runtime::Runtime::new(config.clone()),
        db_pool: db_pool.clone(),
        driver_manager: driver_manager.clone(),
        queue_manager: queue_manager.clone(),
        config: config.clone(),
        links,
    };

    info!("Starting web server on {}:{}", config.server.host, config.server.port);
    info!("Open http://{}:{} in your browser", config.server.host, config.server.port);
    api::start_server(app_state, &config.server.host, config.server.port).await?;

    Ok(())
}
