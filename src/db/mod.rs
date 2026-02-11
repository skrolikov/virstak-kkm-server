use anyhow::Result;
use sqlx::{sqlite::SqlitePoolOptions, Pool, Sqlite};

pub mod devices;
pub mod commands;
pub mod operations;
pub mod users;

pub type DbPool = Pool<Sqlite>;

pub async fn init_database(database_url: &str) -> Result<DbPool> {
    use std::path::{Path, PathBuf};
    use std::env;

    // Extract database file path from URL
    let db_path = database_url.strip_prefix("sqlite://").unwrap_or("data/data.db");
    
    // Convert to absolute path if relative
    let full_db_path = if Path::new(db_path).is_absolute() {
        db_path.to_string()
    } else {
        // Use ProgramData for services, APPDATA for user mode, or current dir as fallback
        let base_dir = if let Ok(program_data) = env::var("ProgramData") {
            PathBuf::from(program_data).join("OpenKKMServer")
        } else if let Ok(appdata) = env::var("APPDATA") {
            PathBuf::from(appdata).join("OpenKKMServer")
        } else {
            env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        };
        
        base_dir.join(db_path).to_string_lossy().to_string()
    };

    tracing::info!("Database path: {}", full_db_path);

    // Get parent directory of database file and ensure it exists
    if let Some(parent) = Path::new(&full_db_path).parent() {
        std::fs::create_dir_all(parent)?;
        tracing::info!("Database parent directory created/exists: {:?}", parent);
    }

    // Create database file if it doesn't exist
    let db_file_path = Path::new(&full_db_path);
    if !db_file_path.exists() {
        std::fs::File::create(db_file_path)?;
        tracing::info!("Database file created: {:?}", db_file_path);
    }

    // Construct proper SQLite URL with absolute path
    let sqlite_url = format!("sqlite://{}", full_db_path);
    
    tracing::info!("Connecting to database: {}", sqlite_url);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&sqlite_url)
        .await?;

    tracing::info!("Database connected successfully");
    
    Ok(pool)
}

pub async fn run_migrations(pool: &DbPool) -> Result<()> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS users (
            id TEXT PRIMARY KEY NOT NULL,
            username TEXT UNIQUE NOT NULL,
            password_hash TEXT NOT NULL,
            email TEXT,
            role TEXT NOT NULL,
            is_active BOOLEAN NOT NULL DEFAULT 1,
            last_login TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS devices (
            id TEXT PRIMARY KEY NOT NULL,
            name TEXT NOT NULL,
            device_type TEXT NOT NULL,
            protocol TEXT NOT NULL,
            connection_params TEXT NOT NULL,
            serial_number TEXT,
            is_active BOOLEAN NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS commands (
            id TEXT PRIMARY KEY NOT NULL,
            device_id TEXT NOT NULL,
            command_type TEXT NOT NULL,
            params TEXT NOT NULL,
            status TEXT NOT NULL,
            priority INTEGER NOT NULL DEFAULT 128,
            created_at TEXT NOT NULL,
            started_at TEXT,
            completed_at TEXT,
            timeout_at TEXT NOT NULL,
            result TEXT,
            FOREIGN KEY (device_id) REFERENCES devices(id)
        )
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS operations (
            id TEXT PRIMARY KEY NOT NULL,
            device_id TEXT NOT NULL,
            command_id TEXT,
            operation_type TEXT NOT NULL,
            status TEXT NOT NULL,
            request_data TEXT NOT NULL,
            response_data TEXT,
            error_code TEXT,
            error_message TEXT,
            execution_time_ms INTEGER,
            created_at TEXT NOT NULL,
            completed_at TEXT,
            FOREIGN KEY (device_id) REFERENCES devices(id),
            FOREIGN KEY (command_id) REFERENCES commands(id)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // Create indexes
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_devices_active ON devices(is_active)")
        .execute(pool)
        .await?;
    
    // Device code is stored in `name` and must be unique
    sqlx::query("CREATE UNIQUE INDEX IF NOT EXISTS idx_devices_name_unique ON devices(name)")
        .execute(pool)
        .await?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_commands_device ON commands(device_id)")
        .execute(pool)
        .await?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_commands_status ON commands(status)")
        .execute(pool)
        .await?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_operations_device ON operations(device_id)")
        .execute(pool)
        .await?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_operations_created ON operations(created_at)")
        .execute(pool)
        .await?;

    // Create user_devices table (many-to-many relationship)
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS user_devices (
            user_id TEXT NOT NULL,
            device_id TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            
            PRIMARY KEY (user_id, device_id),
            FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
            FOREIGN KEY (device_id) REFERENCES devices(id) ON DELETE CASCADE
        )
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_user_devices_user_id ON user_devices(user_id)")
        .execute(pool)
        .await?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_user_devices_device_id ON user_devices(device_id)")
        .execute(pool)
        .await?;

    Ok(())
}

pub async fn create_default_user(pool: &DbPool) -> Result<()> {
    use crate::models::{User, UserRole};

    // Check if admin user exists
    let exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM users WHERE username = 'admin'"
    )
    .fetch_one(pool)
    .await?;

    if exists == 0 {
        let admin = User::new("admin".to_string(), "admin", UserRole::Administrator)?;
        users::create_user(pool, &admin).await?;
        tracing::info!("Default admin user created (username: admin, password: admin)");
    }

    Ok(())
}
