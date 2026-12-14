use crate::db::commands as db_commands;
use crate::db::devices as db_devices;
use crate::models::{Command, CommandStatus};
use crate::service::{AppState, CommandExecutor};
use serde_json::{json, Value};

const ALLOWED: &[&str] = &[
    "print_receipt",
    "open_shift",
    "close_shift",
    "x_report",
    "z_report",
    "get_serial_number",
    "get_tax_info",
];

pub fn allowed(command: &str) -> bool {
    ALLOWED.contains(&command)
}

pub async fn device_snapshot(state: &AppState) -> Value {
    match db_devices::list_devices(&state.db_pool).await {
        Ok(devices) => json!(devices
            .into_iter()
            .map(|device| {
                json!({
                    "code": device.name,
                    "active": device.is_active,
                    "protocol": device.protocol,
                })
            })
            .collect::<Vec<_>>()),
        Err(err) => {
            tracing::warn!("KKM device snapshot failed: {}", err);
            json!([])
        }
    }
}

/// Runs a fiscal command on a local device and waits until it finishes.
pub async fn execute(state: &AppState, request_id: &str, device_code: &str, command: &str, params: Value) -> Value {
    if !allowed(command) {
        return result(request_id, "failed", Value::Null, "Команда не разрешена");
    }

    let device = match db_devices::get_device_by_code(&state.db_pool, device_code).await {
        Ok(Some(device)) => device,
        Ok(None) => return result(request_id, "failed", Value::Null, "Устройство не найдено"),
        Err(err) => return result(request_id, "failed", Value::Null, &err.to_string()),
    };
    if !device.is_active {
        return result(request_id, "failed", Value::Null, "Устройство выключено");
    }

    let queued = Command::new(
        device.id,
        command.to_string(),
        params,
        state.config.server.command_timeout,
    );
    let command_id = queued.id.clone();
    let executor = CommandExecutor::new(
        state.driver_manager.clone(),
        state.queue_manager.clone(),
        state.db_pool.clone(),
    );
    if let Err(err) = executor.submit_command(queued).await {
        return result(request_id, "failed", Value::Null, &err.to_string());
    }

    let deadline = tokio::time::Instant::now()
        + std::time::Duration::from_secs(state.config.server.command_timeout as u64 + 5);
    loop {
        if tokio::time::Instant::now() >= deadline {
            return result(request_id, "timeout", Value::Null, "Касса не ответила вовремя");
        }
        match db_commands::get_command_by_id(&state.db_pool, &command_id).await {
            Ok(Some(stored)) => {
                let status = stored.get_status();
                if is_terminal(&status) {
                    let payload = stored
                        .result
                        .as_deref()
                        .and_then(|raw| serde_json::from_str::<Value>(raw).ok())
                        .unwrap_or(Value::Null);
                    let name = status_name(&status);
                    let error = if name == "completed" {
                        String::new()
                    } else {
                        payload
                            .get("error_message")
                            .and_then(Value::as_str)
                            .unwrap_or("Команда не выполнена")
                            .to_string()
                    };
                    return result(request_id, name, payload, &error);
                }
            }
            Ok(None) => return result(request_id, "failed", Value::Null, "Команда исчезла из очереди"),
            Err(err) => return result(request_id, "failed", Value::Null, &err.to_string()),
        }
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
}

fn is_terminal(status: &CommandStatus) -> bool {
    matches!(
        status,
        CommandStatus::Completed
            | CommandStatus::Failed
            | CommandStatus::Timeout
            | CommandStatus::Cancelled
    )
}

fn status_name(status: &CommandStatus) -> &'static str {
    match status {
        CommandStatus::Queued => "queued",
        CommandStatus::Processing => "processing",
        CommandStatus::Completed => "completed",
        CommandStatus::Failed => "failed",
        CommandStatus::Timeout => "timeout",
        CommandStatus::Cancelled => "cancelled",
    }
}

fn result(request_id: &str, status: &str, payload: Value, error: &str) -> Value {
    json!({
        "type": "result",
        "requestId": request_id,
        "status": status,
        "result": payload,
        "error": error,
    })
}
