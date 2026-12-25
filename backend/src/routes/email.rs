use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::services::audit::write_audit;
use crate::services::email::{
    env_smtp_config, format_receipt_email_text, is_valid_email, resolve_effective_smtp,
    sanitize_header_value, send_email_smtp, validate_smtp_fields,
};
use crate::AppState;
use axum::{
    extract::{Path, State},
    routing::{get, post},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/settings/smtp",
            get(get_smtp_settings).put(update_smtp_settings),
        )
        .route("/settings/smtp/test", post(test_smtp_settings))
        .route("/receipts/:id/email", post(email_receipt))
}

async fn get_smtp_settings(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Value>> {
    auth.require_permission("settings.manage")?;
    let row = sqlx::query(
        r#"
        SELECT enabled, host, port, tls_mode, username, password, from_email, from_name, updated_at
        FROM smtp_settings
        WHERE outlet_id = $1
        "#,
    )
    .bind(auth.outlet_id)
    .fetch_optional(&state.pool)
    .await?;

    let env_cfg = env_smtp_config(&state.config);
    let env_configured = env_cfg.is_some();

    let (enabled, host, port, tls_mode, username, has_password, from_email, from_name, updated_at) =
        if let Some(r) = row {
            let pwd: String = r.get("password");
            let ts: DateTime<Utc> = r.get("updated_at");
            (
                r.get::<bool, _>("enabled"),
                r.get::<String, _>("host"),
                r.get::<i32, _>("port"),
                r.get::<String, _>("tls_mode"),
                r.get::<String, _>("username"),
                !pwd.is_empty(),
                r.get::<String, _>("from_email"),
                r.get::<String, _>("from_name"),
                Some(ts.to_rfc3339()),
            )
        } else {
            (
                false,
                String::new(),
                587,
                "STARTTLS".to_string(),
                String::new(),
                false,
                String::new(),
                "Reverside POS".to_string(),
                None,
            )
        };

    let effective_source = if enabled && !host.trim().is_empty() && is_valid_email(&from_email) {
        "DATABASE"
    } else if env_configured {
        "ENV"
    } else {
        "NONE"
    };

    Ok(Json(json!({
        "outlet_id": auth.outlet_id,
        "enabled": enabled,
        "host": host,
        "port": port,
        "tls_mode": tls_mode,
        "username": username,
        "has_password": has_password,
        "from_email": from_email,
        "from_name": from_name,
        "updated_at": updated_at,
        "env_configured": env_configured,
        "effective_source": effective_source,
    })))
}

#[derive(Deserialize)]
pub struct UpdateSmtpRequest {
    pub enabled: bool,
    pub host: String,
    pub port: i32,
    pub tls_mode: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub clear_password: bool,
    pub from_email: String,
    #[serde(default)]
    pub from_name: String,
}

async fn update_smtp_settings(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<UpdateSmtpRequest>,
) -> AppResult<Json<Value>> {
    auth.require_permission("settings.manage")?;
    if let Err(retry) = state
        .admin_limiter
        .check(&format!("admin:{}", auth.user_id))
    {
        return Err(AppError::too_many_requests(
            "Terlalu banyak perubahan pengaturan. Coba lagi nanti.",
            retry,
        ));
    }

    let (host, port, tls_mode, from_email, from_name) = validate_smtp_fields(
        req.enabled,
        &req.host,
        req.port,
        &req.tls_mode,
        &req.from_email,
        &req.from_name,
    )
    .map_err(AppError::bad_request)?;

    let username = sanitize_header_value(&req.username);
    let mut tx = state.pool.begin().await?;

    let existing_password: Option<String> = sqlx::query_scalar(
        "SELECT password FROM smtp_settings WHERE outlet_id = $1 FOR UPDATE",
    )
    .bind(auth.outlet_id)
    .fetch_optional(&mut *tx)
    .await?;

    let password_to_store = if req.clear_password {
        String::new()
    } else if let Some(pwd) = req.password.as_deref() {
        if pwd.is_empty() {
            existing_password.unwrap_or_default()
        } else {
            pwd.to_string()
        }
    } else {
        existing_password.unwrap_or_default()
    };

    sqlx::query(
        r#"
        INSERT INTO smtp_settings
            (outlet_id, enabled, host, port, tls_mode, username, password, from_email, from_name, updated_by, updated_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, NOW())
        ON CONFLICT (outlet_id) DO UPDATE
        SET enabled = EXCLUDED.enabled,
            host = EXCLUDED.host,
            port = EXCLUDED.port,
            tls_mode = EXCLUDED.tls_mode,
            username = EXCLUDED.username,
            password = EXCLUDED.password,
            from_email = EXCLUDED.from_email,
            from_name = EXCLUDED.from_name,
            updated_by = EXCLUDED.updated_by,
            updated_at = NOW()
        "#,
    )
    .bind(auth.outlet_id)
    .bind(req.enabled)
    .bind(&host)
    .bind(port as i32)
    .bind(tls_mode.as_str())
    .bind(&username)
    .bind(&password_to_store)
    .bind(&from_email)
    .bind(&from_name)
    .bind(auth.user_id)
    .execute(&mut *tx)
    .await?;

    // Audit metadata strictly omits the SMTP password.
    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "settings.smtp_update",
        "SMTP_SETTINGS",
        Some(&auth.outlet_id.to_string()),
        "SUCCESS",
        None,
        Some(json!({
            "enabled": req.enabled,
            "host": host,
            "port": port,
            "tls_mode": tls_mode.as_str(),
            "from_email": from_email,
            "has_password": !password_to_store.is_empty(),
        })),
    )
    .await?;

    tx.commit().await?;

    Ok(Json(json!({
        "ok": true,
        "has_password": !password_to_store.is_empty(),
    })))
}

#[derive(Deserialize)]
pub struct TestSmtpRequest {
    pub to_email: String,
}

async fn test_smtp_settings(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<TestSmtpRequest>,
) -> AppResult<Json<Value>> {
    auth.require_permission("settings.manage")?;
    if let Err(retry) = state
        .admin_limiter
        .check(&format!("smtp_test:{}", auth.user_id))
    {
        return Err(AppError::too_many_requests(
            "Terlalu banyak percobaan tes email. Coba lagi nanti.",
            retry,
        ));
    }

    let to_email = sanitize_header_value(&req.to_email);
    if !is_valid_email(&to_email) {
        return Err(AppError::bad_request("Alamat email tujuan tes tidak valid"));
    }

    let (cfg, source) = resolve_effective_smtp(&state.pool, &state.config, auth.outlet_id, true)
        .await?
        .ok_or_else(|| {
            AppError::bad_request(
                "SMTP belum dikonfigurasi. Simpan host & email pengirim terlebih dahulu atau atur env SMTP_*.",
            )
        })?;

    let body = format!(
        "Halo,\n\nIni adalah email pengujian Native SMTP dari Reverside POS.\nSumber konfigurasi: {}\nHost: {}:{}\nTLS: {}\nDikirim oleh: {}\nWaktu (UTC): {}\n",
        source.as_str(),
        cfg.host,
        cfg.port,
        cfg.tls_mode.as_str(),
        auth.full_name,
        Utc::now().to_rfc3339()
    );

    let send_res = send_email_smtp(&cfg, &to_email, "Tes Koneksi SMTP — Reverside POS", &body).await;
    let outcome = if send_res.is_ok() { "SUCCESS" } else { "FAILED" };
    let _ = write_audit(
        &state.pool,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "settings.smtp_test",
        "SMTP_SETTINGS",
        Some(&auth.outlet_id.to_string()),
        outcome,
        send_res.as_ref().err().map(|_| "SMTP send error"),
        Some(json!({ "to_email": to_email, "source": source.as_str(), "host": cfg.host })),
    )
    .await;

    send_res?;
    Ok(Json(json!({
        "ok": true,
        "to_email": to_email,
        "source": source.as_str(),
    })))
}

#[derive(Deserialize)]
pub struct EmailReceiptRequest {
    pub to_email: String,
}

async fn email_receipt(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<EmailReceiptRequest>,
) -> AppResult<Json<Value>> {
    auth.require_permission("receipt.view")?;
    if let Err(retry) = state
        .admin_limiter
        .check(&format!("receipt_email:{}", auth.user_id))
    {
        return Err(AppError::too_many_requests(
            "Terlalu banyak pengiriman struk email. Coba lagi nanti.",
            retry,
        ));
    }

    let to_email = sanitize_header_value(&req.to_email);
    if !is_valid_email(&to_email) {
        return Err(AppError::bad_request("Alamat email pelanggan tidak valid"));
    }

    let (cfg, source) = resolve_effective_smtp(&state.pool, &state.config, auth.outlet_id, false)
        .await?
        .ok_or_else(|| {
            AppError::bad_request(
                "Email SMTP belum aktif. Aktifkan di menu Pengaturan → Email SMTP atau atur variabel .env SMTP_*.",
            )
        })?;

    let r = sqlx::query(
        "SELECT receipt_number, reprint_count, snapshot FROM receipts WHERE id = $1 AND outlet_id = $2",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::not_found("Struk tidak ditemukan"))?;

    let receipt_number: String = r.get("receipt_number");
    let reprint_count: i32 = r.get("reprint_count");
    let snapshot: Value = r.get("snapshot");
    let outlet_name = snapshot
        .get("outlet_name")
        .and_then(|v| v.as_str())
        .unwrap_or("Reverside POS");

    let subject = format!("Struk Pembayaran {receipt_number} — {outlet_name}");
    let body = format_receipt_email_text(&snapshot, reprint_count);

    send_email_smtp(&cfg, &to_email, &subject, &body).await?;

    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "INSERT INTO receipt_delivery_logs (receipt_id, action, channel, actor_id) VALUES ($1, 'RESEND', 'EMAIL', $2)",
    )
    .bind(id)
    .bind(auth.user_id)
    .execute(&mut *tx)
    .await?;

    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "receipt.email",
        "RECEIPT",
        Some(&id.to_string()),
        "SUCCESS",
        None,
        Some(json!({
            "receipt_number": receipt_number,
            "to_email": to_email,
            "source": source.as_str(),
        })),
    )
    .await?;

    tx.commit().await?;

    Ok(Json(json!({
        "ok": true,
        "receipt_number": receipt_number,
        "to_email": to_email,
        "source": source.as_str(),
    })))
}
