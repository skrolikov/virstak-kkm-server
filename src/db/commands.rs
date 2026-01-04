use crate::models::Command;
use crate::db::DbPool;
use anyhow::Result;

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
