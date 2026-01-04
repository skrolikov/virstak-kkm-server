use crate::db::operations as db_operations;
use crate::service::AppState;
use crate::{AppError, Result};
use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ListOperationsQuery {
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
}

fn default_limit() -> i64 {
    50
}

pub async fn list_operations(
    State(state): State<AppState>,
    Query(query): Query<ListOperationsQuery>,
) -> Result<Json<serde_json::Value>> {
    let operations = db_operations::list_operations(&state.db_pool, query.limit, query.offset).await?;
    let total = db_operations::count_operations(&state.db_pool).await?;

    Ok(Json(serde_json::json!({
        "operations": operations,
        "total": total,
        "limit": query.limit,
        "offset": query.offset,
    })))
}

pub async fn get_operation(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>> {
    let operation = db_operations::get_operation_by_id(&state.db_pool, &id)
        .await?
        .ok_or_else(|| AppError::NotFound("Operation not found".to_string()))?;

    Ok(Json(serde_json::to_value(operation).unwrap()))
}
