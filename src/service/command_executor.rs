use crate::db::{commands as db_commands, operations as db_operations, DbPool};
use crate::drivers::DriverManager;
use crate::models::{Command, CommandStatus, Operation, OperationStatus, OperationType};
use crate::queue::QueueManager;
use crate::{AppError, Result};
use chrono::Utc;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Mutex;

pub struct CommandExecutor {
    driver_manager: Arc<DriverManager>,
    queue_manager: Arc<Mutex<QueueManager>>,
    db_pool: DbPool,
}

impl CommandExecutor {
    pub fn new(
        driver_manager: Arc<DriverManager>,
        queue_manager: Arc<Mutex<QueueManager>>,
        db_pool: DbPool,
    ) -> Self {
        Self {
            driver_manager,
            queue_manager,
            db_pool,
        }
    }

    pub async fn submit_command(&self, command: Command) -> Result<String> {
        let command_id = command.id.clone();
        let device_id = command.device_id.clone();

        // Save command to database
        db_commands::create_command(&self.db_pool, &command).await?;

        // Add to queue
        {
            let mut queue_mgr = self.queue_manager.lock().await;
            queue_mgr.enqueue_command(&device_id, command.clone());
        }

        // Start queue processor if not already running
        self.start_queue_processor(device_id.clone()).await;

        Ok(command_id)
    }

    pub async fn start_queue_processor(&self, device_id: String) {
        let queue_manager = self.queue_manager.clone();
        let driver_manager = self.driver_manager.clone();
        let db_pool = self.db_pool.clone();

        // Check if already processing
        {
            let queue_mgr = queue_manager.lock().await;
            if queue_mgr.is_queue_processing(&device_id) {
                return;
            }
        }

        // Set processing flag
        {
            let mut queue_mgr = queue_manager.lock().await;
            queue_mgr.set_queue_processing(&device_id, true);
        }

        // Spawn async task to process queue
        tokio::spawn(async move {
            loop {
                // Get next command
                let command = {
                    let mut queue_mgr = queue_manager.lock().await;
                    queue_mgr.dequeue_command(&device_id)
                };

                match command {
                    Some(mut cmd) => {
                        tracing::info!("Processing command {} for device {}", cmd.id, device_id);

                        // Update command status to Processing
                        cmd.set_status(CommandStatus::Processing);
                        cmd.started_at = Some(Utc::now());
                        if let Err(e) = db_commands::update_command(&db_pool, &cmd).await {
                            tracing::error!("Failed to update command status: {}", e);
                        }

                        // Process command
                        let result = Self::process_command_static(
                            &driver_manager,
                            &db_pool,
                            &mut cmd,
                        )
                        .await;

                        // Update command with result
                        match result {
                            Ok(cmd_result) => {
                                cmd.set_status(CommandStatus::Completed);
                                cmd.set_result(cmd_result);
                            }
                            Err(e) => {
                                tracing::error!("Command execution failed: {}", e);
                                cmd.set_status(CommandStatus::Failed);
                                let error_result = crate::models::CommandResult::error(
                                    "EXECUTION_ERROR".to_string(),
                                    e.to_string(),
                                    0,
                                );
                                cmd.set_result(error_result);
                            }
                        }

                        cmd.completed_at = Some(Utc::now());
                        if let Err(e) = db_commands::update_command(&db_pool, &cmd).await {
                            tracing::error!("Failed to save command result: {}", e);
                        }
                    }
                    None => {
                        // Queue is empty, stop processing
                        break;
                    }
                }
            }

            // Clear processing flag
            let mut queue_mgr = queue_manager.lock().await;
            queue_mgr.set_queue_processing(&device_id, false);
            tracing::info!("Queue processor stopped for device {}", device_id);
        });
    }

    async fn process_command_static(
        driver_manager: &Arc<DriverManager>,
        db_pool: &DbPool,
        command: &mut Command,
    ) -> Result<crate::models::CommandResult> {
        let start_time = Instant::now();

        // Get device from database
        let device = crate::db::devices::get_device_by_id(db_pool, &command.device_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Device not found".to_string()))?;

        // Create operation log
        let operation_type = match command.command_type.as_str() {
            "print_receipt" => OperationType::PrintReceipt,
            "open_shift" => OperationType::OpenShift,
            "close_shift" => OperationType::CloseShift,
            "x_report" => OperationType::XReport,
            "z_report" => OperationType::ZReport,
            _ => OperationType::DeviceStatus,
        };

        let mut operation = Operation::new(
            device.id.clone(),
            Some(command.id.clone()),
            operation_type,
            command.get_params(),
        );

        db_operations::create_operation(db_pool, &operation).await?;

        // Get the shared driver instance for this device
        // This ensures only one connection to the physical device at a time
        let protocol = device.get_protocol();
        let driver = driver_manager.get_driver_for_device(&device.id, &protocol).await.map_err(|e| {
            AppError::Driver(format!("Failed to get driver: {}", e))
        })?;

        // Execute command
        let mut driver_guard = driver.lock().await;

        // Connect if not connected
        if !driver_guard.is_connected() {
            let conn_params = device.get_connection_params();
            driver_guard.connect(&conn_params).await.map_err(|e| {
                AppError::Driver(format!("Failed to connect to device: {}", e))
            })?;
        }

        // Execute command
        let result = driver_guard.execute_command(command).await.map_err(|e| {
            AppError::Driver(format!("Command execution failed: {}", e))
        })?;

        let execution_time = start_time.elapsed().as_millis() as i64;

        // Update operation with result
        operation.status = serde_json::to_string(&OperationStatus::Success).unwrap();
        operation.response_data = Some(serde_json::to_string(&result.data).unwrap_or_default());
        operation.execution_time_ms = Some(execution_time);
        operation.completed_at = Some(Utc::now());

        db_operations::update_operation(db_pool, &operation).await?;

        Ok(result)
    }

    pub async fn get_command_status(&self, command_id: &str) -> Result<Command> {
        let command = db_commands::get_command_by_id(&self.db_pool, command_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Command not found".to_string()))?;

        Ok(command)
    }
}
