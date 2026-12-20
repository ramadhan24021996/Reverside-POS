use crate::auth::{
    extract_bearer_token, generate_session_token, hash_token, verify_password, AuthUser,
};
use crate::error::{AppError, AppResult};
use crate::services::audit::write_audit;
use crate::AppState;
use axum::{extract::State, http::request::Parts, routing::{get, post}, Json, Router};
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::Row;
use uuid::Uuid;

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

async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> AppResult<Json<LoginResponse>> {
    let username = req.username.trim();
    if username.is_empty() || req.password.is_empty() {
        return Err(AppError::bad_request("Username dan password wajib diisi"));
    }

    let row = sqlx::query(
        "SELECT id, outlet_id, username, full_name, password_hash, is_active FROM users WHERE username = $1",
    )
    .bind(username)
    .fetch_optional(&state.pool)
    .await?;

    let Some(u) = row else {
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
            None,
        )
        .await;
        return Err(AppError::unauthorized("Username atau password salah"));
    }

    let raw_token = generate_session_token();
    let token_hash = hash_token(&raw_token);
    let expires_at = Utc::now() + Duration::hours(state.config.session_ttl_hours);

    sqlx::query(
        "INSERT INTO sessions (user_id, token_hash, expires_at) VALUES ($1, $2, $3)",
    )
    .bind(user_id)
    .bind(&token_hash)
    .bind(expires_at)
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

    Ok(Json(LoginResponse {
        token: raw_token,
        expires_at: expires_at.to_rfc3339(),
        user: UserInfo {
            id: user_id,
            outlet_id,
            username: username.to_string(),
            full_name,
            roles,
            permissions,
        },
    }))
}

async fn logout(
    State(state): State<AppState>,
    auth: AuthUser,
    req: axum::http::Request<axum::body::Body>,
) -> AppResult<Json<serde_json::Value>> {
    let (parts, _) = req.into_parts();
    revoke_session_from_parts(&state, &parts, &auth).await?;
    Ok(Json(serde_json::json!({ "ok": true })))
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
