use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: String, // UUID as string
    pub username: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub email: Option<String>,
    pub role: String, // UserRole serialized
    pub is_active: bool,
    pub last_login: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl User {
    pub fn new(username: String, password: &str, role: UserRole) -> anyhow::Result<Self> {
        let password_hash = bcrypt::hash(password, bcrypt::DEFAULT_COST)?;
        let now = Utc::now();
        
        Ok(Self {
            id: Uuid::new_v4().to_string(),
            username,
            password_hash,
            email: None,
            role: serde_json::to_string(&role).unwrap(),
            is_active: true,
            last_login: None,
            created_at: now,
            updated_at: now,
        })
    }

    pub fn verify_password(&self, password: &str) -> bool {
        bcrypt::verify(password, &self.password_hash).unwrap_or(false)
    }

    pub fn get_role(&self) -> UserRole {
        serde_json::from_str(&self.role).unwrap_or(UserRole::Operator)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    #[serde(rename = "administrator")]
    Administrator,
    #[serde(rename = "operator")]
    Operator,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct LoginRequest {
    /// Имя пользователя
    #[schema(example = "admin")]
    pub username: String,
    /// Пароль
    #[schema(example = "admin")]
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct LoginResponse {
    /// JWT токен для авторизации
    pub token: String,
    /// Refresh токен для обновления access токена
    pub refresh_token: String,
    /// Информация о пользователе
    pub user: UserInfo,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct RefreshTokenRequest {
    /// Refresh токен
    #[schema(example = "refresh_token_here")]
    pub refresh_token: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct RefreshTokenResponse {
    /// Новый JWT токен для авторизации
    pub token: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UserInfo {
    /// ID пользователя (UUID)
    pub id: String,
    /// Имя пользователя
    pub username: String,
    /// Email (опционально)
    pub email: Option<String>,
    /// Роль пользователя
    pub role: UserRole,
    /// Список доступных устройств (ID устройств)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_ids: Option<Vec<String>>,
}

impl From<User> for UserInfo {
    fn from(user: User) -> Self {
        let role = user.get_role();
        Self {
            id: user.id,
            username: user.username,
            email: user.email,
            role,
            device_ids: None, // Will be populated separately if needed
        }
    }
}
