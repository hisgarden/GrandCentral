use std::sync::{Arc, Mutex};

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use gitstate::task::{Task, TaskStatus};
use gitstate::GitStateManager;
use serde::{Deserialize, Serialize};

use crate::router::CostRouter;

/// Shared application state passed to all handlers.
pub struct AppState {
    pub git: Arc<Mutex<GitStateManager>>,
    pub router: Arc<CostRouter>,
    pub worker_count: usize,
}

// --- Request/Response types ---

#[derive(Deserialize)]
pub struct CreateTaskRequest {
    pub description: String,
    pub prompt: String,
    #[serde(default)]
    pub provider: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
}

#[derive(Serialize)]
pub struct CreateTaskResponse {
    pub id: String,
    pub branch: String,
    pub status: String,
}

#[derive(Deserialize)]
pub struct ListTasksQuery {
    pub status: Option<String>,
}

#[derive(Serialize)]
pub struct TaskResponse {
    #[serde(flatten)]
    pub task: Task,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response: Option<String>,
}

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
}

#[derive(Serialize)]
pub struct WorkersResponse {
    pub count: usize,
    pub status: String,
}

// --- Handlers ---

pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "healthy".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

pub async fn create_task(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateTaskRequest>,
) -> Result<(StatusCode, Json<CreateTaskResponse>), AppError> {
    let provider = req.provider.unwrap_or_else(|| "auto".to_string());
    let task = Task::new(req.description, provider, req.model);
    let task_id = task.id.clone();
    let branch = task.branch_name();

    let mgr = state
        .git
        .lock()
        .map_err(|e| anyhow::anyhow!("Lock poisoned: {}", e))?;
    mgr.create_task(&task, &req.prompt)?;

    Ok((
        StatusCode::CREATED,
        Json(CreateTaskResponse {
            id: task_id,
            branch,
            status: "queued".to_string(),
        }),
    ))
}

pub async fn list_tasks(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListTasksQuery>,
) -> Result<Json<Vec<Task>>, AppError> {
    let status_filter = query.status.as_deref().and_then(|s| match s {
        "queued" => Some(TaskStatus::Queued),
        "running" => Some(TaskStatus::Running),
        "completed" => Some(TaskStatus::Completed),
        "failed" => Some(TaskStatus::Failed),
        "cancelled" => Some(TaskStatus::Cancelled),
        _ => None,
    });

    let mgr = state
        .git
        .lock()
        .map_err(|e| anyhow::anyhow!("Lock poisoned: {}", e))?;
    let tasks = mgr.list_tasks(status_filter)?;
    Ok(Json(tasks))
}

pub async fn get_task(
    State(state): State<Arc<AppState>>,
    Path(task_id): Path<String>,
) -> Result<Json<TaskResponse>, AppError> {
    let mgr = state
        .git
        .lock()
        .map_err(|e| anyhow::anyhow!("Lock poisoned: {}", e))?;
    let task = mgr.get_task(&task_id)?;
    let response = mgr.get_response(&task_id)?;

    Ok(Json(TaskResponse { task, response }))
}

pub async fn cancel_task(
    State(state): State<Arc<AppState>>,
    Path(task_id): Path<String>,
) -> Result<Json<Task>, AppError> {
    let mgr = state
        .git
        .lock()
        .map_err(|e| anyhow::anyhow!("Lock poisoned: {}", e))?;
    mgr.update_status(&task_id, TaskStatus::Cancelled)?;
    let task = mgr.get_task(&task_id)?;
    Ok(Json(task))
}

pub async fn list_providers(
    State(state): State<Arc<AppState>>,
) -> Json<Vec<crate::router::ProviderInfo>> {
    let infos = state.router.list_providers().await;
    Json(infos)
}

pub async fn workers(State(state): State<Arc<AppState>>) -> Json<WorkersResponse> {
    Json(WorkersResponse {
        count: state.worker_count,
        status: "running".to_string(),
    })
}

// --- Error handling ---

pub struct AppError(anyhow::Error);

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let body = serde_json::json!({ "error": self.0.to_string() });
        (StatusCode::INTERNAL_SERVER_ERROR, Json(body)).into_response()
    }
}

impl<E: Into<anyhow::Error>> From<E> for AppError {
    fn from(err: E) -> Self {
        Self(err.into())
    }
}
