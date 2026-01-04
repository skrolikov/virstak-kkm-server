use crate::models::Operation;
use crate::db::DbPool;
use anyhow::Result;

pub async fn create_operation(pool: &DbPool, operation: &Operation) -> Result<()> {
    sqlx::query(
        r#"
        INSERT INTO operations (id, device_id, command_id, operation_type, status, request_data, response_data, error_code, error_message, execution_time_ms, created_at, completed_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&operation.id)
    .bind(&operation.device_id)
    .bind(&operation.command_id)
    .bind(&operation.operation_type)
    .bind(&operation.status)
    .bind(&operation.request_data)
    .bind(&operation.response_data)
    .bind(&operation.error_code)
    .bind(&operation.error_message)
    .bind(operation.execution_time_ms.map(|t| t as i64))
    .bind(&operation.created_at)
    .bind(&operation.completed_at)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_operation_by_id(pool: &DbPool, id: &str) -> Result<Option<Operation>> {
    let operation = sqlx::query_as::<_, Operation>(
        "SELECT * FROM operations WHERE id = ?"
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(operation)
}

pub async fn update_operation(pool: &DbPool, operation: &Operation) -> Result<()> {
    sqlx::query(
        r#"
        UPDATE operations 
        SET status = ?, response_data = ?, error_code = ?, error_message = ?, execution_time_ms = ?, completed_at = ?
        WHERE id = ?
        "#,
    )
    .bind(&operation.status)
    .bind(&operation.response_data)
    .bind(&operation.error_code)
    .bind(&operation.error_message)
    .bind(operation.execution_time_ms.map(|t| t as i64))
    .bind(&operation.completed_at)
    .bind(&operation.id)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn list_operations(pool: &DbPool, limit: i64, offset: i64) -> Result<Vec<Operation>> {
    let operations = sqlx::query_as::<_, Operation>(
        "SELECT * FROM operations ORDER BY created_at DESC LIMIT ? OFFSET ?"
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    Ok(operations)
}

pub async fn list_operations_by_device(pool: &DbPool, device_id: &str, limit: i64) -> Result<Vec<Operation>> {
    let operations = sqlx::query_as::<_, Operation>(
        "SELECT * FROM operations WHERE device_id = ? ORDER BY created_at DESC LIMIT ?"
    )
    .bind(device_id)
    .bind(limit)
    .fetch_all(pool)
    .await?;

    Ok(operations)
}

pub async fn count_operations(pool: &DbPool) -> Result<i64> {
    let count = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM operations")
        .fetch_one(pool)
        .await?;

    Ok(count)
}
