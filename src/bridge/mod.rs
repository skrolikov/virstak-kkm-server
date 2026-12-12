pub mod dispatch;

use crate::config::VirstakConfig;
use crate::service::AppState;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_tungstenite::{connect_async, tungstenite::Message};

pub fn spawn(state: AppState) {
    if !state.config.virstak.is_linked() {
        tracing::info!("VIRSTAK location link is off");
        return;
    }
    tokio::spawn(async move {
        run(state).await;
    });
}

async fn run(state: AppState) {
    let mut delay = Duration::from_secs(1);
    loop {
        match session(&state).await {
            Ok(()) => tracing::info!("VIRSTAK KKM link closed"),
            Err(err) => tracing::warn!("VIRSTAK KKM link failed: {}", err),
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
    let (socket, _) = connect_async(url.as_str()).await?;
    let (mut write, mut read) = socket.split();
    let (outbound, mut inbound) = mpsc::unbounded_channel::<String>();

    let writer = tokio::spawn(async move {
        while let Some(message) = inbound.recv().await {
            if write.send(Message::Text(message)).await.is_err() {
                break;
            }
        }
    });

    let devices = dispatch::device_snapshot(state).await;
    let _ = outbound.send(json!({"type": "devices", "devices": devices}).to_string());

    let mut linked = false;
    while let Some(message) = read.next().await {
        let message = message?;
        let Message::Text(text) = message else {
            continue;
        };
        let value: Value = match serde_json::from_str(&text) {
            Ok(value) => value,
            Err(_) => continue,
        };
        match value.get("type").and_then(Value::as_str) {
            Some("welcome") => {
                let remote_location = value.get("locationId").and_then(Value::as_str).unwrap_or("");
                if remote_location != link.location_id {
                    anyhow::bail!(
                        "agent token belongs to location {}, settings expect {}",
                        remote_location,
                        link.location_id
                    );
                }
                tracing::info!("VIRSTAK KKM agent online for location {}", remote_location);
                linked = true;
            }
            Some("ping") => {
                let _ = outbound.send(json!({"type": "pong"}).to_string());
            }
            Some("command") if linked => {
                let request_id = value.get("requestId").and_then(Value::as_str).unwrap_or("").to_string();
                let device_code = value.get("deviceCode").and_then(Value::as_str).unwrap_or("").to_string();
                let command = value.get("command").and_then(Value::as_str).unwrap_or("").to_string();
                let params = value.get("params").cloned().unwrap_or_else(|| json!({}));
                let reply_to = outbound.clone();
                let state = state.clone();
                tokio::spawn(async move {
                    let reply = dispatch::execute(&state, &request_id, &device_code, &command, params).await;
                    let _ = reply_to.send(reply.to_string());
                });
            }
            _ => {}
        }
    }

    drop(outbound);
    let _ = writer.await;
    Ok(())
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
    base.query_pairs_mut().append_pair("token", link.agent_token.trim());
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
}
