use crate::config::Config;
use crate::db::users;
use crate::db::DbPool;
use crate::models::User;
use crate::{AppError, Result};
use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use base64::{engine::general_purpose::STANDARD as BASE64_STANDARD, Engine};
use jsonwebtoken::{decode, DecodingKey, Validation};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String, // user id
    pub username: String,
    pub exp: usize, // expiration time
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RefreshClaims {
    pub sub: String, // user id
    pub username: String,
    pub exp: usize, // expiration time
    pub token_type: String, // "refresh"
}

#[derive(Clone)]
pub struct AuthState {
    pub db_pool: DbPool,
    pub config: Config,
}

// Extract user from JWT token
pub async fn auth_middleware(
    State(auth_state): State<AuthState>,
    mut request: Request,
    next: Next,
) -> Result<Response> {
    let auth_header = request
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| AppError::Authentication("Missing authorization header".to_string()))?;

    let user = authenticate_bearer(&auth_state, auth_header).await?;

    // Add user to request extensions
    request.extensions_mut().insert(user);

    Ok(next.run(request).await)
}

// Extract user from JWT token or Basic credentials.
// Used for command endpoints where integrations may prefer username/password.
pub async fn auth_middleware_bearer_or_basic(
    State(auth_state): State<AuthState>,
    mut request: Request,
    next: Next,
) -> Result<Response> {
    let auth_header = request
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| AppError::Authentication("Missing authorization header".to_string()))?;

    let user = if auth_header.starts_with("Bearer ") {
        authenticate_bearer(&auth_state, auth_header).await?
    } else if auth_header.starts_with("Basic ") {
        authenticate_basic(&auth_state, auth_header).await?
    } else {
        return Err(AppError::Authentication(
            "Invalid authorization format".to_string(),
        ));
    };

    // Check if user is active
    if !user.is_active {
        return Err(AppError::Authorization("User is not active".to_string()));
    }

    // Add user to request extensions
    request.extensions_mut().insert(user);

    Ok(next.run(request).await)
}

async fn authenticate_bearer(auth_state: &AuthState, auth_header: &str) -> Result<User> {
    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| AppError::Authentication("Invalid authorization format".to_string()))?;

    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(auth_state.config.security.jwt_secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|e| AppError::Authentication(format!("Invalid token: {}", e)))?;

    let user = users::get_user_by_id(&auth_state.db_pool, &token_data.claims.sub)
        .await?
        .ok_or_else(|| AppError::Authentication("User not found".to_string()))?;

    if !user.is_active {
        return Err(AppError::Authorization("User is not active".to_string()));
    }

    Ok(user)
}

async fn authenticate_basic(auth_state: &AuthState, auth_header: &str) -> Result<User> {
    let basic_payload = auth_header
        .strip_prefix("Basic ")
        .ok_or_else(|| AppError::Authentication("Invalid authorization format".to_string()))?;

    let decoded_bytes = BASE64_STANDARD
        .decode(basic_payload)
        .map_err(|_| AppError::Authentication("Invalid basic credentials".to_string()))?;

    let decoded = String::from_utf8(decoded_bytes)
        .map_err(|_| AppError::Authentication("Invalid basic credentials".to_string()))?;

    let (username, password) = decoded
        .split_once(':')
        .ok_or_else(|| AppError::Authentication("Invalid basic credentials".to_string()))?;

    if username.is_empty() || password.is_empty() {
        return Err(AppError::Authentication(
            "Invalid basic credentials".to_string(),
        ));
    }

    let user = users::get_user_by_username(&auth_state.db_pool, username)
        .await?
        .ok_or_else(|| AppError::Authentication("Invalid credentials".to_string()))?;

    if !user.verify_password(password) {
        return Err(AppError::Authentication("Invalid credentials".to_string()));
    }

    if !user.is_active {
        return Err(AppError::Authorization("User is not active".to_string()));
    }

    Ok(user)
}

// Extension trait to get user from request
pub trait RequestUserExt {
    fn user(&self) -> Option<&User>;
}

impl RequestUserExt for Request {
    fn user(&self) -> Option<&User> {
        self.extensions().get::<User>()
    }
}
