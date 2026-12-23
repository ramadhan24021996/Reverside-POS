use crate::auth::{
    extract_bearer_token, generate_session_token, hash_token, verify_password, AuthUser,
};
use crate::error::{AppError, AppResult};
use crate::services::audit::write_audit;
use crate::AppState;
use axum::{
    extract::State,
    http::{header, request::Parts, HeaderMap, HeaderValue},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::Row;
use uuid::Uuid;

pub const SSE_COOKIE_NAME: &str = "pos_sse_session";

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/login", post(login))
        .route("/logout", post(logout))
        .route("/me", get(me))
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub expires_at: String,
    pub user: UserInfo,
}

#[derive(Serialize)]
pub struct UserInfo {
    pub id: Uuid,
    pub outlet_id: Uuid,
    pub username: String,
    pub full_name: String,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
}

pub(crate) fn client_ip_from_headers(headers: &HeaderMap) -> String {
    if let Some(val) = headers.get("x-real-ip").and_then(|v| v.to_str().ok()) {
        let s = val.trim();
        if !s.is_empty() {
            return s.to_string();
        }
    }
    if let Some(val) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
        if let Some(first) = val.split(',').next() {
            let s = first.trim();
            if !s.is_empty() {
                return s.to_string();
            }
        }
    }
    "unknown".to_string()
}

fn build_sse_cookie(token: &str, max_age_secs: i64, secure: bool) -> String {
    let sec = if secure { "; Secure" } else { "" };
    format!(
        "{SSE_COOKIE_NAME}={token}; HttpOnly; SameSite=Lax; Path=/api/v1/events; Max-Age={max_age_secs}{sec}"
    )
}

async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<LoginRequest>,
) -> AppResult<Response> {
    let username = req.username.trim();
    if username.is_empty() || req.password.is_empty() {
        return Err(AppError::bad_request("Username dan password wajib diisi"));
    }

    // FINDING-001: Sliding-window rate limit keyed by client IP + username
    let client_ip = client_ip_from_headers(&headers);
    let rate_key = format!("login:{client_ip}:{}", username.to_lowercase());
    if let Err(retry_after) = state.login_limiter.check(&rate_key) {
        let _ = write_audit(
            &state.pool,
            None,
            None,
            Some(username),
            "auth.rate_limited",
            "SESSION",
            None,
            "DENIED",
            Some("Terlalu banyak percobaan login"),
            Some(serde_json::json!({ "client_ip": client_ip, "retry_after_secs": retry_after })),
        )
        .await;
        return Err(AppError::too_many_requests(
            format!("Terlalu banyak percobaan login. Coba lagi dalam {retry_after} detik."),
            retry_after,
        ));
    }

    let row = sqlx::query(
        "SELECT id, outlet_id, username, full_name, password_hash, is_active FROM users WHERE username = $1",
    )
    .bind(username)
    .fetch_optional(&state.pool)
    .await?;

    let Some(u) = row else {
        let _ = write_audit(
            &state.pool,
            None,
            None,
            Some(username),
            "auth.login",
            "SESSION",
            None,
            "FAILED",
            Some("Username tidak ditemukan"),
            Some(serde_json::json!({ "client_ip": client_ip })),
        )
        .await;
        return Err(AppError::unauthorized("Username atau password salah"));
    };

    let user_id: Uuid = u.get("id");
    let outlet_id: Uuid = u.get("outlet_id");
    let full_name: String = u.get("full_name");
    let password_hash: String = u.get("password_hash");
    let is_active: bool = u.get("is_active");

    if !is_active {
        let _ = write_audit(
            &state.pool,
            Some(outlet_id),
            Some(user_id),
            Some(username),
            "auth.login",
            "SESSION",
            None,
            "DENIED",
            Some("Akun dinonaktifkan"),
            None,
        )
        .await;
        return Err(AppError::unauthorized("Akun pengguna telah dinonaktifkan"));
    }

    if !verify_password(&req.password, &password_hash) {
        let _ = write_audit(
            &state.pool,
            Some(outlet_id),
            Some(user_id),
            Some(username),
            "auth.login",
            "SESSION",
            None,
            "FAILED",
            Some("Password salah"),
            Some(serde_json::json!({ "client_ip": client_ip })),
        )
        .await;
        return Err(AppError::unauthorized("Username atau password salah"));
    }

    let raw_token = generate_session_token();
    let token_hash = hash_token(&raw_token);
    let expires_at = Utc::now() + Duration::hours(state.config.session_ttl_hours);

    sqlx::query(
        "INSERT INTO sessions (user_id, token_hash, expires_at, ip_address) VALUES ($1, $2, $3, $4)",
    )
    .bind(user_id)
    .bind(&token_hash)
    .bind(expires_at)
    .bind(&client_ip)
    .execute(&state.pool)
    .await?;

    sqlx::query("UPDATE users SET last_login_at = NOW(), updated_at = NOW() WHERE id = $1")
        .bind(user_id)
        .execute(&state.pool)
        .await?;

    let roles: Vec<String> = sqlx::query_scalar(
        "SELECT r.code FROM user_roles ur JOIN roles r ON r.id = ur.role_id WHERE ur.user_id = $1 ORDER BY r.code",
    )
    .bind(user_id)
    .fetch_all(&state.pool)
    .await?;

    let mut permissions: Vec<String> = sqlx::query_scalar(
        r#"
        SELECT DISTINCT p.code
        FROM user_roles ur
        JOIN role_permissions rp ON rp.role_id = ur.role_id
        JOIN permissions p ON p.id = rp.permission_id
        WHERE ur.user_id = $1
        ORDER BY p.code
        "#,
    )
    .bind(user_id)
    .fetch_all(&state.pool)
    .await?;
    permissions.sort();

    let _ = write_audit(
        &state.pool,
        Some(outlet_id),
        Some(user_id),
        Some(username),
        "auth.login",
        "SESSION",
        None,
        "SUCCESS",
        None,
        None,
    )
    .await;

    let body = LoginResponse {
        token: raw_token.clone(),
        expires_at: expires_at.to_rfc3339(),
        user: UserInfo {
            id: user_id,
            outlet_id,
            username: username.to_string(),
            full_name,
            roles,
            permissions,
        },
    };

    let mut resp = Json(body).into_response();
    let max_age = state.config.session_ttl_hours * 3600;
    let cookie = build_sse_cookie(&raw_token, max_age, state.config.cookie_secure);
    if let Ok(val) = HeaderValue::from_str(&cookie) {
        resp.headers_mut().insert(header::SET_COOKIE, val);
    }
    Ok(resp)
}

async fn logout(
    State(state): State<AppState>,
    auth: AuthUser,
    req: axum::http::Request<axum::body::Body>,
) -> AppResult<Response> {
    let (parts, _) = req.into_parts();
    revoke_session_from_parts(&state, &parts, &auth).await?;
    let mut resp = Json(serde_json::json!({ "ok": true })).into_response();
    let clear_cookie = build_sse_cookie("", 0, state.config.cookie_secure);
    if let Ok(val) = HeaderValue::from_str(&clear_cookie) {
        resp.headers_mut().insert(header::SET_COOKIE, val);
    }
    Ok(resp)
}

async fn revoke_session_from_parts(state: &AppState, parts: &Parts, auth: &AuthUser) -> AppResult<()> {
    if let Some(tok) = extract_bearer_token(parts) {
        let th = hash_token(&tok);
        sqlx::query("UPDATE sessions SET revoked_at = NOW() WHERE token_hash = $1")
            .bind(th)
            .execute(&state.pool)
            .await?;
    } else {
        sqlx::query("UPDATE sessions SET revoked_at = NOW() WHERE id = $1")
            .bind(auth.session_id)
            .execute(&state.pool)
            .await?;
    }
    write_audit(
        &state.pool,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "auth.logout",
        "SESSION",
        Some(&auth.session_id.to_string()),
        "SUCCESS",
        None,
        None,
    )
    .await?;
    Ok(())
}

async fn me(auth: AuthUser) -> AppResult<Json<UserInfo>> {
    let mut permissions: Vec<String> = auth.permissions.into_iter().collect();
    permissions.sort();
    Ok(Json(UserInfo {
        id: auth.user_id,
        outlet_id: auth.outlet_id,
        username: auth.username,
        full_name: auth.full_name,
        roles: auth.roles,
        permissions,
    }))
}
