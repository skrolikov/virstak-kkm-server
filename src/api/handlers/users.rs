use crate::db::users as db_users;
use crate::models::{User, UserRole};
use crate::service::AppState;
use crate::{AppError, Result};
use axum::{
    extract::{Path, State},
    Json,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateUserRequest {
    /// Имя пользователя
    #[schema(example = "operator1")]
    pub username: String,
    /// Пароль
    #[schema(example = "password123")]
    pub password: String,
    /// Email (опционально)
    #[schema(example = "operator1@example.com")]
    pub email: Option<String>,
    /// Роль пользователя
    pub role: UserRole,
    /// Список ID устройств, доступных пользователю
    #[schema(example = json!(["device-id-1", "device-id-2"]))]
    pub device_ids: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateUserRequest {
    /// Имя пользователя
    pub username: Option<String>,
    /// Новый пароль
    pub password: Option<String>,
    /// Email
    pub email: Option<String>,
    /// Роль пользователя
    pub role: Option<UserRole>,
    /// Активность
    pub is_active: Option<bool>,
    /// Список ID устройств, доступных пользователю
    pub device_ids: Option<Vec<String>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UserResponse {
    /// ID пользователя
    pub id: String,
    /// Имя пользователя
    pub username: String,
    /// Email
    pub email: Option<String>,
    /// Роль
    pub role: UserRole,
    /// Активен
    pub is_active: bool,
    /// Список доступных устройств (ID)
    pub device_ids: Vec<String>,
    /// Дата последнего входа
    pub last_login: Option<String>,
    /// Дата создания
    pub created_at: String,
}

impl UserResponse {
    fn from_user(user: User, device_ids: Vec<String>) -> Self {
        let role = user.get_role();
        Self {
            id: user.id,
            username: user.username,
            email: user.email,
            role,
            is_active: user.is_active,
            device_ids,
            last_login: user.last_login.map(|dt| dt.to_rfc3339()),
            created_at: user.created_at.to_rfc3339(),
        }
    }
}

#[utoipa::path(
    get,
    path = "/api/users",
    tag = "users",
    responses(
        (status = 200, description = "Список пользователей", body = Vec<UserResponse>),
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_users(
    State(state): State<AppState>,
) -> Result<Json<Vec<UserResponse>>> {
    let users = db_users::list_users(&state.db_pool).await?;
    
    let mut user_responses = Vec::new();
    for user in users {
        let device_ids = db_users::get_user_devices(&state.db_pool, &user.id).await?;
        user_responses.push(UserResponse::from_user(user, device_ids));
    }
    
    Ok(Json(user_responses))
}

#[utoipa::path(
    get,
    path = "/api/users/{id}",
    tag = "users",
    params(
        ("id" = String, Path, description = "ID пользователя")
    ),
    responses(
        (status = 200, description = "Информация о пользователе", body = UserResponse),
        (status = 404, description = "Пользователь не найден"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<UserResponse>> {
    let user = db_users::get_user_by_id(&state.db_pool, &id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    let device_ids = db_users::get_user_devices(&state.db_pool, &user.id).await?;
    
    Ok(Json(UserResponse::from_user(user, device_ids)))
}

#[utoipa::path(
    post,
    path = "/api/users",
    tag = "users",
    request_body = CreateUserRequest,
    responses(
        (status = 200, description = "Пользователь создан", body = UserResponse),
        (status = 400, description = "Неверные данные"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<CreateUserRequest>,
) -> Result<Json<UserResponse>> {
    let mut user = User::new(payload.username, &payload.password, payload.role)?;
    user.email = payload.email;

    db_users::create_user(&state.db_pool, &user).await?;

    // Set user devices if provided
    let device_ids = if let Some(ref device_ids) = payload.device_ids {
        db_users::set_user_devices(&state.db_pool, &user.id, device_ids).await?;
        device_ids.clone()
    } else {
        Vec::new()
    };

    Ok(Json(UserResponse::from_user(user, device_ids)))
}

#[utoipa::path(
    put,
    path = "/api/users/{id}",
    tag = "users",
    params(
        ("id" = String, Path, description = "ID пользователя")
    ),
    request_body = UpdateUserRequest,
    responses(
        (status = 200, description = "Пользователь обновлен", body = UserResponse),
        (status = 404, description = "Пользователь не найден"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateUserRequest>,
) -> Result<Json<UserResponse>> {
    let mut user = db_users::get_user_by_id(&state.db_pool, &id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    if let Some(username) = payload.username {
        user.username = username;
    }

    if let Some(password) = payload.password {
        user.password_hash = bcrypt::hash(password, bcrypt::DEFAULT_COST)
            .map_err(|e| AppError::Internal(format!("Failed to hash password: {}", e)))?;
    }

    if let Some(email) = payload.email {
        user.email = Some(email);
    }

    if let Some(role) = payload.role {
        user.role = serde_json::to_string(&role).unwrap();
    }

    if let Some(is_active) = payload.is_active {
        user.is_active = is_active;
    }

    user.updated_at = Utc::now();

    db_users::update_user(&state.db_pool, &user).await?;

    // Update user devices if provided
    if let Some(ref device_ids) = payload.device_ids {
        db_users::set_user_devices(&state.db_pool, &user.id, device_ids).await?;
    }

    let device_ids = db_users::get_user_devices(&state.db_pool, &user.id).await?;

    Ok(Json(UserResponse::from_user(user, device_ids)))
}

#[utoipa::path(
    delete,
    path = "/api/users/{id}",
    tag = "users",
    params(
        ("id" = String, Path, description = "ID пользователя")
    ),
    responses(
        (status = 200, description = "Пользователь удален"),
        (status = 404, description = "Пользователь не найден"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>> {
    db_users::delete_user(&state.db_pool, &id).await?;
    Ok(Json(serde_json::json!({ "success": true })))
}
