use crate::api::middleware::{Claims, RefreshClaims};
use crate::db::users;
use crate::models::{LoginRequest, LoginResponse, RefreshTokenRequest, RefreshTokenResponse, UserInfo};
use crate::service::AppState;
use crate::{AppError, Result};
use axum::{extract::{Request, State}, Json};
use chrono::Utc;
use jsonwebtoken::{encode, EncodingKey, Header};

#[utoipa::path(
    post,
    path = "/api/auth/login",
    tag = "auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Успешная авторизация", body = LoginResponse),
        (status = 401, description = "Неверные credentials"),
    )
)]
pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>> {
    // Find user
    let user = users::get_user_by_username(&state.db_pool, &payload.username)
        .await?
        .ok_or_else(|| AppError::Authentication("Invalid credentials".to_string()))?;

    // Verify password
    if !user.verify_password(&payload.password) {
        return Err(AppError::Authentication("Invalid credentials".to_string()));
    }

    // Check if user is active
    if !user.is_active {
        return Err(AppError::Authorization("User is not active".to_string()));
    }

    // Update last login
    users::update_last_login(&state.db_pool, &user.id, Utc::now()).await?;

    // Generate access JWT token
    let access_expiration = Utc::now()
        .checked_add_signed(chrono::Duration::hours(state.config.security.jwt_expiration_hours as i64))
        .unwrap()
        .timestamp() as usize;

    let access_claims = Claims {
        sub: user.id.clone(),
        username: user.username.clone(),
        exp: access_expiration,
    };

    let token = encode(
        &Header::default(),
        &access_claims,
        &EncodingKey::from_secret(state.config.security.jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("Failed to generate access token: {}", e)))?;

    // Generate refresh token (longer expiration)
    let refresh_expiration = Utc::now()
        .checked_add_signed(chrono::Duration::days(30)) // 30 days
        .unwrap()
        .timestamp() as usize;

    let refresh_claims = RefreshClaims {
        sub: user.id.clone(),
        username: user.username.clone(),
        exp: refresh_expiration,
        token_type: "refresh".to_string(),
    };

    let refresh_token = encode(
        &Header::default(),
        &refresh_claims,
        &EncodingKey::from_secret(state.config.security.jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("Failed to generate refresh token: {}", e)))?;

    Ok(Json(LoginResponse {
        token,
        refresh_token,
        user: UserInfo::from(user),
    }))
}

#[utoipa::path(
    get,
    path = "/api/auth/current",
    tag = "auth",
    responses(
        (status = 200, description = "Информация о текущем пользователе", body = UserInfo),
        (status = 401, description = "Не авторизован"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn current_user(
    request: Request,
) -> Result<Json<UserInfo>> {
    // User is extracted by auth middleware and added to request extensions
    let user = request
        .extensions()
        .get::<crate::models::User>()
        .ok_or_else(|| AppError::Authentication("User not found in request".to_string()))?;

    Ok(Json(UserInfo::from(user.clone())))
}

#[utoipa::path(
    post,
    path = "/api/auth/refresh",
    tag = "auth",
    request_body = RefreshTokenRequest,
    responses(
        (status = 200, description = "Новый access токен", body = RefreshTokenResponse),
        (status = 401, description = "Неверный refresh токен"),
    )
)]
pub async fn refresh_token(
    State(state): State<AppState>,
    Json(payload): Json<RefreshTokenRequest>,
) -> Result<Json<RefreshTokenResponse>> {
    use jsonwebtoken::{decode, DecodingKey, Validation};

    // Decode and validate refresh token
    let token_data = decode::<RefreshClaims>(
        &payload.refresh_token,
        &DecodingKey::from_secret(state.config.security.jwt_secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|e| AppError::Authentication(format!("Invalid refresh token: {}", e)))?;

    // Verify token type
    if token_data.claims.token_type != "refresh" {
        return Err(AppError::Authentication("Invalid token type".to_string()));
    }

    // Get user from database
    let user = users::get_user_by_id(&state.db_pool, &token_data.claims.sub)
        .await?
        .ok_or_else(|| AppError::Authentication("User not found".to_string()))?;

    // Check if user is active
    if !user.is_active {
        return Err(AppError::Authorization("User is not active".to_string()));
    }

    // Generate new access token
    let access_expiration = Utc::now()
        .checked_add_signed(chrono::Duration::hours(state.config.security.jwt_expiration_hours as i64))
        .unwrap()
        .timestamp() as usize;

    let access_claims = Claims {
        sub: user.id.clone(),
        username: user.username.clone(),
        exp: access_expiration,
    };

    let new_token = encode(
        &Header::default(),
        &access_claims,
        &EncodingKey::from_secret(state.config.security.jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("Failed to generate access token: {}", e)))?;

    Ok(Json(RefreshTokenResponse {
        token: new_token,
    }))
}
