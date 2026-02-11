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
        let command_type = command.command_type.clone();

        tracing::info!(
            "Queue submit start: command_id={}, device_id={}, type={}",
            command_id,
            device_id,
            command_type
        );

        // Save command to database
        db_commands::create_command(&self.db_pool, &command).await?;
        tracing::info!(
            "Queue submit: command persisted in DB, command_id={}",
            command_id
        );

        // Add to queue
        {
            let mut queue_mgr = self.queue_manager.lock().await;
            queue_mgr.enqueue_command(&device_id, command.clone());
            let queue_len = queue_mgr.queue_len(&device_id);
            let is_processing = queue_mgr.is_queue_processing(&device_id);
            tracing::info!(
                "Queue submit: enqueued command_id={}, device_id={}, queue_len={}, is_processing={}",
                command_id,
                device_id,
                queue_len,
                is_processing
            );
        }

        // Start queue processor if not already running
        self.start_queue_processor(device_id.clone()).await;
        tracing::info!(
            "Queue submit complete: command_id={}, device_id={}",
            command_id,
            device_id
        );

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
                tracing::info!(
                    "Queue processor already running for device_id={}, current_command_id={:?}, queue_len={}",
                    device_id,
                    queue_mgr.queue_current_command_id(&device_id),
                    queue_mgr.queue_len(&device_id)
                );
                return;
            }
        }

        // Set processing flag
        {
            let mut queue_mgr = queue_manager.lock().await;
            queue_mgr.set_queue_processing(&device_id, true);
            tracing::info!(
                "Queue processor flag set: device_id={}, queue_len={}",
                device_id,
                queue_mgr.queue_len(&device_id)
            );
        }

        // Spawn async task to process queue
        tracing::info!("Queue processor spawn: device_id={}", device_id);
        tokio::spawn(async move {
            loop {
                // Get next command
                let command = {
                    let mut queue_mgr = queue_manager.lock().await;
                    let next = queue_mgr.dequeue_command(&device_id);
                    match &next {
                        Some(cmd) => {
                            queue_mgr.set_current_command(&device_id, Some(cmd.clone()));
                            tracing::info!(
                                "Queue dequeue: device_id={}, command_id={}, queue_len_after_dequeue={}",
                                device_id,
                                cmd.id,
                                queue_mgr.queue_len(&device_id)
                            );
                        }
                        None => {
                            queue_mgr.set_current_command(&device_id, None);
                            tracing::info!(
                                "Queue dequeue: empty queue for device_id={}, queue_len={}",
                                device_id,
                                queue_mgr.queue_len(&device_id)
                            );
                        }
                    }
                    next
                };

                match command {
                    Some(mut cmd) => {
                        tracing::info!(
                            "Command processing start: command_id={}, device_id={}, type={}",
                            cmd.id,
                            device_id,
                            cmd.command_type
                        );

                        // Update command status to Processing
                        cmd.set_status(CommandStatus::Processing);
                        cmd.started_at = Some(Utc::now());
                        if let Err(e) = db_commands::update_command(&db_pool, &cmd).await {
                            tracing::error!(
                                "Failed to update command status to Processing: command_id={}, error={}",
                                cmd.id,
                                e
                            );
                        } else {
                            tracing::info!("Command status updated to Processing: command_id={}", cmd.id);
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
                                tracing::info!("Command processing completed: command_id={}", cmd.id);
                            }
                            Err(e) => {
                                tracing::error!("Command execution failed: command_id={}, error={}", cmd.id, e);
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
                            tracing::error!(
                                "Failed to persist command final status: command_id={}, error={}",
                                cmd.id,
                                e
                            );
                        } else {
                            tracing::info!(
                                "Command final status persisted: command_id={}, status={}",
                                cmd.id,
                                cmd.status
                            );
                        }

                        {
                            let mut queue_mgr = queue_manager.lock().await;
                            queue_mgr.set_current_command(&device_id, None);
                            tracing::info!(
                                "Queue post-process state: device_id={}, queue_len={}, is_processing={}",
                                device_id,
                                queue_mgr.queue_len(&device_id),
                                queue_mgr.is_queue_processing(&device_id)
                            );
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
            queue_mgr.set_current_command(&device_id, None);
            tracing::info!(
                "Queue processor stopped: device_id={}, queue_len={}, is_processing={}",
                device_id,
                queue_mgr.queue_len(&device_id),
                queue_mgr.is_queue_processing(&device_id)
            );
        });
    }

    async fn process_command_static(
        driver_manager: &Arc<DriverManager>,
        db_pool: &DbPool,
        command: &mut Command,
    ) -> Result<crate::models::CommandResult> {
        let start_time = Instant::now();
        tracing::info!(
            "Command execution pipeline start: command_id={}, device_id={}, type={}",
            command.id,
            command.device_id,
            command.command_type
        );

        // Get device from database
        let device = crate::db::devices::get_device_by_id(db_pool, &command.device_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Device not found".to_string()))?;
        tracing::info!(
            "Command execution: device loaded, command_id={}, resolved_device_id={}, protocol_raw={}",
            command.id,
            device.id,
            device.protocol
        );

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
        tracing::info!(
            "Command execution: operation created, command_id={}, operation_id={}",
            command.id,
            operation.id
        );

        // Get the shared driver instance for this device
        // This ensures only one connection to the physical device at a time
        let protocol = device.get_protocol();
        tracing::info!(
            "Command execution: requesting driver, command_id={}, device_id={}, protocol={:?}",
            command.id,
            device.id,
            protocol
        );
        let driver = driver_manager.get_driver_for_device(&device.id, &protocol).await.map_err(|e| {
            AppError::Driver(format!("Failed to get driver: {}", e))
        })?;
        tracing::info!(
            "Command execution: driver acquired, command_id={}, device_id={}",
            command.id,
            device.id
        );

        // Execute command
        let mut driver_guard = driver.lock().await;

        // Connect if not connected
        if !driver_guard.is_connected() {
            let conn_params = device.get_connection_params();
            tracing::info!(
                "Command execution: driver not connected, connecting now, command_id={}, device_id={}",
                command.id,
                device.id
            );
            driver_guard.connect(&conn_params).await.map_err(|e| {
                AppError::Driver(format!("Failed to connect to device: {}", e))
            })?;
            tracing::info!(
                "Command execution: driver connected, command_id={}, device_id={}",
                command.id,
                device.id
            );
        } else {
            tracing::info!(
                "Command execution: driver already connected, command_id={}, device_id={}",
                command.id,
                device.id
            );
        }

        // Execute command
        tracing::info!(
            "Command execution: execute_command call, command_id={}, type={}",
            command.id,
            command.command_type
        );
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
        tracing::info!(
            "Command execution pipeline success: command_id={}, operation_id={}, execution_time_ms={}",
            command.id,
            operation.id,
            execution_time
        );

        Ok(result)
    }

    pub async fn get_command_status(&self, command_id: &str) -> Result<Command> {
        let command = db_commands::get_command_by_id(&self.db_pool, command_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Command not found".to_string()))?;

        Ok(command)
    }
}
