use crate::bridge::{self, dispatch};
use crate::service::AppState;
use crate::{AppError, Result};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::response::Response;
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Debug, Deserialize)]
pub struct TokenQuery {
    token: Option<String>,
}

/// Direct socket for the case when the cash-register PC itself is reachable.
/// The caller must be a VIRSTAK user with finance access to the bound location.
pub async fn connect(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<TokenQuery>,
    ws: WebSocketUpgrade,
) -> Result<Response> {
    let token = query
        .token
        .or_else(|| bearer(headers.get("authorization").and_then(|value| value.to_str().ok())))
        .ok_or_else(|| AppError::Authentication("Требуется авторизация VIRSTAK".to_string()))?;

    authorize(&state, &token).await?;
    Ok(ws.on_upgrade(move |socket| session(socket, state)))
}

async fn session(mut socket: WebSocket, state: AppState) {
    let devices = dispatch::device_snapshot(&state).await;
    if socket
        .send(Message::Text(json!({"type": "ready", "devices": devices}).to_string()))
        .await
        .is_err()
    {
        return;
    }

    while let Some(incoming) = socket.recv().await {
        let Ok(incoming) = incoming else {
            break;
        };
        let Message::Text(text) = incoming else {
            if matches!(incoming, Message::Close(_)) {
                break;
            }
            continue;
        };
        let value: Value = match serde_json::from_str(&text) {
            Ok(value) => value,
            Err(_) => continue,
        };
        if value.get("type").and_then(Value::as_str) != Some("command") {
            continue;
        }
        let request_id = value.get("requestId").and_then(Value::as_str).unwrap_or("").to_string();
        let device_code = value.get("deviceCode").and_then(Value::as_str).unwrap_or("").to_string();
        let command = value.get("command").and_then(Value::as_str).unwrap_or("").to_string();
        let params = value.get("params").cloned().unwrap_or_else(|| json!({}));
        let reply = dispatch::execute(&state, &request_id, &device_code, &command, params).await;
        if socket.send(Message::Text(reply.to_string())).await.is_err() {
            break;
        }
    }
}

async fn authorize(state: &AppState, token: &str) -> Result<()> {
    let config = state.bridge.config.lock().await.clone();
    let link = &config.virstak;
    if !link.is_linked() {
        return Err(AppError::Authorization(
            "Сервер кассы не привязан к локации".to_string(),
        ));
    }
    let mut url = bridge::http_base(&link.core_url).map_err(|err| AppError::Internal(err.to_string()))?;
    let path = format!(
        "/api/finance/locations/{}/kkm/session",
        link.location_id.trim()
    );
    url.set_path(&path);
    url.set_query(None);

    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|err| AppError::Internal(err.to_string()))?;

    let response = client
        .post(url)
        .bearer_auth(token)
        .send()
        .await
        .map_err(|_| AppError::Authentication("VIRSTAK недоступен".to_string()))?;

    match response.status().as_u16() {
        200 => Ok(()),
        403 | 404 => Err(AppError::Authorization(
            "Нет права на кассу этой локации".to_string(),
        )),
        _ => Err(AppError::Authentication(
            "Сессия VIRSTAK не принята".to_string(),
        )),
    }
}

fn bearer(header: Option<&str>) -> Option<String> {
    header
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}
