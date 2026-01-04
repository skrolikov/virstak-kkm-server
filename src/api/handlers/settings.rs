use crate::config::Config;
use crate::service::AppState;
use crate::Result;
use axum::{extract::State, Json};
use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateSettingsRequest {
    /// IP адрес сервера
    #[schema(example = "127.0.0.1")]
    pub host: Option<String>,
    /// Порт сервера
    #[schema(example = 8080)]
    pub port: Option<u16>,
    /// Таймаут команды (секунды)
    #[schema(example = 30)]
    pub command_timeout: Option<u32>,
}

#[utoipa::path(
    get,
    path = "/api/settings",
    tag = "settings",
    responses(
        (status = 200, description = "Настройки сервера", body = Config),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_settings(
    State(state): State<AppState>,
) -> Result<Json<Config>> {
    Ok(Json(state.config.clone()))
}

#[utoipa::path(
    put,
    path = "/api/settings",
    tag = "settings",
    request_body = UpdateSettingsRequest,
    responses(
        (status = 200, description = "Настройки обновлены", body = Config),
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_settings(
    State(state): State<AppState>,
    Json(payload): Json<UpdateSettingsRequest>,
) -> Result<Json<Config>> {
    let mut config = state.config.clone();

    if let Some(host) = payload.host {
        config.server.host = host;
    }

    if let Some(port) = payload.port {
        config.server.port = port;
    }

    if let Some(timeout) = payload.command_timeout {
        config.server.command_timeout = timeout;
    }

    // Save config to file
    config.save()?;

    Ok(Json(config))
}
