use anyhow::Result;
use std::sync::mpsc;
use tray_item::{IconSource, TrayItem};

pub fn create_tray_icon() -> Result<()> {
    let mut tray = TrayItem::new("Open KKM Server", IconSource::Resource("icon"))?;

    let (tx, rx) = mpsc::channel();

    // Add menu items
    let tx_open = tx.clone();
    tray.add_menu_item("Открыть веб-интерфейс", move || {
        if let Err(e) = open::that("http://localhost:8080") {
            eprintln!("Failed to open browser: {}", e);
        }
        tx_open.send(()).unwrap();
    })?;

    tray.add_menu_item("Статус: Работает", move || {})?;

    tray.inner_mut().add_separator()?;

    let tx_quit = tx.clone();
    tray.add_menu_item("Выход", move || {
        tx_quit.send(()).unwrap();
        std::process::exit(0);
    })?;

    // Keep tray running
    println!("System Tray icon created. Right-click the tray icon to access options.");

    // Block until quit is selected
    rx.recv().ok();

    Ok(())
}
