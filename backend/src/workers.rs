//! Worker management API routes for distributed deployment.

use axum::{
    Router, extract::Json, http::StatusCode, middleware, response::IntoResponse, routing::get,
};
use serde_json::json;

#[allow(dead_code)]
pub struct WorkerState;

pub fn routes() -> Router {
    let reads = Router::new()
        .route("/api/v1/workers", get(list_workers))
        .route("/api/v1/workers/{id}", get(get_worker));
    let writes = Router::new()
        .route("/api/v1/workers", axum::routing::post(register_worker))
        .route("/api/v1/workers/{id}", axum::routing::delete(revoke_worker))
        .route_layer(middleware::from_fn(crate::auth::admin_middleware));
    reads.merge(writes)
}

async fn list_workers() -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(
            json!({ "workers": [], "message": "Worker registration requires QEMU/KVM sandbox workers" }),
        ),
    )
}

async fn register_worker(Json(_payload): Json<serde_json::Value>) -> impl IntoResponse {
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
