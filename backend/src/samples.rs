//! Sample management API routes.

use axum::{
    Router, extract::Json, http::StatusCode, middleware, response::IntoResponse, routing::get,
};
use serde_json::json;

#[allow(dead_code)]
pub struct SampleState;

pub fn routes() -> Router {
    let reads = Router::new()
        .route("/api/v1/samples", get(list_samples))
        .route("/api/v1/samples/{id}", get(get_sample))
        .route("/api/v1/samples/{id}/metadata", get(get_sample_metadata));
    let writes = Router::new()
        .route("/api/v1/samples", axum::routing::post(upload_sample))
        .route_layer(middleware::from_fn(crate::auth::analyst_middleware));
    reads.merge(writes)
}

async fn list_samples() -> impl IntoResponse {
    (StatusCode::OK, Json(json!({ "samples": [] })))
}

async fn upload_sample(Json(_payload): Json<serde_json::Value>) -> impl IntoResponse {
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
