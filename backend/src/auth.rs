use crate::error::{AppError, AppResult};
use crate::AppState;
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use async_trait::async_trait;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use chrono::{DateTime, Utc};
use rand::RngCore;
use serde::Serialize;
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Row};
use std::collections::HashSet;
use uuid::Uuid;

pub const DEFAULT_OUTLET_ID: &str = "00000000-0000-0000-0000-000000000001";

#[derive(Clone, Debug, Serialize)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub outlet_id: Uuid,
    pub username: String,
    pub full_name: String,
    pub roles: Vec<String>,
    pub permissions: HashSet<String>,
    pub session_id: Uuid,
}

impl AuthUser {
    pub fn has_permission(&self, code: &str) -> bool {
        self.permissions.contains(code)
    }

    pub fn require_permission(&self, code: &str) -> AppResult<()> {
        if self.has_permission(code) {
            Ok(())
        } else {
            Err(AppError::forbidden(format!("Akses ditolak: butuh izin '{code}'")))
        }
    }

    pub fn require_any_permission(&self, codes: &[&str]) -> AppResult<()> {
        if codes.iter().any(|c| self.permissions.contains(*c)) {
            Ok(())
        } else {
            Err(AppError::forbidden(format!(
                "Akses ditolak: butuh salah satu izin {:?}",
                codes
            )))
        }
    }
}

pub fn hash_password(password: &str) -> AppResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(format!("Gagal hash password: {e}")))
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

pub fn generate_session_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub fn hash_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}

pub async fn load_auth_user_by_token(pool: &PgPool, raw_token: &str) -> AppResult<AuthUser> {
    let token_hash = hash_token(raw_token);
    let row = sqlx::query(
        r#"
        SELECT s.id AS session_id, s.expires_at, s.revoked_at,
               u.id AS user_id, u.outlet_id, u.username, u.full_name, u.is_active
        FROM sessions s
        JOIN users u ON u.id = s.user_id
        WHERE s.token_hash = $1
        "#,
    )
    .bind(&token_hash)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::unauthorized("Sesi tidak ditemukan atau sudah berakhir"))?;

    let revoked_at: Option<DateTime<Utc>> = row.get("revoked_at");
    let expires_at: DateTime<Utc> = row.get("expires_at");
    let is_active: bool = row.get("is_active");

    if revoked_at.is_some() || expires_at < Utc::now() {
        return Err(AppError::unauthorized("Sesi telah kedaluwarsa"));
    }
    if !is_active {
        return Err(AppError::unauthorized("Akun pengguna dinonaktifkan"));
    }

    let user_id: Uuid = row.get("user_id");
    let outlet_id: Uuid = row.get("outlet_id");
    let username: String = row.get("username");
    let full_name: String = row.get("full_name");
    let session_id: Uuid = row.get("session_id");

    let roles: Vec<String> = sqlx::query_scalar(
        r#"
        SELECT r.code
        FROM user_roles ur
        JOIN roles r ON r.id = ur.role_id
        WHERE ur.user_id = $1
        ORDER BY r.code
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    let perms: Vec<String> = sqlx::query_scalar(
        r#"
        SELECT DISTINCT p.code
        FROM user_roles ur
        JOIN role_permissions rp ON rp.role_id = ur.role_id
        JOIN permissions p ON p.id = rp.permission_id
        WHERE ur.user_id = $1
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    // Update last_seen asynchronously (best-effort)
    let _ = sqlx::query("UPDATE sessions SET last_seen_at = NOW() WHERE id = $1")
        .bind(session_id)
        .execute(pool)
        .await;

    Ok(AuthUser {
        user_id,
        outlet_id,
        username,
        full_name,
        roles,
        permissions: perms.into_iter().collect(),
        session_id,
    })
}

pub fn extract_cookie_token(headers: &axum::http::HeaderMap, cookie_name: &str) -> Option<String> {
    let raw = headers.get(axum::http::header::COOKIE)?.to_str().ok()?;
    for part in raw.split(';') {
        let trimmed = part.trim();
        if let Some((k, v)) = trimmed.split_once('=') {
            if k.trim() == cookie_name && !v.trim().is_empty() {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

pub fn extract_bearer_token(parts: &Parts) -> Option<String> {
    if let Some(auth_header) = parts.headers.get(axum::http::header::AUTHORIZATION) {
        if let Ok(s) = auth_header.to_str() {
            if let Some(token) = s.strip_prefix("Bearer ").or_else(|| s.strip_prefix("bearer ")) {
                let t = token.trim();
                if !t.is_empty() {
                    return Some(t.to_string());
                }
            }
        }
    }
    None
}

#[async_trait]
impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let token = extract_bearer_token(parts)
            .ok_or_else(|| AppError::unauthorized("Token autentikasi tidak ditemukan"))?;
        load_auth_user_by_token(&state.pool, &token).await
    }
}
