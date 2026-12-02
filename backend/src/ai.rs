//! AI provider and orchestration API handlers.

use axum::{
    Router,
    extract::{Json, State},
    http::StatusCode,
    middleware,
    response::IntoResponse,
    routing::get,
};
use serde_json::json;
use std::sync::Arc;

use detonai_ai_orchestrator::{ModelRouter, ProviderManager};
use detonai_llm_core::{LlmRequest, ProviderConfig};

pub struct AiState {
    pub router: Arc<ModelRouter>,
    pub manager: Arc<ProviderManager>,
}

#[allow(dead_code)]
impl Clone for AiState {
    fn clone(&self) -> Self {
        Self {
            router: Arc::clone(&self.router),
            manager: Arc::clone(&self.manager),
        }
    }
}

#[allow(dead_code)]
pub fn routes(state: AiState) -> Router {
    let admin = Router::new()
        .route(
            "/api/v1/ai/providers",
            get(list_providers).post(add_provider),
        )
        .route(
            "/api/v1/ai/providers/test",
            axum::routing::post(test_provider),
        )
        .route_layer(middleware::from_fn(crate::auth::admin_middleware));
    let analyst = Router::new()
        .route("/api/v1/ai/analyze", axum::routing::post(analyze))
        .route("/api/v1/ai/chat", axum::routing::post(chat))
        .route("/api/v1/ai/agents", get(list_agents))
        .route_layer(middleware::from_fn(crate::auth::analyst_middleware));
    admin.merge(analyst).with_state(state)
}

#[allow(dead_code)]
pub async fn list_providers(State(state): State<AiState>) -> impl IntoResponse {
    let configs = state.manager.list_configs().await;
    // Mask API keys before sending to frontend
    let masked: Vec<_> = configs
        .into_iter()
        .map(|mut c| {
            c.api_key = c.api_key.map(|_| "****".to_string());
            c
        })
        .collect();
    (StatusCode::OK, Json(json!({ "providers": masked })))
}

#[allow(dead_code)]
pub async fn add_provider(
    State(state): State<AiState>,
    Json(config): Json<ProviderConfig>,
) -> impl IntoResponse {
    match state.manager.add_provider(config.clone()).await {
        Ok(()) => (StatusCode::CREATED, Json(json!({ "status": "added" }))),
        Err(_) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid provider configuration" })),
        ),
    }
}

#[allow(dead_code)]
pub async fn test_provider(
    State(state): State<AiState>,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    let name = payload.get("name").and_then(|v| v.as_str()).unwrap_or("");
    match state.manager.test_connection(name).await {
        Ok(result) => (StatusCode::OK, Json(json!(result))),
        Err(_) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "provider is unavailable or invalid" })),
        ),
    }
}

#[allow(dead_code)]
pub async fn analyze(
    State(_state): State<AiState>,
    Json(_request): Json<LlmRequest>,
) -> impl IntoResponse {
    // Placeholder: real agent orchestration in Milestone 6
    (
        StatusCode::NOT_IMPLEMENTED,
        Json(json!({ "error": "AI analysis not yet implemented" })),
    )
}

#[allow(dead_code)]
pub async fn chat(
    State(_state): State<AiState>,
    Json(_request): Json<LlmRequest>,
) -> impl IntoResponse {
    // Placeholder: real AI chat in Milestone 6
    (
        StatusCode::NOT_IMPLEMENTED,
        Json(json!({ "error": "AI chat not yet implemented" })),
    )
}

#[allow(dead_code)]
pub async fn list_agents() -> impl IntoResponse {
    let agents = vec![
        "static-analyst",
        "process-analyst",
        "network-analyst",
        "behavior-analyst",
        "threat-intelligence",
        "reverse-engineering",
        "report-generator",
        "reviewer",
    ];
    (StatusCode::OK, Json(json!({ "agents": agents })))
}
