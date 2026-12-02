//! Sample management API routes.

use axum::{
    extract::Json,
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Router,
};
use serde_json::json;

#[allow(dead_code)]
pub struct SampleState;

pub fn routes() -> Router {
    Router::new()
        .route("/api/v1/samples", get(list_samples).post(upload_sample))
        .route(
            "/api/v1/samples/:id",
            get(get_sample),
        )
        .route(
            "/api/v1/samples/:id/metadata",
            get(get_sample_metadata),
        )
}

async fn list_samples() -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(json!({ "samples": [] })),
    )
}

async fn upload_sample(
    Json(_payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(json!({ "status": "sample upload endpoint ready" })),
    )
}

async fn get_sample() -> impl IntoResponse {
    (
        StatusCode::NOT_FOUND,
        Json(json!({ "error": "sample not found" })),
    )
}

async fn get_sample_metadata() -> impl IntoResponse {
    (
        StatusCode::NOT_FOUND,
        Json(json!({ "error": "sample metadata not found" })),
    )
}
