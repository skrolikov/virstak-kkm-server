use crate::models::User;
use crate::db::DbPool;
use anyhow::Result;

pub async fn create_user(pool: &DbPool, user: &User) -> Result<()> {
    sqlx::query(
        r#"
        INSERT INTO users (id, username, password_hash, email, role, is_active, last_login, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&user.id)
    .bind(&user.username)
    .bind(&user.password_hash)
    .bind(&user.email)
    .bind(&user.role)
    .bind(user.is_active)
    .bind(&user.last_login)
    .bind(&user.created_at)
    .bind(&user.updated_at)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_user_by_username(pool: &DbPool, username: &str) -> Result<Option<User>> {
    let user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE username = ?"
    )
    .bind(username)
    .fetch_optional(pool)
    .await?;

    Ok(user)
}

pub async fn get_user_by_id(pool: &DbPool, id: &str) -> Result<Option<User>> {
    let user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE id = ?"
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(user)
}

pub async fn list_users(pool: &DbPool) -> Result<Vec<User>> {
    let users = sqlx::query_as::<_, User>(
        "SELECT * FROM users ORDER BY created_at DESC"
    )
    .fetch_all(pool)
    .await?;

    Ok(users)
}

pub async fn update_user(pool: &DbPool, user: &User) -> Result<()> {
    sqlx::query(
        r#"
        UPDATE users 
        SET username = ?, password_hash = ?, email = ?, role = ?, is_active = ?, updated_at = ?
        WHERE id = ?
        "#,
    )
    .bind(&user.username)
    .bind(&user.password_hash)
    .bind(&user.email)
    .bind(&user.role)
    .bind(user.is_active)
    .bind(&user.updated_at)
    .bind(&user.id)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn delete_user(pool: &DbPool, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(())
}

pub async fn update_last_login(pool: &DbPool, id: &str, last_login: chrono::DateTime<chrono::Utc>) -> Result<()> {
    sqlx::query("UPDATE users SET last_login = ? WHERE id = ?")
        .bind(last_login)
        .bind(id)
        .execute(pool)
        .await?;

    Ok(())
}

/// Получить список устройств, доступных пользователю
pub async fn get_user_devices(pool: &DbPool, user_id: &str) -> Result<Vec<String>> {
    let device_ids: Vec<(String,)> = sqlx::query_as(
        "SELECT device_id FROM user_devices WHERE user_id = ? ORDER BY created_at"
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    Ok(device_ids.into_iter().map(|(id,)| id).collect())
}

/// Установить список устройств для пользователя (заменяет существующие)
pub async fn set_user_devices(pool: &DbPool, user_id: &str, device_ids: &[String]) -> Result<()> {
    // Начинаем транзакцию
    let mut tx = pool.begin().await?;
    
    // Удаляем существующие связи
    sqlx::query("DELETE FROM user_devices WHERE user_id = ?")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    
    // Добавляем новые связи
    for device_id in device_ids {
        sqlx::query(
            "INSERT INTO user_devices (user_id, device_id) VALUES (?, ?)"
        )
        .bind(user_id)
        .bind(device_id)
        .execute(&mut *tx)
        .await?;
    }
    
    tx.commit().await?;
    Ok(())
}

/// Добавить устройство к пользователю
pub async fn add_user_device(pool: &DbPool, user_id: &str, device_id: &str) -> Result<()> {
    sqlx::query(
        "INSERT OR IGNORE INTO user_devices (user_id, device_id) VALUES (?, ?)"
    )
    .bind(user_id)
    .bind(device_id)
    .execute(pool)
    .await?;

    Ok(())
}

/// Удалить устройство у пользователя
pub async fn remove_user_device(pool: &DbPool, user_id: &str, device_id: &str) -> Result<()> {
    sqlx::query(
        "DELETE FROM user_devices WHERE user_id = ? AND device_id = ?"
    )
    .bind(user_id)
    .bind(device_id)
    .execute(pool)
    .await?;

    Ok(())
}
