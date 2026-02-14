use crate::db::commands as db_commands;
use crate::db::users as db_users;
use crate::models::{Command, User, UserRole};
use crate::service::{AppState, CommandExecutor};
use crate::{AppError, Result};
use axum::{
    extract::{Path, Query, State},
    Extension,
    Json,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct SubmitCommandRequest {
    /// Код устройства
    #[schema(example = "kassa-1")]
    pub device_code: String,
    /// Тип команды (print_receipt, open_shift, close_shift, x_report, z_report)
    #[schema(example = "print_receipt")]
    pub command: String,
    /// Параметры команды (JSON)
    pub params: serde_json::Value,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SubmitCommandResponse {
    /// ID команды
    pub command_id: String,
    /// Статус команды
    pub status: String,
    /// Дата создания
    pub created_at: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CommandStatusResponse {
    /// ID команды
    pub id: String,
    /// ID устройства
    pub device_id: String,
    /// Тип команды
    pub command_type: String,
    /// Статус выполнения
    pub status: String,
    /// Параметры команды
    pub params: serde_json::Value,
    /// Результат выполнения
    pub result: Option<serde_json::Value>,
    /// Дата создания
    pub created_at: String,
    /// Дата начала выполнения
    pub started_at: Option<String>,
    /// Дата завершения
    pub completed_at: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ListCommandsQuery {
    /// Номер страницы (начиная с 1)
    #[schema(example = 1, minimum = 1)]
    pub page: Option<u32>,
    /// Размер страницы
    #[schema(example = 25, minimum = 1, maximum = 200)]
    pub page_size: Option<u32>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CommandHistoryResponse {
    /// ID команды
    pub id: String,
    /// Код устройства
    pub code: Option<String>,
    /// Дата создания команды
    pub date: String,
    /// Тип устройства (протокол/категория)
    pub device_type: Option<String>,
    /// Модель устройства
    pub model: Option<String>,
    /// Заводской номер
    pub serial_number: Option<String>,
    /// Команда
    pub command: String,
    /// Текущий статус выполнения
    pub status: String,
    /// Запрос (params)
    pub request: serde_json::Value,
    /// Ответ (result.data)
    pub response: Option<serde_json::Value>,
    /// Полный результат выполнения (result)
    pub execution_result: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListCommandsResponse {
    /// Текущая страница
    pub page: u32,
    /// Размер страницы
    pub page_size: u32,
    /// Общее количество записей
    pub total: u64,
    /// Данные страницы
    pub items: Vec<CommandHistoryResponse>,
}

fn extract_model(connection_params: Option<&str>) -> Option<String> {
    let raw = connection_params?;
    let value: serde_json::Value = serde_json::from_str(raw).ok()?;
    value.get("model").and_then(|v| v.as_str()).map(str::to_string)
}

fn parse_json_or_null(raw: &str) -> serde_json::Value {
    serde_json::from_str(raw).unwrap_or(serde_json::Value::Null)
}

#[utoipa::path(
    get,
    path = "/api/v1/commands",
    tag = "commands",
    params(
        ("page" = Option<u32>, Query, description = "Номер страницы, начиная с 1"),
        ("page_size" = Option<u32>, Query, description = "Размер страницы")
    ),
    responses(
        (status = 200, description = "История команд", body = ListCommandsResponse),
        (status = 403, description = "Доступ запрещен"),
    ),
    security(
        ("bearer_auth" = []),
        ("basic_auth" = [])
    )
)]
pub async fn list_commands_v1(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Query(query): Query<ListCommandsQuery>,
) -> Result<Json<ListCommandsResponse>> {
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(25).clamp(1, 200);
    let offset = ((page - 1) * page_size) as i64;
    let limit = page_size as i64;

    let (rows, total) = if matches!(user.get_role(), UserRole::Operator) {
        let rows = db_commands::list_commands_with_device_paginated_for_user(
            &state.db_pool,
            &user.id,
            limit,
            offset,
        )
        .await?;
        let total = db_commands::count_commands_for_user(&state.db_pool, &user.id).await?;
        (rows, total)
    } else {
        let rows = db_commands::list_commands_with_device_paginated(&state.db_pool, limit, offset).await?;
        let total = db_commands::count_commands(&state.db_pool).await?;
        (rows, total)
    };

    let items = rows
        .into_iter()
        .map(|row| {
            let request = parse_json_or_null(&row.params);
            let execution_result = row
                .result
                .as_deref()
                .and_then(|r| serde_json::from_str::<serde_json::Value>(r).ok());
            let response = execution_result
                .as_ref()
                .and_then(|result| result.get("data").cloned());

            let device_type = match (row.device_protocol, row.device_type) {
                (Some(protocol), Some(kind)) => Some(format!("{}/{}", kind, protocol)),
                (Some(protocol), None) => Some(protocol),
                (None, Some(kind)) => Some(kind),
                (None, None) => None,
            };

            CommandHistoryResponse {
                id: row.command_id,
                code: row.device_code,
                date: row.created_at.to_rfc3339(),
                device_type,
                model: extract_model(row.device_connection_params.as_deref()),
                serial_number: row.device_serial_number,
                command: row.command_type,
                status: serde_json::from_str::<String>(&row.status).unwrap_or(row.status),
                request,
                response,
                execution_result,
            }
        })
        .collect();

    Ok(Json(ListCommandsResponse {
        page,
        page_size,
        total: total.max(0) as u64,
        items,
    }))
}

#[utoipa::path(
    post,
    path = "/api/commands",
    tag = "commands",
    request_body = SubmitCommandRequest,
    responses(
        (status = 200, description = "Команда отправлена в очередь", body = SubmitCommandResponse),
        (status = 403, description = "Доступ к устройству запрещен"),
        (status = 404, description = "Устройство не найдено"),
    ),
    security(
        ("bearer_auth" = []),
        ("basic_auth" = [])
    )
)]
pub async fn submit_command(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(payload): Json<SubmitCommandRequest>,
) -> Result<Json<SubmitCommandResponse>> {
    tracing::info!(
        "API submit_command request: user_id={}, username={}, device_code={}, command_type={}",
        user.id,
        user.username,
        payload.device_code,
        payload.command
    );

    // Validate device exists by code
    let device = crate::db::devices::get_device_by_code(&state.db_pool, &payload.device_code)
        .await?
        .ok_or_else(|| AppError::NotFound(format!(
            "Device with code '{}' not found",
            payload.device_code
        )))?;
    tracing::info!(
        "API submit_command resolved device: device_code={} -> device_id={}, protocol_raw={}, active={}",
        payload.device_code,
        device.id,
        device.protocol,
        device.is_active
    );

    // Check access permissions
    let user_role = user.get_role();
    match user_role {
        UserRole::Administrator => {
            // Администратор имеет доступ ко всем устройствам
            tracing::debug!(
                "Administrator {} has access to all devices",
                user.username
            );
        }
        UserRole::Operator => {
            // Оператор имеет доступ только к назначенным устройствам
            let user_devices = db_users::get_user_devices(&state.db_pool, &user.id).await?;
            
            if !user_devices.contains(&device.id) {
                tracing::warn!(
                    "Operator {} attempted to access device code {} without permission",
                    user.username,
                    payload.device_code
                );
                return Err(AppError::Authorization(
                    format!(
                        "У вас нет доступа к этому устройству. Доступные устройства: {:?}",
                        user_devices
                    )
                ));
            }
            
            tracing::debug!(
                "Operator {} has access to device code {}",
                user.username,
                payload.device_code
            );
        }
    }

    // Create command
    let command = Command::new(
        device.id,
        payload.command,
        payload.params,
        state.config.server.command_timeout,
    );

    let command_id = command.id.clone();
    let created_at = command.created_at;
    let status = command.get_status();

    // Submit to executor
    let executor = CommandExecutor::new(
        state.driver_manager.clone(),
        state.queue_manager.clone(),
        state.db_pool.clone(),
    );

    executor.submit_command(command).await?;
    tracing::info!(
        "API submit_command accepted: command_id={}, status={:?}, created_at={}",
        command_id,
        status,
        created_at.to_rfc3339()
    );

    Ok(Json(SubmitCommandResponse {
        command_id,
        status: format!("{:?}", status),
        created_at: created_at.to_rfc3339(),
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/commands",
    tag = "commands",
    request_body = SubmitCommandRequest,
    responses(
        (status = 200, description = "Команда отправлена в очередь", body = SubmitCommandResponse),
        (status = 403, description = "Доступ к устройству запрещен"),
        (status = 404, description = "Устройство не найдено"),
    ),
    security(
        ("bearer_auth" = []),
        ("basic_auth" = [])
    )
)]
pub async fn submit_command_v1(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Json(payload): Json<SubmitCommandRequest>,
) -> Result<Json<SubmitCommandResponse>> {
    submit_command(State(state), Extension(user), Json(payload)).await
}

#[utoipa::path(
    get,
    path = "/api/commands/{id}",
    tag = "commands",
    params(
        ("id" = String, Path, description = "ID команды")
    ),
    responses(
        (status = 200, description = "Статус команды", body = CommandStatusResponse),
        (status = 403, description = "Доступ запрещен"),
        (status = 404, description = "Команда не найдена"),
    ),
    security(
        ("bearer_auth" = []),
        ("basic_auth" = [])
    )
)]
pub async fn get_command(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(id): Path<String>,
) -> Result<Json<CommandStatusResponse>> {
    let command = crate::db::commands::get_command_by_id(&state.db_pool, &id)
        .await?
        .ok_or_else(|| AppError::NotFound("Command not found".to_string()))?;

    // Check access permissions
    let user_role = user.get_role();
    match user_role {
        UserRole::Administrator => {
            // Администратор имеет доступ ко всем командам
        }
        UserRole::Operator => {
            // Оператор может видеть только команды для своих устройств
            let user_devices = db_users::get_user_devices(&state.db_pool, &user.id).await?;
            
            if !user_devices.contains(&command.device_id) {
                return Err(AppError::Authorization(
                    "У вас нет доступа к этой команде".to_string()
                ));
            }
        }
    }

    let response = CommandStatusResponse {
        id: command.id.clone(),
        device_id: command.device_id.clone(),
        command_type: command.command_type.clone(),
        status: format!("{:?}", command.get_status()),
        params: command.get_params(),
        result: command.get_result().and_then(|r| serde_json::to_value(&r).ok()),
        created_at: command.created_at.to_rfc3339(),
        started_at: command.started_at.map(|t| t.to_rfc3339()),
        completed_at: command.completed_at.map(|t| t.to_rfc3339()),
    };

    Ok(Json(response))
}

#[utoipa::path(
    get,
    path = "/api/v1/commands/{id}",
    tag = "commands",
    params(
        ("id" = String, Path, description = "ID команды")
    ),
    responses(
        (status = 200, description = "Статус команды", body = CommandStatusResponse),
        (status = 403, description = "Доступ запрещен"),
        (status = 404, description = "Команда не найдена"),
    ),
    security(
        ("bearer_auth" = []),
        ("basic_auth" = [])
    )
)]
pub async fn get_command_v1(
    State(state): State<AppState>,
    Extension(user): Extension<User>,
    Path(id): Path<String>,
) -> Result<Json<CommandStatusResponse>> {
    get_command(State(state), Extension(user), Path(id)).await
}
