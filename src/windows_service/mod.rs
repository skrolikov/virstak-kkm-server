#[cfg(target_os = "windows")]
pub mod service;

#[cfg(target_os = "windows")]
pub mod tray;

#[cfg(target_os = "windows")]
pub use service::{run_service, install_service, uninstall_service};

#[cfg(target_os = "windows")]
pub use tray::create_tray_icon;

// Placeholder for non-Windows platforms
#[cfg(not(target_os = "windows"))]
pub fn run_service() -> anyhow::Result<()> {
    println!("Windows Service is only supported on Windows");
    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn install_service() -> anyhow::Result<()> {
    println!("Windows Service is only supported on Windows");
    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn uninstall_service() -> anyhow::Result<()> {
    println!("Windows Service is only supported on Windows");
    Ok(())
}
