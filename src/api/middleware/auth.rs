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
    // Get token from Authorization header
    let auth_header = request
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| AppError::Authentication("Missing authorization header".to_string()))?;

    // Extract token from "Bearer <token>"
    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| AppError::Authentication("Invalid authorization format".to_string()))?;

    // Decode and validate token
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(auth_state.config.security.jwt_secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|e| AppError::Authentication(format!("Invalid token: {}", e)))?;

    // Get user from database
    let user = users::get_user_by_id(&auth_state.db_pool, &token_data.claims.sub)
        .await?
        .ok_or_else(|| AppError::Authentication("User not found".to_string()))?;

    // Check if user is active
    if !user.is_active {
        return Err(AppError::Authorization("User is not active".to_string()));
    }

    // Add user to request extensions
    request.extensions_mut().insert(user);

    Ok(next.run(request).await)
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
