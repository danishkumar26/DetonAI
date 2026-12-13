//! Authentication and authorization middleware.
//!
//! JWT-based stateless authentication. Users log in with credentials and
//! receive a signed JWT. Protected endpoints require a valid `Authorization:
//! Bearer <token>` header. Claims include user ID, username, role, and tenant.

use axum::{
    Router,
    extract::{Request, State},
    http::{StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Json},
    routing::get,
};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// JWT signing key (loaded from env `DETONAI_JWT_SECRET`).
/// Fails startup if missing or insecure (less than 32 bytes).
pub struct AuthState {
    pub encoding_key: EncodingKey,
    pub decoding_key: DecodingKey,
    #[allow(dead_code)]
    pub jwt_secret: String,
    /// Revoked token jti claims (token revocation list).
    pub revoked_tokens: std::sync::RwLock<std::collections::HashSet<String>>,
}

/// Claims embedded in the JWT.
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String, // user ID
    pub username: String,
    pub role: String, // "admin", "analyst", "viewer"
    pub tenant_id: String,
    pub exp: usize,          // expiration (unix seconds)
    pub iat: usize,          // issued at
    pub jti: Option<String>, // JWT ID for revocation
}

/// Login request body.
#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

/// Login response body.
#[derive(Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub token_type: String,
    pub expires_in: u64,
}

/// Current user extracted from JWT.
#[derive(Clone, Debug)]
pub struct CurrentUser {
    pub user_id: String,
    pub username: String,
    pub role: String,
    pub tenant_id: String,
}

impl AuthState {
    /// Create a new AuthState from a JWT secret.
    /// Returns an error if the secret is missing or insecure (less than 32 bytes).
    pub fn new(secret: &str) -> anyhow::Result<Self> {
        if secret.is_empty() {
            anyhow::bail!("DETONAI_JWT_SECRET must be set");
        }
        if secret.len() < 32 {
            anyhow::bail!("DETONAI_JWT_SECRET must be at least 32 characters");
        }
        Ok(Self {
            encoding_key: EncodingKey::from_secret(secret.as_ref()),
            decoding_key: DecodingKey::from_secret(secret.as_ref()),
            jwt_secret: secret.to_string(),
            revoked_tokens: std::sync::RwLock::new(std::collections::HashSet::new()),
        })
    }

    pub fn create_token(
        &self,
        user_id: &str,
        username: &str,
        role: &str,
        tenant_id: &str,
    ) -> anyhow::Result<String> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() as usize;
        let jti = uuid::Uuid::new_v4().to_string();
        let claims = Claims {
            sub: user_id.to_string(),
            username: username.to_string(),
            role: role.to_string(),
            tenant_id: tenant_id.to_string(),
            exp: now + 3600, // 1 hour
            iat: now,
            jti: Some(jti.clone()),
        };
        let token = encode(&Header::new(Algorithm::HS256), &claims, &self.encoding_key)?;
        Ok(token)
    }

    pub fn verify_token(&self, token: &str) -> anyhow::Result<Claims> {
        let token_data = decode::<Claims>(
            token,
            &self.decoding_key,
            &Validation::new(Algorithm::HS256),
        )?;
        let claims = token_data.claims;

        // Check revocation
        if let Some(ref jti) = claims.jti
            && self.revoked_tokens.read().unwrap().contains(jti)
        {
            anyhow::bail!("token has been revoked");
        }

        Ok(claims)
    }

    /// Revoke a token by its JTI claim.
    pub fn revoke_token(&self, jti: &str) {
        self.revoked_tokens.write().unwrap().insert(jti.to_string());
    }

    /// Check if a token is revoked.
    #[allow(dead_code)]
    pub fn is_revoked(&self, jti: &str) -> bool {
        self.revoked_tokens.read().unwrap().contains(jti)
    }
}

/// Extract bearer token from Authorization header.
fn extract_bearer_token(headers: &axum::http::HeaderMap) -> Option<String> {
    let auth = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    auth.strip_prefix("Bearer ")
        .map(|stripped| stripped.to_string())
}

/// Auth middleware: requires a valid JWT on protected routes.
pub async fn auth_middleware(
    State(auth): State<Arc<AuthState>>,
    mut request: Request,
    next: Next,
) -> Result<impl IntoResponse, StatusCode> {
    let token = match extract_bearer_token(request.headers()) {
        Some(t) => t,
        None => return Err(StatusCode::UNAUTHORIZED),
    };

    let claims = match auth.verify_token(&token) {
        Ok(c) => c,
        Err(_) => return Err(StatusCode::UNAUTHORIZED),
    };

    // Check expiration
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as usize)
        .unwrap_or(0);
    if claims.exp < now {
        return Err(StatusCode::UNAUTHORIZED);
    }

    // Inject user into request extensions for downstream handlers
    request.extensions_mut().insert(CurrentUser {
        user_id: claims.sub,
        username: claims.username,
        role: claims.role,
        tenant_id: claims.tenant_id,
    });

    Ok(next.run(request).await)
}

/// Extract current user from request extensions.
pub fn current_user(request: &Request) -> Option<CurrentUser> {
    request.extensions().get::<CurrentUser>().cloned()
}

/// POST /api/v1/auth/login
async fn login(
    State(auth): State<Arc<AuthState>>,
    Json(payload): Json<LoginRequest>,
) -> Result<impl IntoResponse, StatusCode> {
    // Validate credentials against the configured user store.
    // Passwords are verified using bcrypt hashes stored in the database.
    // For now, accept a single admin user from env `DETONAI_ADMIN_USER` and
    // `DETONAI_ADMIN_PASSWORD_HASH` (bcrypt hash). No default credentials.
    let expected_user =
        std::env::var("DETONAI_ADMIN_USER").expect("DETONAI_ADMIN_USER must be set");
    let expected_hash = std::env::var("DETONAI_ADMIN_PASSWORD_HASH")
        .expect("DETONAI_ADMIN_PASSWORD_HASH must be set");

    if payload.username != expected_user {
        return Err(StatusCode::UNAUTHORIZED);
    }

    if !bcrypt::verify(&payload.password, &expected_hash).unwrap_or(false) {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let token = auth
        .create_token("user-1", &payload.username, "admin", "tenant-1")
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((
        StatusCode::OK,
        Json(LoginResponse {
            token,
            token_type: "Bearer".to_string(),
            expires_in: 3600,
        }),
    ))
}

/// POST /api/v1/auth/logout
async fn logout(
    State(auth): State<Arc<AuthState>>,
    request: Request,
) -> Result<impl IntoResponse, StatusCode> {
    // Revoke the token by extracting its JTI claim
    let token = match extract_bearer_token(request.headers()) {
        Some(t) => t,
        None => return Err(StatusCode::UNAUTHORIZED),
    };
    match auth.verify_token(&token) {
        Ok(claims) => {
            if let Some(jti) = claims.jti {
                auth.revoke_token(&jti);
            }
        }
        Err(_) => return Err(StatusCode::UNAUTHORIZED),
    }

    Ok((
        StatusCode::OK,
        Json(serde_json::json!({ "status": "logged out" })),
    ))
}

/// GET /api/v1/auth/me
async fn me(
    State(_auth): State<Arc<AuthState>>,
    request: Request,
) -> Result<impl IntoResponse, StatusCode> {
    let user = current_user(&request).ok_or(StatusCode::UNAUTHORIZED)?;
    Ok((
        StatusCode::OK,
        Json(serde_json::json!({
            "user_id": user.user_id,
            "username": user.username,
            "role": user.role,
            "tenant_id": user.tenant_id,
        })),
    ))
}

/// Public auth routes (no auth required): login — this is how you obtain a token.
pub fn routes(auth: Arc<AuthState>) -> Router {
    Router::new()
        .route("/api/v1/auth/login", axum::routing::post(login))
        .with_state(auth)
}

/// Protected auth routes (require a valid JWT): logout and /me.
pub fn protected_routes(auth: Arc<AuthState>) -> Router {
    Router::new()
        .route("/api/v1/auth/logout", axum::routing::post(logout))
        .route("/api/v1/auth/me", get(me))
        .with_state(auth)
}
