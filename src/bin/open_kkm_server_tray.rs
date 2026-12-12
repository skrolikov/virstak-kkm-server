//! System tray helper for Open KKM Server (Windows only).

#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(not(windows))]
fn main() {
    eprintln!("open-kkm-server-tray is only supported on Windows.");
    std::process::exit(1);
}

#[cfg(windows)]
fn main() {
    if let Err(e) = run_tray() {
        eprintln!("open-kkm-server-tray: {e:#}");
        std::process::exit(1);
    }
}

#[cfg(windows)]
#[derive(Debug)]
enum UserEvent {
    Tray,
    Menu(tray_icon::menu::MenuEvent),
    Tick,
}

#[cfg(windows)]
fn run_tray() -> anyhow::Result<()> {
    use anyhow::Context;
    use muda::{Menu, MenuId, MenuItem, PredefinedMenuItem};
    use std::cell::RefCell;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;
    use std::time::Duration;
    use tao::event::{Event, StartCause};
    use tao::event_loop::{ControlFlow, EventLoopBuilder};
    use tray_icon::menu::MenuEvent;
    use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};
    use windows::core::HSTRING;
    use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
    use windows_service::service::{ServiceAccess, ServiceState};
    use windows_service::service_manager::{ServiceManager, ServiceManagerAccess};

    const SERVICE_NAME: &str = "OpenKKMServer";

    fn program_data_settings() -> PathBuf {
        let pd = std::env::var_os("ProgramData").unwrap_or_default();
        PathBuf::from(pd).join("OpenKKMServer").join("settings.json")
    }

    fn appdata_settings() -> PathBuf {
        let ad = std::env::var_os("APPDATA").unwrap_or_default();
        PathBuf::from(ad).join("OpenKKMServer").join("settings.json")
    }

    fn settings_ui_url() -> String {
        for p in [
            program_data_settings(),
            appdata_settings(),
            PathBuf::from("settings.json"),
        ] {
            if let Ok(u) = read_settings_url(&p) {
                return u;
            }
        }
        "http://127.0.0.1:8080/ui#/login".to_string()
    }

    fn read_settings_url(path: &Path) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let text = std::fs::read_to_string(path)?;
        let v: serde_json::Value = serde_json::from_str(&text)?;
        let host = v["server"]["host"].as_str().unwrap_or("127.0.0.1");
        let host = match host {
            "0.0.0.0" | "::" | "" => "127.0.0.1",
            other => other,
        };
        let port = v["server"]["port"].as_u64().unwrap_or(8080) as u16;
        Ok(format!("http://{}:{}/ui#/login", host, port))
    }

    fn scm_connect() -> windows_service::Result<ServiceManager> {
        ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)
    }

    fn is_service_running() -> bool {
        query_service_state()
            .map(|s| s == ServiceState::Running)
            .unwrap_or(false)
    }

    fn query_service_state() -> windows_service::Result<ServiceState> {
        let scm = scm_connect()?;
        let svc = scm.open_service(SERVICE_NAME, ServiceAccess::QUERY_STATUS)?;
        Ok(svc.query_status()?.current_state)
    }

    fn start_service_blocking() -> anyhow::Result<()> {
        let scm = scm_connect().context("SCM connect")?;
        let svc = scm
            .open_service(
                SERVICE_NAME,
                ServiceAccess::QUERY_STATUS | ServiceAccess::START,
            )
            .context("open service")?;
        if svc.query_status()?.current_state == ServiceState::Running {
            return Ok(());
        }
        let no_args: &[std::ffi::OsString] = &[];
        svc.start(no_args).map_err(|e| anyhow::anyhow!("{e}"))?;
        for _ in 0..60 {
            std::thread::sleep(Duration::from_millis(500));
            let st = svc.query_status()?.current_state;
            if st == ServiceState::Running {
                return Ok(());
            }
            if st == ServiceState::Stopped {
                anyhow::bail!("Service failed to start (state Stopped)");
            }
        }
        anyhow::bail!("Service did not reach Running in time");
    }

    fn stop_service_blocking() -> anyhow::Result<()> {
        let scm = scm_connect().context("SCM connect")?;
        let svc = scm
            .open_service(
                SERVICE_NAME,
                ServiceAccess::QUERY_STATUS | ServiceAccess::STOP,
            )
            .context("open service")?;
        if svc.query_status()?.current_state == ServiceState::Stopped {
            return Ok(());
        }
        svc.stop().map_err(|e| anyhow::anyhow!("{e}"))?;
        for _ in 0..120 {
            std::thread::sleep(Duration::from_millis(250));
            if svc.query_status()?.current_state == ServiceState::Stopped {
                return Ok(());
            }
        }
        anyhow::bail!("Service did not stop in time");
    }

    fn show_error(msg: &str) {
        let text = HSTRING::from(msg);
        let title = HSTRING::from("Open KKM Server");
        unsafe {
            let _ = MessageBoxW(None, &text, &title, MB_OK | MB_ICONERROR);
        }
    }

    /// ShellExecute on a worker thread. `open::that` starts PowerShell and waits
    /// for it on the tray UI thread, inside the menu message loop, which crashes
    /// the process (access violation) when the user clicks Settings.
    fn open_browser(url: String) {
        std::thread::spawn(move || {
            use windows::Win32::UI::Shell::ShellExecuteW;
            use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

            let operation = HSTRING::from("open");
            let file = HSTRING::from(&url);
            let code = unsafe {
                ShellExecuteW(None, &operation, &file, None, None, SW_SHOWNORMAL).0 as isize
            };
            if code <= 32 {
                show_error(&format!(
                    "Не удалось открыть браузер (код {code}).\n{url}"
                ));
            }
        });
    }

    fn load_tray_icon() -> anyhow::Result<Icon> {
        let exe = std::env::current_exe().context("current_exe")?;
        let exe_dir = exe
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));

        let candidates = [
            exe_dir.join("icon.ico"),
            exe_dir.join("installer").join("icon.ico"),
            exe_dir.join("..").join("..").join("installer").join("icon.ico"),
        ];

        for candidate in candidates {
            if candidate.exists() {
                return Icon::from_path(&candidate, None)
                    .map_err(|e| anyhow::anyhow!("{}: {e}", candidate.display()));
            }
        }

        Icon::from_rgba(vec![0, 120, 200, 255], 1, 1).context("fallback tray icon")
    }

    fn sync_menu_state(start: &MenuItem, stop: &MenuItem, settings: &MenuItem) {
        let running = is_service_running();
        start.set_enabled(!running);
        stop.set_enabled(running);
        settings.set_enabled(running);
    }

    let id_start = MenuId::new("tray_start");
    let id_stop = MenuId::new("tray_stop");
    let id_settings = MenuId::new("tray_settings");
    let id_quit = MenuId::new("tray_quit");

    let start_item = MenuItem::with_id(id_start.clone(), "Запустить", true, None);
    let stop_item = MenuItem::with_id(id_stop.clone(), "Остановить", true, None);
    let settings_item = MenuItem::with_id(id_settings.clone(), "Настройки", false, None);
    let quit_item = MenuItem::with_id(id_quit.clone(), "Выйти", true, None);

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();

    let proxy_tray = event_loop.create_proxy();
    TrayIconEvent::set_event_handler(Some(move |_e| {
        let _ = proxy_tray.send_event(UserEvent::Tray);
    }));
    let proxy_menu = event_loop.create_proxy();
    MenuEvent::set_event_handler(Some(move |e| {
        let _ = proxy_menu.send_event(UserEvent::Menu(e));
    }));

    let proxy_tick = event_loop.create_proxy();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(2));
        let _ = proxy_tick.send_event(UserEvent::Tick);
    });

    let start_i = start_item.clone();
    let stop_i = stop_item.clone();
    let settings_i = settings_item.clone();

    let tray_holder: Rc<RefCell<Option<TrayIcon>>> = Rc::new(RefCell::new(None));

    event_loop.run(move |event, _elwt, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::NewEvents(StartCause::Init) => {
                let menu = Menu::new();
                if let Err(e) = menu.append(&start_item) {
                    show_error(&format!("Меню: {e}"));
                    *control_flow = ControlFlow::Exit;
                    return;
                }
                if menu.append(&stop_item).is_err()
                    || menu.append(&PredefinedMenuItem::separator()).is_err()
                    || menu.append(&settings_item).is_err()
                    || menu.append(&PredefinedMenuItem::separator()).is_err()
                    || menu.append(&quit_item).is_err()
                {
                    show_error("Не удалось собрать меню трея.");
                    *control_flow = ControlFlow::Exit;
                    return;
                }

                let icon = match load_tray_icon() {
                    Ok(i) => i,
                    Err(e) => {
                        show_error(&format!("Не удалось загрузить иконку: {e}"));
                        Icon::from_rgba(vec![0, 120, 200, 255], 1, 1).expect("fallback icon")
                    }
                };
                match TrayIconBuilder::new()
                    .with_menu(Box::new(menu))
                    .with_tooltip("Open KKM Server")
                    .with_icon(icon)
                    .build()
                {
                    Ok(tray) => *tray_holder.borrow_mut() = Some(tray),
                    Err(e) => {
                        show_error(&format!("Не удалось создать иконку трея: {e}"));
                        *control_flow = ControlFlow::Exit;
                        return;
                    }
                }
                sync_menu_state(&start_i, &stop_i, &settings_i);
            }
            Event::UserEvent(UserEvent::Menu(ev)) => {
                if ev.id() == &id_start {
                    if let Err(e) = start_service_blocking() {
                        show_error(&format!(
                            "Не удалось запустить службу.\n\
                             Скорее всего, приложению не хватает прав на управление службой.\n\
                             Переустановите сервис/приложение новой сборкой или запустите действие с правами администратора.\n\n{e}"
                        ));
                    }
                    sync_menu_state(&start_i, &stop_i, &settings_i);
                } else if ev.id() == &id_stop {
                    if let Err(e) = stop_service_blocking() {
                        show_error(&format!(
                            "Не удалось остановить службу.\n\
                             Скорее всего, приложению не хватает прав на управление службой.\n\
                             Переустановите сервис/приложение новой сборкой или запустите действие с правами администратора.\n\n{e}"
                        ));
                    }
                    sync_menu_state(&start_i, &stop_i, &settings_i);
                } else if ev.id() == &id_settings {
                    if !is_service_running() {
                        return;
                    }
                    open_browser(settings_ui_url());
                } else if ev.id() == &id_quit {
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::UserEvent(UserEvent::Tick) => {
                sync_menu_state(&start_i, &stop_i, &settings_i);
            }
            Event::UserEvent(UserEvent::Tray) => {}
            _ => {}
        }
    });
}
