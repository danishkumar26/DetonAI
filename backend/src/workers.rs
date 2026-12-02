//! Worker management API routes for distributed deployment.

use axum::{
    extract::Json,
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Router,
};
use serde_json::json;

#[allow(dead_code)]
pub struct WorkerState;

pub fn routes() -> Router {
    Router::new()
        .route("/api/v1/workers", get(list_workers).post(register_worker))
        .route(
            "/api/v1/workers/:id",
            get(get_worker).delete(revoke_worker),
        )
}

async fn list_workers() -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(json!({ "workers": [], "message": "Worker registration requires QEMU/KVM sandbox workers" })),
    )
}

async fn register_worker(
    Json(_payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(json!({ "status": "worker registration endpoint ready" })),
    )
}

async fn get_worker() -> impl IntoResponse {
    (
        StatusCode::NOT_FOUND,
        Json(json!({ "error": "worker not found" })),
    )
}

async fn revoke_worker() -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(json!({ "status": "worker revocation endpoint ready" })),
    )
}
