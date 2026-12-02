//! Analysis job API routes.

use axum::{
    extract::Json,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Router,
};
use serde_json::json;

#[allow(dead_code)]
pub struct AnalysisState;

pub fn routes() -> Router {
    Router::new()
        .route(
            "/api/v1/analyses",
            get(list_analyses).post(create_analysis),
        )
        .route(
            "/api/v1/analyses/:id",
            get(get_analysis).delete(cancel_analysis),
        )
        .route(
            "/api/v1/analyses/:id/events",
            get(get_analysis_events),
        )
}

async fn list_analyses() -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(json!({ "analyses": [] })),
    )
}

async fn create_analysis(
    Json(_payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(json!({ "status": "analysis creation endpoint ready" })),
    )
}

async fn get_analysis() -> impl IntoResponse {
    (
        StatusCode::NOT_FOUND,
        Json(json!({ "error": "analysis not found" })),
    )
}

async fn cancel_analysis() -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(json!({ "status": "analysis cancellation endpoint ready" })),
    )
}

async fn get_analysis_events() -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(json!({ "events": [] })),
    )
}
