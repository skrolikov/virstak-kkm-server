use anyhow::Result;
use std::ffi::OsString;
use std::time::Duration;
use windows_service::{
    define_windows_service,
    service::{
        ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus,
        ServiceType,
    },
    service_control_handler::{self, ServiceControlHandlerResult},
    service_dispatcher,
};

const SERVICE_NAME: &str = "OpenKKMServer";
const SERVICE_TYPE: ServiceType = ServiceType::OWN_PROCESS;

define_windows_service!(ffi_service_main, service_main);

pub fn run_service() -> Result<()> {
    // Register the service with the system
    service_dispatcher::start(SERVICE_NAME, ffi_service_main)?;
    Ok(())
}

fn service_main(_arguments: Vec<OsString>) {
    if let Err(e) = run_service_impl() {
        tracing::error!("Service error: {}", e);
    }
}

fn run_service_impl() -> Result<()> {
    let (shutdown_tx, mut shutdown_rx) = tokio::sync::mpsc::channel::<()>(1);

    // Define service control handler
    let event_handler = move |control_event| -> ServiceControlHandlerResult {
        match control_event {
            ServiceControl::Stop | ServiceControl::Shutdown => {
                let _ = shutdown_tx.try_send(());
                ServiceControlHandlerResult::NoError
            }
            ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
            _ => ServiceControlHandlerResult::NotImplemented,
        }
    };

    // Register service control handler
    let status_handle = service_control_handler::register(SERVICE_NAME, event_handler)?;

    // Tell Windows that service is starting
    status_handle.set_service_status(ServiceStatus {
        service_type: SERVICE_TYPE,
        current_state: ServiceState::StartPending,
        controls_accepted: ServiceControlAccept::empty(),
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::default(),
        process_id: None,
    })?;

    // Start the actual service
    let runtime = tokio::runtime::Runtime::new()?;
    let server_handle = runtime.spawn(async move {
        if let Err(e) = run_server().await {
            tracing::error!("Server error: {}", e);
        }
    });

    // Tell Windows that service is running
    status_handle.set_service_status(ServiceStatus {
        service_type: SERVICE_TYPE,
        current_state: ServiceState::Running,
        controls_accepted: ServiceControlAccept::STOP | ServiceControlAccept::SHUTDOWN,
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::default(),
        process_id: None,
    })?;

    tracing::info!("Service started successfully");

    // Wait for shutdown signal
    runtime.block_on(async {
        shutdown_rx.recv().await;
    });

    tracing::info!("Shutting down service...");

    // Tell Windows that service is stopping
    status_handle.set_service_status(ServiceStatus {
        service_type: SERVICE_TYPE,
        current_state: ServiceState::StopPending,
        controls_accepted: ServiceControlAccept::empty(),
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::from_secs(5),
        process_id: None,
    })?;

    // Stop the server
    server_handle.abort();

    // Tell Windows that service has stopped
    status_handle.set_service_status(ServiceStatus {
        service_type: SERVICE_TYPE,
        current_state: ServiceState::Stopped,
        controls_accepted: ServiceControlAccept::empty(),
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::default(),
        process_id: None,
    })?;

    tracing::info!("Service stopped");

    Ok(())
}

async fn run_server() -> Result<()> {
    use crate::{api, config::Config, db, drivers::DriverManager, queue::QueueManager, service::AppState};
    use std::sync::Arc;
    use tokio::sync::Mutex;

    // Initialize
    let config = Config::load()?;
    let db_pool = db::init_database(&config.database.url).await?;
    db::run_migrations(&db_pool).await?;
    db::create_default_user(&db_pool).await?;

    let driver_manager = Arc::new(DriverManager::new());
    driver_manager.register_default_drivers()?;

    let queue_manager = Arc::new(Mutex::new(QueueManager::new()));

    let app_state = AppState {
        db_pool: db_pool.clone(),
        driver_manager: driver_manager.clone(),
        queue_manager: queue_manager.clone(),
        config: config.clone(),
    };

    // Start web server
    api::start_server(app_state, &config.server.host, config.server.port).await?;

    Ok(())
}

pub fn install_service() -> Result<()> {
    use std::env;
    use windows_service::{
        service::{ServiceAccess, ServiceErrorControl, ServiceInfo, ServiceStartType, ServiceState},
        service_manager::{ServiceManager, ServiceManagerAccess},
    };

    let manager_access = ServiceManagerAccess::CONNECT | ServiceManagerAccess::CREATE_SERVICE;
    let service_manager = ServiceManager::local_computer(None::<&str>, manager_access)?;

    // First, try to uninstall existing service if it exists
    let service_access = ServiceAccess::QUERY_STATUS | ServiceAccess::STOP | ServiceAccess::DELETE;
    if let Ok(existing_service) = service_manager.open_service(SERVICE_NAME, service_access) {
        println!("Found existing service, removing it...");

        let service_status = existing_service.query_status()?;
        if service_status.current_state != ServiceState::Stopped {
            println!("Stopping existing service...");
            existing_service.stop()?;
            // Wait for service to stop
            std::thread::sleep(Duration::from_secs(2));
        }

        println!("Deleting existing service...");
        existing_service.delete()?;
        println!("Existing service removed.");
    }

    let service_binary_path = env::current_exe()?;

    let service_info = ServiceInfo {
        name: OsString::from(SERVICE_NAME),
        display_name: OsString::from("Open KKM Server"),
        service_type: SERVICE_TYPE,
        start_type: ServiceStartType::AutoStart,
        error_control: ServiceErrorControl::Normal,
        executable_path: service_binary_path,
        launch_arguments: vec![OsString::from("--service")],
        dependencies: vec![],
        account_name: None,
        account_password: None,
    };

    let service = service_manager.create_service(&service_info, ServiceAccess::CHANGE_CONFIG)?;
    service.set_description("Windows Service for managing cash register equipment")?;

    println!("Service installed successfully!");
    println!("Service name: {}", SERVICE_NAME);
    println!("You can start it with: sc start {}", SERVICE_NAME);

    Ok(())
}

pub fn uninstall_service() -> Result<()> {
    use windows_service::{
        service::ServiceAccess,
        service_manager::{ServiceManager, ServiceManagerAccess},
    };

    let manager_access = ServiceManagerAccess::CONNECT;
    let service_manager = ServiceManager::local_computer(None::<&str>, manager_access)?;

    let service_access = ServiceAccess::QUERY_STATUS | ServiceAccess::STOP | ServiceAccess::DELETE;
    let service = service_manager.open_service(SERVICE_NAME, service_access)?;

    let service_status = service.query_status()?;
    if service_status.current_state != ServiceState::Stopped {
        println!("Stopping service...");
        service.stop()?;
        // Wait for service to stop
        std::thread::sleep(Duration::from_secs(2));
    }

    println!("Deleting service...");
    service.delete()?;

    println!("Service uninstalled successfully!");

    Ok(())
}
