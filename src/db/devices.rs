use crate::models::Device;
use crate::db::DbPool;
use anyhow::Result;

pub async fn create_device(pool: &DbPool, device: &Device) -> Result<()> {
    sqlx::query(
        r#"
        INSERT INTO devices (id, name, device_type, protocol, connection_params, serial_number, is_active, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&device.id)
    .bind(&device.name)
    .bind(&device.device_type)
    .bind(&device.protocol)
    .bind(&device.connection_params)
    .bind(&device.serial_number)
    .bind(device.is_active)
    .bind(&device.created_at)
    .bind(&device.updated_at)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_device_by_id(pool: &DbPool, id: &str) -> Result<Option<Device>> {
    let device = sqlx::query_as::<_, Device>(
        "SELECT * FROM devices WHERE id = ?"
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(device)
}

pub async fn get_device_by_code(pool: &DbPool, code: &str) -> Result<Option<Device>> {
    let device = sqlx::query_as::<_, Device>(
        "SELECT * FROM devices WHERE name = ?"
    )
    .bind(code)
    .fetch_optional(pool)
    .await?;

    Ok(device)
}

pub async fn list_devices(pool: &DbPool) -> Result<Vec<Device>> {
    let devices = sqlx::query_as::<_, Device>(
        "SELECT * FROM devices ORDER BY created_at DESC"
    )
    .fetch_all(pool)
    .await?;

    Ok(devices)
}

pub async fn list_active_devices(pool: &DbPool) -> Result<Vec<Device>> {
    let devices = sqlx::query_as::<_, Device>(
        "SELECT * FROM devices WHERE is_active = 1 ORDER BY created_at DESC"
    )
    .fetch_all(pool)
    .await?;

    Ok(devices)
}

pub async fn update_device(pool: &DbPool, device: &Device) -> Result<()> {
    sqlx::query(
        r#"
        UPDATE devices 
        SET name = ?, device_type = ?, protocol = ?, connection_params = ?, serial_number = ?, is_active = ?, updated_at = ?
        WHERE id = ?
        "#,
    )
    .bind(&device.name)
    .bind(&device.device_type)
    .bind(&device.protocol)
    .bind(&device.connection_params)
    .bind(&device.serial_number)
    .bind(device.is_active)
    .bind(&device.updated_at)
    .bind(&device.id)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn update_device_serial_number(pool: &DbPool, id: &str, serial_number: &str) -> Result<()> {
    sqlx::query(
        r#"
        UPDATE devices 
        SET serial_number = ?, updated_at = datetime('now')
        WHERE id = ?
        "#,
    )
    .bind(serial_number)
    .bind(id)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn delete_device(pool: &DbPool, id: &str) -> Result<()> {
    // Also delete related commands and operations
    sqlx::query("DELETE FROM operations WHERE device_id = ?")
        .bind(id)
        .execute(pool)
        .await?;

    sqlx::query("DELETE FROM commands WHERE device_id = ?")
        .bind(id)
        .execute(pool)
        .await?;

    sqlx::query("DELETE FROM devices WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(())
}
