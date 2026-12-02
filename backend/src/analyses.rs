//! Analysis job API routes.

use axum::{
    Router, extract::Json, http::StatusCode, middleware, response::IntoResponse, routing::get,
};
use serde_json::json;

#[allow(dead_code)]
pub struct AnalysisState;

pub fn routes() -> Router {
    let reads = Router::new()
        .route("/api/v1/analyses", get(list_analyses))
        .route("/api/v1/analyses/{id}", get(get_analysis))
        .route("/api/v1/analyses/{id}/events", get(get_analysis_events));
    let writes = Router::new()
        .route("/api/v1/analyses", axum::routing::post(create_analysis))
        .route(
            "/api/v1/analyses/{id}",
            axum::routing::delete(cancel_analysis),
        )
        .route_layer(middleware::from_fn(crate::auth::analyst_middleware));
    reads.merge(writes)
}

async fn list_analyses() -> impl IntoResponse {
    (StatusCode::OK, Json(json!({ "analyses": [] })))
}

async fn create_analysis(Json(_payload): Json<serde_json::Value>) -> impl IntoResponse {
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
    (StatusCode::OK, Json(json!({ "events": [] })))
}
