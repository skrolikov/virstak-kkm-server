pub mod dispatch;
pub mod runtime;

use crate::config::VirstakConfig;
use crate::service::AppState;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_tungstenite::{connect_async, tungstenite::Message};

pub async fn spawn(mut state: AppState) {
    let runtime = state.bridge.clone();
    let mut task = runtime.task.lock().await;
    if let Some(previous) = task.take() {
        previous.abort();
        let _ = previous.await;
    }
    state.config = runtime.config.lock().await.clone();
    *runtime.status.lock().await = json!({"online": false, "detail": "Подключение к VIRSTAK…"});
    if !state.config.virstak.is_linked() {
        *runtime.status.lock().await = json!({"online": false, "detail": "Компьютер не подключён к VIRSTAK. Введите код подключения ниже"});
        tracing::info!("VIRSTAK location link is off");
        return;
    }
    *task = Some(tokio::spawn(async move {
        run(state).await;
    }));
}

async fn run(state: AppState) {
    let mut delay = Duration::from_secs(1);
    loop {
        let outcome = session(&state).await;
        let detail = match &outcome {
            Ok(()) => "Соединение с VIRSTAK закрыто. Повторное подключение…".to_string(),
            Err(err) => format!(
                "Не удалось подключиться к VIRSTAK: {}",
                safe_error(&err.to_string(), &state.config.virstak.agent_token)
            ),
        };
        *state.bridge.status.lock().await = json!({"online": false, "detail": detail});
        match outcome {
            Ok(()) => tracing::info!("VIRSTAK KKM link closed"),
            Err(_) => tracing::warn!("{}", detail),
        }
        tokio::time::sleep(delay).await;
        delay = (delay * 2).min(Duration::from_secs(30));
    }
}

async fn session(state: &AppState) -> anyhow::Result<()> {
    let link = &state.config.virstak;
    let url = agent_url(link)?;
    tracing::info!(
        "Connecting VIRSTAK KKM agent for location {}",
        link.location_id
    );
    let (socket, _) =
        tokio::time::timeout(Duration::from_secs(15), connect_async(url.as_str())).await??;
    let (mut write, mut read) = socket.split();
    let (outbound, mut inbound) = mpsc::unbounded_channel::<String>();

    let devices = dispatch::device_snapshot(state).await;
    let _ = outbound.send(json!({"type": "devices", "devices": devices}).to_string());

    let mut linked = false;
    loop {
        let message = tokio::select! {
            message = inbound.recv() => {
                if let Some(message) = message {
                    tokio::time::timeout(Duration::from_secs(10), write.send(Message::Text(message))).await??;
                }
                continue;
            }
            message = tokio::time::timeout(Duration::from_secs(70), read.next()) => {
                match message? { Some(message) => message?, None => break }
            }
        };
        if matches!(message, Message::Close(_)) {
            break;
        }
        let Message::Text(text) = message else {
            continue;
        };
        let value: Value = match serde_json::from_str(&text) {
            Ok(value) => value,
            Err(_) => continue,
        };
        match value.get("type").and_then(Value::as_str) {
            Some("welcome") => {
                let remote_location = value
                    .get("locationId")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                if remote_location != link.location_id.trim() {
                    anyhow::bail!(
                        "agent token belongs to location {}, settings expect {}",
                        remote_location,
                        link.location_id
                    );
                }
                tracing::info!("VIRSTAK KKM agent online for location {}", remote_location);
                linked = true;
                *state.bridge.status.lock().await = json!({"online": true, "detail": "Связь с VIRSTAK установлена", "location_id": remote_location});
            }
            Some("ping") => {
                let _ = outbound.send(json!({"type": "pong"}).to_string());
                let devices = dispatch::device_snapshot(state).await;
                let _ = outbound.send(json!({"type": "devices", "devices": devices}).to_string());
            }
            Some("command") if linked => {
                let request_id = value
                    .get("requestId")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let device_code = value
                    .get("deviceCode")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let command = value
                    .get("command")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let params = value.get("params").cloned().unwrap_or_else(|| json!({}));
                let reply_to = outbound.clone();
                let state = state.clone();
                tokio::spawn(async move {
                    let reply =
                        dispatch::execute(&state, &request_id, &device_code, &command, params)
                            .await;
                    let _ = reply_to.send(reply.to_string());
                });
            }
            _ => {}
        }
    }

    drop(outbound);
    Ok(())
}

fn safe_error(error: &str, token: &str) -> String {
    if token.trim().is_empty() {
        error.to_string()
    } else {
        error.replace(token.trim(), "[скрыто]")
    }
}

fn agent_url(link: &VirstakConfig) -> anyhow::Result<url::Url> {
    let mut base = http_base(&link.core_url)?;
    base.set_path("/api/kkm/agent");
    let scheme = match base.scheme() {
        "https" => "wss",
        "http" => "ws",
        "wss" | "ws" => return Ok(base),
        other => anyhow::bail!("unsupported core url scheme: {other}"),
    };
    let _ = base.set_scheme(scheme);
    base.query_pairs_mut()
        .append_pair("token", link.agent_token.trim());
    Ok(base)
}

pub fn http_base(core_url: &str) -> anyhow::Result<url::Url> {
    let trimmed = core_url.trim().trim_end_matches('/');
    let with_scheme = if trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("ws://")
        || trimmed.starts_with("wss://")
    {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let mut url = url::Url::parse(&with_scheme)?;
    match url.scheme() {
        "wss" => {
            let _ = url.set_scheme("https");
        }
        "ws" => {
            let _ = url.set_scheme("http");
        }
        _ => {}
    }
    url.set_query(None);
    url.set_path("");
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::http_base;

    #[test]
    fn accepts_http_and_ws_bases() {
        let https = http_base("https://api.example.com/").unwrap();
        assert_eq!(https.scheme(), "https");
        assert_eq!(https.host_str(), Some("api.example.com"));

        let ws = http_base("ws://127.0.0.1:8081").unwrap();
        assert_eq!(ws.scheme(), "http");
        assert_eq!(ws.port(), Some(8081));
    }

    #[tokio::test]
    async fn connects_to_core_replies_to_heartbeat_and_reconnects() {
        use super::*;
        use std::sync::Arc;
        use tokio::sync::Mutex;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mut config = crate::config::Config::default();
        config.virstak = VirstakConfig { enabled: true, core_url: format!("http://{}",listener.local_addr().unwrap()),
            location_id:"loc-test".into(), agent_token:"test-secret".into(), agent_name:"test".into() };
        let pool = sqlx::sqlite::SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();
        let state = AppState { bridge: runtime::Runtime::new(config.clone()), config, db_pool:pool,
            driver_manager:Arc::new(crate::drivers::DriverManager::new()),
            queue_manager:Arc::new(Mutex::new(crate::queue::QueueManager::new())), links:crate::service::LinkBook::new() };
        spawn(state.clone()).await;
        let fake_core = async {
            let (stream,_) = listener.accept().await.unwrap();
            let mut socket = tokio_tungstenite::accept_async(stream).await.unwrap();
            socket.send(Message::Text(json!({"type":"welcome","locationId":"loc-test"}).to_string())).await.unwrap();
            socket.send(Message::Text(json!({"type":"ping"}).to_string())).await.unwrap();
            loop {
                if let Message::Text(body) = socket.next().await.unwrap().unwrap() {
                    if serde_json::from_str::<Value>(&body).unwrap()["type"] == "pong" { break; }
                }
            }
            assert_eq!(state.bridge.status.lock().await["online"],true);
            socket.close(None).await.unwrap();
            let (stream,_) = listener.accept().await.unwrap();
            let mut socket = tokio_tungstenite::accept_async(stream).await.unwrap();
            socket.send(Message::Text(json!({"type":"welcome","locationId":"loc-test"}).to_string())).await.unwrap();
            tokio::time::sleep(Duration::from_millis(30)).await;
            assert_eq!(state.bridge.status.lock().await["online"],true);
        };
        tokio::time::timeout(Duration::from_secs(6),fake_core).await.unwrap();
        state.bridge.config.lock().await.virstak.enabled=false;
        spawn(state.clone()).await;
        assert_eq!(state.bridge.status.lock().await["online"],false);
    }
}
