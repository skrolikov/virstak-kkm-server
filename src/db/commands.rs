use crate::models::Command;
use crate::db::DbPool;
use anyhow::Result;
use chrono::{DateTime, Utc};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
pub struct CommandWithDeviceRow {
    pub command_id: String,
    pub device_id: String,
    pub command_type: String,
    pub status: String,
    pub params: String,
    pub result: Option<String>,
    pub created_at: DateTime<Utc>,
    pub device_code: Option<String>,
    pub device_type: Option<String>,
    pub device_protocol: Option<String>,
    pub device_serial_number: Option<String>,
    pub device_connection_params: Option<String>,
}

pub async fn create_command(pool: &DbPool, command: &Command) -> Result<()> {
    sqlx::query(
        r#"
        INSERT INTO commands (id, device_id, command_type, params, status, priority, created_at, started_at, completed_at, timeout_at, result)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&command.id)
    .bind(&command.device_id)
    .bind(&command.command_type)
    .bind(&command.params)
    .bind(&command.status)
    .bind(command.priority)
    .bind(&command.created_at)
    .bind(&command.started_at)
    .bind(&command.completed_at)
    .bind(&command.timeout_at)
    .bind(&command.result)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_command_by_id(pool: &DbPool, id: &str) -> Result<Option<Command>> {
    let command = sqlx::query_as::<_, Command>(
        "SELECT * FROM commands WHERE id = ?"
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(command)
}

pub async fn update_command(pool: &DbPool, command: &Command) -> Result<()> {
    sqlx::query(
        r#"
        UPDATE commands 
        SET status = ?, started_at = ?, completed_at = ?, result = ?
        WHERE id = ?
        "#,
    )
    .bind(&command.status)
    .bind(&command.started_at)
    .bind(&command.completed_at)
    .bind(&command.result)
    .bind(&command.id)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn list_commands_by_device(pool: &DbPool, device_id: &str, limit: i64) -> Result<Vec<Command>> {
    let commands = sqlx::query_as::<_, Command>(
        "SELECT * FROM commands WHERE device_id = ? ORDER BY created_at DESC LIMIT ?"
    )
    .bind(device_id)
    .bind(limit)
    .fetch_all(pool)
    .await?;

    Ok(commands)
}

pub async fn list_pending_commands(pool: &DbPool) -> Result<Vec<Command>> {
    let commands = sqlx::query_as::<_, Command>(
        r#"SELECT * FROM commands WHERE status IN ('"queued"', '"processing"') ORDER BY priority ASC, created_at ASC"#
    )
    .fetch_all(pool)
    .await?;

    Ok(commands)
}

pub async fn list_commands_with_device(pool: &DbPool, limit: i64) -> Result<Vec<CommandWithDeviceRow>> {
    let commands = sqlx::query_as::<_, CommandWithDeviceRow>(
        r#"
        SELECT
            c.id AS command_id,
            c.device_id,
            c.command_type,
            c.status,
            c.params,
            c.result,
            c.created_at,
            d.name AS device_code,
            d.device_type,
            d.protocol AS device_protocol,
            d.serial_number AS device_serial_number,
            d.connection_params AS device_connection_params
        FROM commands c
        LEFT JOIN devices d ON d.id = c.device_id
        ORDER BY c.created_at DESC
        LIMIT ?
        "#
    )
    .bind(limit)
    .fetch_all(pool)
    .await?;

    Ok(commands)
}

pub async fn list_commands_with_device_paginated(
    pool: &DbPool,
    limit: i64,
    offset: i64,
) -> Result<Vec<CommandWithDeviceRow>> {
    let commands = sqlx::query_as::<_, CommandWithDeviceRow>(
        r#"
        SELECT
            c.id AS command_id,
            c.device_id,
            c.command_type,
            c.status,
            c.params,
            c.result,
            c.created_at,
            d.name AS device_code,
            d.device_type,
            d.protocol AS device_protocol,
            d.serial_number AS device_serial_number,
            d.connection_params AS device_connection_params
        FROM commands c
        LEFT JOIN devices d ON d.id = c.device_id
        ORDER BY c.created_at DESC
        LIMIT ? OFFSET ?
        "#
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    Ok(commands)
}

pub async fn count_commands(pool: &DbPool) -> Result<i64> {
    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM commands")
        .fetch_one(pool)
        .await?;

    Ok(count)
}

pub async fn list_commands_with_device_paginated_for_user(
    pool: &DbPool,
    user_id: &str,
    limit: i64,
    offset: i64,
) -> Result<Vec<CommandWithDeviceRow>> {
    let commands = sqlx::query_as::<_, CommandWithDeviceRow>(
        r#"
        SELECT
            c.id AS command_id,
            c.device_id,
            c.command_type,
            c.status,
            c.params,
            c.result,
            c.created_at,
            d.name AS device_code,
            d.device_type,
            d.protocol AS device_protocol,
            d.serial_number AS device_serial_number,
            d.connection_params AS device_connection_params
        FROM commands c
        INNER JOIN user_devices ud ON ud.device_id = c.device_id
        LEFT JOIN devices d ON d.id = c.device_id
        WHERE ud.user_id = ?
        ORDER BY c.created_at DESC
        LIMIT ? OFFSET ?
        "#
    )
    .bind(user_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    Ok(commands)
}

pub async fn count_commands_for_user(pool: &DbPool, user_id: &str) -> Result<i64> {
    let (count,): (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)
        FROM commands c
        INNER JOIN user_devices ud ON ud.device_id = c.device_id
        WHERE ud.user_id = ?
        "#
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;

    Ok(count)
}
