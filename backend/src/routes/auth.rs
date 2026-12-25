use crate::auth::{
    extract_bearer_token, generate_session_token, hash_password, hash_token, verify_password,
    AuthUser, DEFAULT_OUTLET_ID,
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
const SETUP_ADVISORY_LOCK_ID: i64 = 727_001_996;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/login", post(login))
        .route("/logout", post(logout))
        .route("/me", get(me))
        .route("/setup-status", get(setup_status))
        .route("/setup", post(initial_setup))
}

#[derive(Serialize)]
pub struct SetupStatusResponse {
    pub needs_setup: bool,
}

#[derive(Deserialize)]
pub struct SetupRequest {
    pub outlet_name: String,
    pub outlet_address: Option<String>,
    pub outlet_phone: Option<String>,
    pub username: String,
    pub full_name: String,
    pub email: Option<String>,
    pub password: String,
    pub password_confirm: Option<String>,
}

struct NormalizedSetupRequest {
    outlet_name: String,
    outlet_address: Option<String>,
    outlet_phone: Option<String>,
    username: String,
    full_name: String,
    email: Option<String>,
    password: String,
}

fn validate_setup_request(req: &SetupRequest) -> AppResult<NormalizedSetupRequest> {
    let outlet_name = req.outlet_name.trim();
    if outlet_name.is_empty() || outlet_name.len() > 150 {
        return Err(AppError::bad_request(
            "Nama outlet wajib diisi (maksimal 150 karakter)",
        ));
    }

    let outlet_address = req
        .outlet_address
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    if outlet_address.as_ref().is_some_and(|s| s.len() > 500) {
        return Err(AppError::bad_request(
            "Alamat outlet maksimal 500 karakter",
        ));
    }

    let outlet_phone = req
        .outlet_phone
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    if outlet_phone.as_ref().is_some_and(|s| s.len() > 40) {
        return Err(AppError::bad_request("Nomor telepon maksimal 40 karakter"));
    }

    let username = req.username.trim();
    if username.len() < 3 || username.len() > 64 {
        return Err(AppError::bad_request(
            "Username harus antara 3 hingga 64 karakter",
        ));
    }
    if !username
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        return Err(AppError::bad_request(
            "Username hanya boleh berisi huruf, angka, titik, garis bawah, atau strip",
        ));
    }

    let full_name = req.full_name.trim();
    if full_name.is_empty() || full_name.len() > 150 {
        return Err(AppError::bad_request(
            "Nama lengkap wajib diisi (maksimal 150 karakter)",
        ));
    }

    let email = req
        .email
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    if let Some(ref em) = email {
        if em.len() > 150 || !em.contains('@') || !em.contains('.') {
            return Err(AppError::bad_request("Format email tidak valid"));
        }
    }

    if req.password.len() < 8 {
        return Err(AppError::bad_request("Password minimal 8 karakter"));
    }
    if let Some(ref confirm) = req.password_confirm {
        if confirm != &req.password {
            return Err(AppError::bad_request(
                "Konfirmasi password tidak cocok dengan password",
            ));
        }
    }

    Ok(NormalizedSetupRequest {
        outlet_name: outlet_name.to_string(),
        outlet_address,
        outlet_phone,
        username: username.to_string(),
        full_name: full_name.to_string(),
        email,
        password: req.password.clone(),
    })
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

async fn issue_session_response(
    state: &AppState,
    user_id: Uuid,
    outlet_id: Uuid,
    username: &str,
    full_name: String,
    client_ip: &str,
) -> AppResult<Response> {
    let raw_token = generate_session_token();
    let token_hash = hash_token(&raw_token);
    let expires_at = Utc::now() + Duration::hours(state.config.session_ttl_hours);

    sqlx::query(
        "INSERT INTO sessions (user_id, token_hash, expires_at, ip_address) VALUES ($1, $2, $3, $4)",
    )
    .bind(user_id)
    .bind(&token_hash)
    .bind(expires_at)
    .bind(client_ip)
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

async fn setup_status(State(state): State<AppState>) -> AppResult<Json<SetupStatusResponse>> {
    let has_user: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM users)")
        .fetch_one(&state.pool)
        .await?;
    Ok(Json(SetupStatusResponse {
        needs_setup: !has_user,
    }))
}

async fn initial_setup(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<SetupRequest>,
) -> AppResult<Response> {
    let client_ip = client_ip_from_headers(&headers);
    let rate_key = format!("setup:{client_ip}");
    if let Err(retry_after) = state.login_limiter.check(&rate_key) {
        return Err(AppError::too_many_requests(
            format!("Terlalu banyak percobaan setup. Coba lagi dalam {retry_after} detik."),
            retry_after,
        ));
    }

    let valid = validate_setup_request(&req)?;
    let pw_hash = hash_password(&valid.password)?;

    let mut tx = state.pool.begin().await?;
    // Prevent concurrent first-run setup requests from racing to create multiple admins.
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(SETUP_ADVISORY_LOCK_ID)
        .execute(&mut *tx)
        .await?;

    let has_user: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM users)")
        .fetch_one(&mut *tx)
        .await?;
    if has_user {
        return Err(AppError::conflict(
            "Setup awal sudah selesai. Silakan login menggunakan akun yang ada.",
        ));
    }

    let existing_outlet: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM outlets WHERE code = 'MAIN' ORDER BY created_at LIMIT 1",
    )
    .fetch_optional(&mut *tx)
    .await?;

    let outlet_id = if let Some(id) = existing_outlet {
        sqlx::query(
            "UPDATE outlets SET name = $1, address = $2, phone = $3, updated_at = NOW() WHERE id = $4",
        )
        .bind(&valid.outlet_name)
        .bind(valid.outlet_address.as_deref())
        .bind(valid.outlet_phone.as_deref())
        .bind(id)
        .execute(&mut *tx)
        .await?;
        id
    } else {
        let fallback_outlet: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM outlets ORDER BY created_at LIMIT 1")
                .fetch_optional(&mut *tx)
                .await?;
        if let Some(id) = fallback_outlet {
            sqlx::query(
                "UPDATE outlets SET name = $1, address = $2, phone = $3, updated_at = NOW() WHERE id = $4",
            )
            .bind(&valid.outlet_name)
            .bind(valid.outlet_address.as_deref())
            .bind(valid.outlet_phone.as_deref())
            .bind(id)
            .execute(&mut *tx)
            .await?;
            id
        } else {
            let id = Uuid::parse_str(DEFAULT_OUTLET_ID)
                .map_err(|e| AppError::Internal(format!("Invalid DEFAULT_OUTLET_ID: {e}")))?;
            sqlx::query(
                "INSERT INTO outlets (id, code, name, address, phone) VALUES ($1, 'MAIN', $2, $3, $4)",
            )
            .bind(id)
            .bind(&valid.outlet_name)
            .bind(valid.outlet_address.as_deref())
            .bind(valid.outlet_phone.as_deref())
            .execute(&mut *tx)
            .await?;
            sqlx::query(
                "INSERT INTO outlet_settings (outlet_id) VALUES ($1) ON CONFLICT (outlet_id) DO NOTHING",
            )
            .bind(id)
            .execute(&mut *tx)
            .await?;
            id
        }
    };

    let super_admin_role_id: Uuid =
        sqlx::query_scalar("SELECT id FROM roles WHERE code = 'SUPER_ADMIN'")
            .fetch_optional(&mut *tx)
            .await?
            .ok_or_else(|| {
                AppError::Internal(
                    "Role SUPER_ADMIN tidak ditemukan. Pastikan migrasi database telah dijalankan."
                        .to_string(),
                )
            })?;

    let user_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO users (outlet_id, username, email, full_name, password_hash, is_active)
        VALUES ($1, $2, $3, $4, $5, TRUE)
        RETURNING id
        "#,
    )
    .bind(outlet_id)
    .bind(&valid.username)
    .bind(valid.email.as_deref())
    .bind(&valid.full_name)
    .bind(&pw_hash)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| AppError::conflict(format!("Gagal membuat akun admin awal: {e}")))?;

    sqlx::query("INSERT INTO user_roles (user_id, role_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        .bind(user_id)
        .bind(super_admin_role_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    let _ = write_audit(
        &state.pool,
        Some(outlet_id),
        Some(user_id),
        Some(&valid.username),
        "auth.initial_setup",
        "USER",
        Some(&user_id.to_string()),
        "SUCCESS",
        Some("Setup awal outlet dan akun SUPER_ADMIN pertama"),
        Some(serde_json::json!({
            "outlet_name": valid.outlet_name,
            "client_ip": client_ip,
        })),
    )
    .await;

    issue_session_response(
        &state,
        user_id,
        outlet_id,
        &valid.username,
        valid.full_name,
        &client_ip,
    )
    .await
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

    issue_session_response(&state, user_id, outlet_id, username, full_name, &client_ip).await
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

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_req() -> SetupRequest {
        SetupRequest {
            outlet_name: "Reverside Cafe".to_string(),
            outlet_address: Some("Jl. Merdeka No. 1".to_string()),
            outlet_phone: Some("081234567890".to_string()),
            username: "owner_pos".to_string(),
            full_name: "Budi Pemilik".to_string(),
            email: Some("owner@reverside.id".to_string()),
            password: "StrongPassword123".to_string(),
            password_confirm: Some("StrongPassword123".to_string()),
        }
    }

    #[test]
    fn test_validate_setup_request_accepts_valid_payload() {
        let req = valid_req();
        let res = validate_setup_request(&req).expect("should be valid");
        assert_eq!(res.outlet_name, "Reverside Cafe");
        assert_eq!(res.username, "owner_pos");
        assert_eq!(res.email.as_deref(), Some("owner@reverside.id"));
    }

    #[test]
    fn test_validate_setup_request_rejects_short_password() {
        let mut req = valid_req();
        req.password = "1234567".to_string();
        req.password_confirm = Some("1234567".to_string());
        assert!(validate_setup_request(&req).is_err());
    }

    #[test]
    fn test_validate_setup_request_rejects_mismatched_password_confirm() {
        let mut req = valid_req();
        req.password_confirm = Some("DifferentPassword".to_string());
        assert!(validate_setup_request(&req).is_err());
    }

    #[test]
    fn test_validate_setup_request_rejects_invalid_username_chars() {
        let mut req = valid_req();
        req.username = "owner pos".to_string();
        assert!(validate_setup_request(&req).is_err());
    }

    #[test]
    fn test_validate_setup_request_allows_blank_optional_fields() {
        let mut req = valid_req();
        req.outlet_address = Some("   ".to_string());
        req.outlet_phone = Some("".to_string());
        req.email = Some("   ".to_string());
        req.password_confirm = None;
        let res = validate_setup_request(&req).expect("should allow blank optionals");
        assert!(res.outlet_address.is_none());
        assert!(res.outlet_phone.is_none());
        assert!(res.email.is_none());
    }
}
