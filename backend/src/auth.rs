//! Authentication and server-side role authorization.
use axum::{
    Router,
    extract::{ConnectInfo, Request, State},
    http::{StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Json},
    routing::post,
};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    net::SocketAddr,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Admin,
    Analyst,
    Viewer,
}
#[derive(Clone, Debug, Deserialize)]
pub struct UserRecord {
    pub id: String,
    pub username: String,
    pub password_hash: String,
    pub role: Role,
    pub tenant_id: String,
}
pub struct AuthState {
    pub encoding_key: EncodingKey,
    pub decoding_key: DecodingKey,
    users: HashMap<String, UserRecord>,
    revoked_tokens: Mutex<HashSet<String>>,
    revocation_file: PathBuf,
    login_attempts: Mutex<HashMap<String, Vec<u64>>>,
    api_attempts: Mutex<HashMap<String, Vec<u64>>>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub username: String,
    pub role: Role,
    pub tenant_id: String,
    pub exp: usize,
    pub iat: usize,
    pub jti: String,
}
#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}
#[derive(Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub token_type: String,
    pub expires_in: u64,
}
#[derive(Clone, Debug)]
pub struct CurrentUser {
    pub user_id: String,
    pub username: String,
    pub role: Role,
    pub tenant_id: String,
}

impl AuthState {
    pub fn new(secret: &str) -> anyhow::Result<Self> {
        let revocation_file = std::env::var_os("DETONAI_REVOKED_TOKENS_FILE")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("data/revoked-tokens.json"));
        Self::with_revocation_file(secret, revocation_file)
    }

    fn with_revocation_file(secret: &str, revocation_file: PathBuf) -> anyhow::Result<Self> {
        anyhow::ensure!(
            secret.len() >= 32,
            "DETONAI_JWT_SECRET must be at least 32 bytes"
        );
        let configured: Vec<UserRecord> = std::env::var("DETONAI_USERS_JSON")
            .ok()
            .map(|v| serde_json::from_str(&v))
            .transpose()?
            .unwrap_or_default();
        let mut users: HashMap<String, UserRecord> = configured
            .into_iter()
            .map(|u| (u.username.clone(), u))
            .collect();
        if let (Ok(username), Ok(password_hash)) = (
            std::env::var("DETONAI_ADMIN_USER"),
            std::env::var("DETONAI_ADMIN_PASSWORD_HASH"),
        ) {
            users.entry(username.clone()).or_insert(UserRecord {
                id: format!("user:{username}"),
                username,
                password_hash,
                role: Role::Admin,
                tenant_id: "default".into(),
            });
        }
        let revoked = match std::fs::read(&revocation_file) {
            Ok(b) => serde_json::from_slice(&b)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => HashSet::new(),
            Err(e) => return Err(e.into()),
        };
        Ok(Self {
            encoding_key: EncodingKey::from_secret(secret.as_bytes()),
            decoding_key: DecodingKey::from_secret(secret.as_bytes()),
            users,
            revoked_tokens: Mutex::new(revoked),
            revocation_file,
            login_attempts: Mutex::new(HashMap::new()),
            api_attempts: Mutex::new(HashMap::new()),
        })
    }
    pub fn create_token(&self, user: &UserRecord) -> anyhow::Result<String> {
        let now = unix_time()? as usize;
        Ok(encode(
            &Header::new(Algorithm::HS256),
            &Claims {
                sub: user.id.clone(),
                username: user.username.clone(),
                role: user.role,
                tenant_id: user.tenant_id.clone(),
                exp: now + 3600,
                iat: now,
                jti: uuid::Uuid::new_v4().to_string(),
            },
            &self.encoding_key,
        )?)
    }
    pub fn verify_token(&self, token: &str) -> anyhow::Result<Claims> {
        let c = decode::<Claims>(
            token,
            &self.decoding_key,
            &Validation::new(Algorithm::HS256),
        )?
        .claims;
        if self
            .revoked_tokens
            .lock()
            .map_err(|_| anyhow::anyhow!("revocation lock poisoned"))?
            .contains(&c.jti)
        {
            anyhow::bail!("revoked token")
        }
        let u = self
            .users
            .get(&c.username)
            .ok_or_else(|| anyhow::anyhow!("unknown user"))?;
        anyhow::ensure!(
            c.sub == u.id && c.role == u.role && c.tenant_id == u.tenant_id,
            "claims do not match user store"
        );
        Ok(c)
    }
    pub fn revoke_token(&self, jti: &str) -> anyhow::Result<()> {
        let mut set = self
            .revoked_tokens
            .lock()
            .map_err(|_| anyhow::anyhow!("revocation lock poisoned"))?;
        set.insert(jti.into());
        if let Some(p) = self.revocation_file.parent() {
            std::fs::create_dir_all(p)?;
        }
        let tmp = self.revocation_file.with_extension("tmp");
        std::fs::write(&tmp, serde_json::to_vec(&*set)?)?;
        std::fs::rename(tmp, &self.revocation_file)?;
        Ok(())
    }
    fn authenticate(&self, name: &str, password: &str) -> Option<&UserRecord> {
        let u = self.users.get(name)?;
        bcrypt::verify(password, &u.password_hash)
            .ok()
            .filter(|v| *v)
            .map(|_| u)
    }
    fn login_allowed(&self, ip: &str) -> bool {
        let now = unix_time().unwrap_or_default();
        let Ok(mut attempts) = self.login_attempts.lock() else {
            return false;
        };
        let list = attempts.entry(ip.into()).or_default();
        list.retain(|t| now.saturating_sub(*t) < 60);
        if list.len() >= 10 {
            return false;
        }
        list.push(now);
        true
    }

    fn api_request_allowed(&self, ip: &str) -> bool {
        let now = unix_time().unwrap_or_default();
        let Ok(mut attempts) = self.api_attempts.lock() else {
            return false;
        };
        let recent = attempts.entry(ip.to_owned()).or_default();
        recent.retain(|time| now.saturating_sub(*time) < 60);
        if recent.len() >= 120 {
            return false;
        }
        recent.push(now);
        if attempts.len() > 4096 {
            attempts.retain(|_, requests| !requests.is_empty());
        }
        true
    }
    #[cfg(test)]
    pub(crate) fn add_test_user(&mut self, user: UserRecord) {
        self.users.insert(user.username.clone(), user);
    }
    #[cfg(test)]
    pub(crate) fn test_user(&self, username: &str) -> Option<&UserRecord> {
        self.users.get(username)
    }
    #[cfg(test)]
    pub(crate) fn set_test_revocation_path(&mut self, path: PathBuf) {
        self.revocation_file = path;
    }
}
fn unix_time() -> anyhow::Result<u64> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}
fn bearer(h: &axum::http::HeaderMap) -> Option<&str> {
    h.get(header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
}
pub async fn auth_middleware(
    State(auth): State<Arc<AuthState>>,
    mut request: Request,
    next: Next,
) -> Result<impl IntoResponse, StatusCode> {
    let ip = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ConnectInfo(addr)| addr.ip().to_string())
        .unwrap_or_else(|| "unknown".to_owned());
    if !auth.api_request_allowed(&ip) {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }
    let c = auth
        .verify_token(bearer(request.headers()).ok_or(StatusCode::UNAUTHORIZED)?)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    request.extensions_mut().insert(CurrentUser {
        user_id: c.sub,
        username: c.username,
        role: c.role,
        tenant_id: c.tenant_id,
    });
    Ok(next.run(request).await)
}
pub async fn admin_middleware(
    request: Request,
    next: Next,
) -> Result<impl IntoResponse, StatusCode> {
    authorize(request, next, &[Role::Admin]).await
}
pub async fn analyst_middleware(
    request: Request,
    next: Next,
) -> Result<impl IntoResponse, StatusCode> {
    authorize(request, next, &[Role::Admin, Role::Analyst]).await
}
async fn authorize(
    request: Request,
    next: Next,
    roles: &[Role],
) -> Result<impl IntoResponse, StatusCode> {
    if !request
        .extensions()
        .get::<CurrentUser>()
        .is_some_and(|u| roles.contains(&u.role))
    {
        return Err(StatusCode::FORBIDDEN);
    }
    Ok(next.run(request).await)
}
pub fn current_user(r: &Request) -> Option<CurrentUser> {
    r.extensions().get::<CurrentUser>().cloned()
}
async fn login(
    State(auth): State<Arc<AuthState>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(p): Json<LoginRequest>,
) -> Result<impl IntoResponse, StatusCode> {
    if !auth.login_allowed(&addr.ip().to_string()) {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }
    let u = auth
        .authenticate(&p.username, &p.password)
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let token = auth
        .create_token(u)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok((
        StatusCode::OK,
        Json(LoginResponse {
            token,
            token_type: "Bearer".into(),
            expires_in: 3600,
        }),
    ))
}
async fn logout(
    State(auth): State<Arc<AuthState>>,
    r: Request,
) -> Result<impl IntoResponse, StatusCode> {
    let c = auth
        .verify_token(bearer(r.headers()).ok_or(StatusCode::UNAUTHORIZED)?)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;
    auth.revoke_token(&c.jti)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok((
        StatusCode::OK,
        Json(serde_json::json!({"status":"logged out"})),
    ))
}
async fn me(r: Request) -> Result<impl IntoResponse, StatusCode> {
    let u = current_user(&r).ok_or(StatusCode::UNAUTHORIZED)?;
    Ok((
        StatusCode::OK,
        Json(
            serde_json::json!({"user_id":u.user_id,"username":u.username,"role":u.role,"tenant_id":u.tenant_id}),
        ),
    ))
}
pub fn public_routes() -> Router<Arc<AuthState>> {
    Router::new().route("/api/v1/auth/login", post(login))
}
pub fn authenticated_routes() -> Router<Arc<AuthState>> {
    Router::new()
        .route("/api/v1/auth/logout", post(logout))
        .route("/api/v1/auth/me", axum::routing::get(me))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> AuthState {
        let mut s = AuthState::new("01234567890123456789012345678901").unwrap();
        s.revocation_file =
            std::env::temp_dir().join(format!("detonai-revoked-{}.json", uuid::Uuid::new_v4()));
        s.add_test_user(UserRecord {
            id: "u1".into(),
            username: "tester".into(),
            password_hash: bcrypt::hash("test-password", 4).unwrap(),
            role: Role::Analyst,
            tenant_id: "t1".into(),
        });
        s
    }
    #[test]
    fn rejects_expired_malformed_invalid_and_revoked_tokens_and_persists_revocation() {
        let s = state();
        let u = s.users.get("tester").unwrap();
        let claim = |exp, jti: &str| Claims {
            sub: u.id.clone(),
            username: u.username.clone(),
            role: u.role,
            tenant_id: u.tenant_id.clone(),
            exp,
            iat: 1,
            jti: jti.into(),
        };
        let expired = encode(
            &Header::new(Algorithm::HS256),
            &claim(1, "old"),
            &s.encoding_key,
        )
        .unwrap();
        assert!(s.verify_token(&expired).is_err());
        assert!(s.verify_token("malformed").is_err());
        let other = EncodingKey::from_secret(b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
        let bad = encode(
            &Header::new(Algorithm::HS256),
            &claim(usize::MAX, "bad"),
            &other,
        )
        .unwrap();
        assert!(s.verify_token(&bad).is_err());
        let token = s.create_token(u).unwrap();
        let jti = s.verify_token(&token).unwrap().jti;
        s.revoke_token(&jti).unwrap();
        assert!(s.verify_token(&token).is_err());
        let mut restarted = AuthState::with_revocation_file(
            "01234567890123456789012345678901",
            s.revocation_file.clone(),
        )
        .unwrap();
        restarted.add_test_user(u.clone());
        assert!(restarted.verify_token(&token).is_err());
        let _ = std::fs::remove_file(&s.revocation_file);
    }
}
