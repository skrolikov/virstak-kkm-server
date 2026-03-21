#[cfg(target_os = "windows")]
pub mod service;

#[cfg(target_os = "windows")]
pub use service::{install_service, run_service, uninstall_service};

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
