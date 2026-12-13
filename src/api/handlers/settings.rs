use crate::config::{Config, VirstakConfig};
use crate::service::AppState;
use crate::Result;
use axum::{extract::State, Extension, Json};
use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Deserialize)]
pub struct PairRequest {
    pub code: String,
}

pub async fn pair(
    State(state): State<AppState>,
    Extension(user): Extension<crate::models::User>,
    Json(payload): Json<PairRequest>,
) -> Result<Json<serde_json::Value>> {
    if user.get_role() != crate::models::UserRole::Administrator {
        return Err(crate::AppError::Authorization(
            "Подключение доступно администратору".into(),
        ));
    }
    let code: String = payload
        .code
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect();
    if code.len() != 12 || !code.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(crate::AppError::Validation(
            "Введите код подключения из раздела «Кассы» в VIRSTAK".into(),
        ));
    }
    // One product endpoint: no server address, location ID or credentials to enter.
    let core_url = "https://core.virstak.ru";
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(anyhow::Error::from)?;
    let response = client
        .post(format!("{core_url}/api/kkm/pair"))
        .json(&serde_json::json!({"code":code}))
        .send()
        .await
        .map_err(|_| {
            crate::AppError::Validation(
                "VIRSTAK недоступен. Проверьте подключение к интернету".into(),
            )
        })?;
    if !response.status().is_success() {
        return Err(crate::AppError::Validation(
            if response.status().as_u16() == 429 {
                "Слишком много попыток. Подождите минуту"
            } else {
                "Код неверный, истёк или уже использован. Получите новый код в VIRSTAK"
            }
            .into(),
        ));
    }
    #[derive(Deserialize)]
    struct Paired {
        location_id: String,
        agent_token: String,
        agent_name: String,
    }
    let paired: Paired = response
        .json()
        .await
        .map_err(|_| crate::AppError::Internal("Некорректный ответ VIRSTAK".into()))?;
    if paired.location_id.is_empty() || paired.agent_token.is_empty() {
        return Err(crate::AppError::Internal(
            "Не получена привязка VIRSTAK".into(),
        ));
    }
    let mut current = state.bridge.config.lock().await;
    let mut config = current.clone();
    config.virstak = VirstakConfig {
        enabled: true,
        core_url: core_url.into(),
        location_id: paired.location_id,
        agent_token: paired.agent_token,
        agent_name: paired.agent_name,
    };
    config.save()?;
    *current = config;
    drop(current);
    crate::bridge::spawn(state).await;
    Ok(Json(serde_json::json!({"paired":true})))
}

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

fn public_config(mut config: Config) -> Config {
    config.virstak.agent_token.clear();
    config
}

pub async fn bridge_status(State(state): State<AppState>) -> Json<serde_json::Value> {
    let config = state.bridge.config.lock().await;
    let mut status = state.bridge.status.lock().await.clone();
    status["has_token"] = serde_json::json!(!config.virstak.agent_token.is_empty());
    Json(status)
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
pub async fn get_settings(State(state): State<AppState>) -> Result<Json<Config>> {
    Ok(Json(public_config(
        state.bridge.config.lock().await.clone(),
    )))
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
    let mut current = state.bridge.config.lock().await;
    let mut config = current.clone();

    if let Some(host) = payload.host {
        config.server.host = host;
    }

    if let Some(port) = payload.port {
        config.server.port = port;
    }

    if let Some(timeout) = payload.command_timeout {
        config.server.command_timeout = timeout;
    }

    config.save()?;
    *current = config.clone();
    drop(current);

    Ok(Json(public_config(config)))
}
