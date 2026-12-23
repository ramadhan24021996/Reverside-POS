use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::services::audit::write_audit;
use crate::services::gowa::{
    compute_event_fingerprint, enqueue_notification_tx, extract_valid_ack_ids,
    normalize_device_jid, normalize_phone, resolve_webhook_device_identity, validate_device_id,
    validate_request_id, verify_gowa_body_signature, verify_gowa_timestamp,
    verify_gowa_timestamp_signature, GowaClient, WebhookDeviceIdentity, MAX_WEBHOOK_BODY_BYTES,
    VALID_EVENTS,
};
use crate::AppState;
use axum::{
    extract::{DefaultBodyLimit, Path, Query, State},
    http::{HeaderMap, HeaderValue},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use std::sync::atomic::Ordering;
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    let webhook = Router::new()
        .route("/integrations/whatsapp/webhook", post(receive_gowa_webhook))
        .layer(DefaultBodyLimit::max(MAX_WEBHOOK_BODY_BYTES));

    Router::new()
        .route("/integrations/whatsapp/status", get(get_status))
        .route("/integrations/whatsapp/metrics", get(get_metrics))
        .route(
            "/integrations/whatsapp/config",
            get(get_config).put(update_config),
        )
        .route("/integrations/whatsapp/test", post(test_connection))
        .route("/integrations/whatsapp/pairing-qr", post(request_pairing_qr))
        .route("/integrations/whatsapp/notifications", get(list_notifications))
        .route(
            "/integrations/whatsapp/notifications/:id/retry",
            post(retry_notification),
        )
        .merge(webhook)
}

async fn get_config(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<Value>> {
    auth.require_permission("integration.view")?;
    let row = sqlx::query(
        r#"
        SELECT id, outlet_id, device_id, device_jid, enabled, sandbox_mode, config_ref,
               allowed_test_recipients, low_stock_recipient, events_enabled, updated_at
        FROM whatsapp_device_configs
        WHERE outlet_id = $1
        "#,
    )
    .bind(auth.outlet_id)
    .fetch_optional(&state.pool)
    .await?;

    let Some(r) = row else {
        return Ok(Json(json!({
            "outlet_id": auth.outlet_id,
            "device_id": "pos-sandbox-1",
            "device_jid": null,
            "enabled": false,
            "sandbox_mode": true,
            "config_ref": "env:GOWA_SANDBOX",
            "allowed_test_recipients": [],
            "low_stock_recipient": null,
            "events_enabled": {
                "ORDER_CREATED": true,
                "PAYMENT_SUCCESS": true,
                "ORDER_READY": true,
                "RECEIPT_ISSUED": true,
                "LOW_STOCK": true
            }
        })));
    };

    Ok(Json(json!({
        "id": r.get::<Uuid, _>("id"),
        "outlet_id": r.get::<Uuid, _>("outlet_id"),
        "device_id": r.get::<String, _>("device_id"),
        "device_jid": r.get::<Option<String>, _>("device_jid"),
        "enabled": r.get::<bool, _>("enabled"),
        "sandbox_mode": r.get::<bool, _>("sandbox_mode"),
        "config_ref": r.get::<String, _>("config_ref"),
        "allowed_test_recipients": r.get::<Vec<String>, _>("allowed_test_recipients"),
        "low_stock_recipient": r.get::<Option<String>, _>("low_stock_recipient"),
        "events_enabled": r.get::<Value, _>("events_enabled"),
        "updated_at": r.get::<DateTime<Utc>, _>("updated_at").to_rfc3339(),
    })))
}

#[derive(Deserialize)]
pub struct UpdateConfigReq {
    pub device_id: Option<String>,
    pub device_jid: Option<String>,
    pub enabled: Option<bool>,
    pub sandbox_mode: Option<bool>,
    pub allowed_test_recipients: Option<Vec<String>>,
    pub low_stock_recipient: Option<String>,
    pub events_enabled: Option<Value>,
}

async fn update_config(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<UpdateConfigReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("integration.manage")?;

    if req.sandbox_mode == Some(false) {
        return Err(AppError::forbidden(
            "Mode produksi WhatsApp belum diizinkan pada tahap integrasi sandbox.",
        ));
    }

    let validated_device_id: Option<String> = match req.device_id.as_deref() {
        Some(raw) => Some(validate_device_id(raw).ok_or_else(|| {
            AppError::bad_request(
                "Format device_id tidak valid (1-80 karakter alfanumerik, '.', '_', '-', ':', tanpa '/' atau '..')",
            )
        })?),
        None => None,
    };

    let cleaned_jid: Option<String> = match req.device_jid.as_deref() {
        Some(raw) if !raw.trim().is_empty() => {
            Some(normalize_device_jid(raw).ok_or_else(|| {
                AppError::bad_request("Format device_jid tidak valid (contoh: 628xxx@s.whatsapp.net)")
            })?)
        }
        _ => None,
    };

    // H-04: Strictly reject malformed phone numbers instead of silently dropping them.
    let cleaned_recipients: Option<Vec<String>> = match req.allowed_test_recipients {
        Some(list) => {
            let mut out = Vec::with_capacity(list.len());
            for raw in list {
                if raw.trim().is_empty() {
                    continue;
                }
                let norm = normalize_phone(&raw).ok_or_else(|| {
                    AppError::bad_request("Salah satu nomor pada allowed_test_recipients tidak valid")
                })?;
                if !out.contains(&norm) {
                    out.push(norm);
                }
            }
            Some(out)
        }
        None => None,
    };

    let cleaned_low_stock: Option<String> = match req.low_stock_recipient.as_deref() {
        Some(raw) if !raw.trim().is_empty() => Some(normalize_phone(raw).ok_or_else(|| {
            AppError::bad_request("Format low_stock_recipient tidak valid (gunakan nomor 8-16 digit)")
        })?),
        _ => None,
    };

    if let Some(ref ev_map) = req.events_enabled {
        let Some(obj) = ev_map.as_object() else {
            return Err(AppError::bad_request("events_enabled harus berupa objek JSON"));
        };
        for (k, v) in obj {
            if !VALID_EVENTS.contains(&k.as_str()) {
                return Err(AppError::bad_request(format!("Event tidak dikenal pada events_enabled: {k}")));
            }
            if !v.is_boolean() {
                return Err(AppError::bad_request(format!("Nilai events_enabled.{k} harus boolean")));
            }
        }
    }

    let mut tx = state.pool.begin().await?;
    sqlx::query(
        r#"
        INSERT INTO whatsapp_device_configs (outlet_id, device_id, enabled, sandbox_mode, config_ref)
        VALUES ($1, 'pos-sandbox-1', FALSE, TRUE, 'env:GOWA_SANDBOX')
        ON CONFLICT (outlet_id) DO NOTHING
        "#,
    )
    .bind(auth.outlet_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        UPDATE whatsapp_device_configs
        SET device_id = COALESCE($2, device_id),
            device_jid = COALESCE($3, device_jid),
            enabled = COALESCE($4, enabled),
            allowed_test_recipients = COALESCE($5, allowed_test_recipients),
            low_stock_recipient = COALESCE($6, low_stock_recipient),
            events_enabled = COALESCE($7, events_enabled),
            updated_at = NOW()
        WHERE outlet_id = $1
        "#,
    )
    .bind(auth.outlet_id)
    .bind(validated_device_id.as_deref())
    .bind(cleaned_jid.as_deref())
    .bind(req.enabled)
    .bind(cleaned_recipients.as_deref())
    .bind(cleaned_low_stock.as_deref())
    .bind(req.events_enabled.as_ref())
    .execute(&mut *tx)
    .await
    .map_err(|_| AppError::conflict("device_id atau device_jid sudah digunakan oleh outlet lain"))?;

    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "integration.whatsapp.update_config",
        "WHATSAPP_CONFIG",
        Some(&auth.outlet_id.to_string()),
        "SUCCESS",
        None,
        Some(json!({ "enabled": req.enabled, "device_id": validated_device_id, "device_jid_set": cleaned_jid.is_some() })),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

async fn get_status(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<Value>> {
    auth.require_permission("integration.view")?;
    let cfg = sqlx::query(
        "SELECT device_id, device_jid, enabled, sandbox_mode, config_ref FROM whatsapp_device_configs WHERE outlet_id = $1",
    )
    .bind(auth.outlet_id)
    .fetch_optional(&state.pool)
    .await?;

    let device_id = cfg
        .as_ref()
        .map(|r| r.get::<String, _>("device_id"))
        .unwrap_or_else(|| "pos-sandbox-1".to_string());
    let device_jid: Option<String> = cfg.as_ref().and_then(|r| r.get("device_jid"));
    let enabled = cfg.as_ref().map(|r| r.get::<bool, _>("enabled")).unwrap_or(false);
    let sandbox_mode = cfg.as_ref().map(|r| r.get::<bool, _>("sandbox_mode")).unwrap_or(true);

    let gowa = GowaClient::from_config(&state.config);
    let (gowa_reachable, device_state, status_error) = if !gowa.is_configured() {
        (false, json!(null), Some("GOWA_BASE_URL belum dikonfigurasi".to_string()))
    } else {
        match gowa.health().await {
            Ok(true) => match gowa.device_status(&device_id).await {
                Ok(dev) => (true, dev, None),
                Err(e) => (true, json!(null), Some(e)),
            },
            Ok(false) => (false, json!(null), Some("GOWA health probe tidak OK".to_string())),
            Err(e) => (false, json!(null), Some(e)),
        }
    };

    let counts = sqlx::query(
        "SELECT status, COUNT(*)::BIGINT AS cnt FROM notification_outbox WHERE outlet_id = $1 GROUP BY status",
    )
    .bind(auth.outlet_id)
    .fetch_all(&state.pool)
    .await?;
    let mut stats = serde_json::Map::new();
    for c in counts {
        stats.insert(c.get::<String, _>("status"), json!(c.get::<i64, _>("cnt")));
    }

    Ok(Json(json!({
        "outlet_id": auth.outlet_id,
        "device_id": device_id,
        "device_jid": device_jid,
        "enabled": enabled,
        "sandbox_mode": sandbox_mode,
        "worker_enabled": state.config.notification_worker_enabled,
        "gowa_configured": gowa.is_configured(),
        "gowa_reachable": gowa_reachable,
        "device_status": device_state,
        "error": status_error,
        "outbox_stats": stats,
        "metrics": state.integration_metrics.snapshot(),
    })))
}

async fn get_metrics(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<Value>> {
    auth.require_permission("integration.view")?;
    let outbox_rows = sqlx::query(
        "SELECT status, COUNT(*)::BIGINT AS cnt FROM notification_outbox WHERE outlet_id = $1 GROUP BY status",
    )
    .bind(auth.outlet_id)
    .fetch_all(&state.pool)
    .await?;
    let mut outbox = serde_json::Map::new();
    for r in outbox_rows {
        outbox.insert(r.get::<String, _>("status"), json!(r.get::<i64, _>("cnt")));
    }

    let inbox_rows = sqlx::query(
        "SELECT processing_status, COUNT(*)::BIGINT AS cnt FROM whatsapp_webhook_inbox WHERE outlet_id = $1 GROUP BY processing_status",
    )
    .bind(auth.outlet_id)
    .fetch_all(&state.pool)
    .await?;
    let mut inbox = serde_json::Map::new();
    for r in inbox_rows {
        inbox.insert(r.get::<String, _>("processing_status"), json!(r.get::<i64, _>("cnt")));
    }

    Ok(Json(json!({
        "outlet_id": auth.outlet_id,
        "outbox": outbox,
        "inbox": inbox,
        "runtime": state.integration_metrics.snapshot(),
    })))
}

#[derive(Deserialize)]
pub struct TestConnReq {
    pub recipient: Option<String>,
}

async fn test_connection(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<TestConnReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("integration.manage")?;
    let gowa = GowaClient::from_config(&state.config);
    let healthy = gowa.health().await.unwrap_or(false);

    let mut enqueued = false;
    if let Some(ref phone) = req.recipient {
        if normalize_phone(phone).is_none() {
            return Err(AppError::bad_request("Format nomor telepon tidak valid"));
        }
        let mut tx = state.pool.begin().await?;
        let event_id = format!("TEST:{}:{}", auth.outlet_id, Uuid::new_v4());
        enqueued = enqueue_notification_tx(
            &mut tx,
            auth.outlet_id,
            &event_id,
            "ORDER_CREATED",
            phone,
            json!({
                "outlet_name": "Reverside POS (SANDBOX TEST)",
                "order_number": "TEST-PING",
                "total_amount": "0"
            }),
            state.config.gowa_max_attempts,
        )
        .await?;
        tx.commit().await?;
    }

    write_audit(
        &state.pool,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "integration.whatsapp.test",
        "WHATSAPP_CONFIG",
        Some(&auth.outlet_id.to_string()),
        if healthy { "SUCCESS" } else { "FAILED" },
        None,
        Some(json!({ "gowa_healthy": healthy, "test_enqueued": enqueued })),
    )
    .await?;

    Ok(Json(json!({
        "gowa_reachable": healthy,
        "test_enqueued": enqueued,
    })))
}

async fn request_pairing_qr(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Value>> {
    auth.require_permission("integration.manage")?;
    if let Err(retry) = state
        .admin_limiter
        .check(&format!("wa_qr:{}:{}", auth.outlet_id, auth.user_id))
    {
        return Err(AppError::too_many_requests(
            format!("Terlalu sering meminta QR pairing. Coba lagi dalam {retry} detik."),
            retry,
        ));
    }

    let raw_device_id: String = sqlx::query_scalar(
        "SELECT device_id FROM whatsapp_device_configs WHERE outlet_id = $1",
    )
    .bind(auth.outlet_id)
    .fetch_optional(&state.pool)
    .await?
    .unwrap_or_else(|| "pos-sandbox-1".to_string());

    let device_id = validate_device_id(&raw_device_id)
        .ok_or_else(|| AppError::bad_request("Device ID GOWA pada outlet tidak valid"))?;

    let gowa = GowaClient::from_config(&state.config);
    let (qr_data_url, qr_duration_secs) = gowa
        .fetch_login_qr(&device_id)
        .await
        .map_err(AppError::bad_request)?;

    let _ = write_audit(
        &state.pool,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "WHATSAPP_PAIRING_QR_REQUESTED",
        "whatsapp_device_configs",
        Some(&device_id),
        "SUCCESS",
        None,
        Some(json!({ "qr_duration_secs": qr_duration_secs })),
    )
    .await;

    Ok(Json(json!({
        "device_id": device_id,
        "qr_data_url": qr_data_url,
        "qr_duration_secs": qr_duration_secs,
    })))
}

#[derive(Deserialize)]
pub struct NotifPageQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    pub status: Option<String>,
}

async fn list_notifications(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(q): Query<NotifPageQuery>,
) -> AppResult<axum::response::Response> {
    auth.require_permission("integration.view")?;
    let limit = q.limit.unwrap_or(100).clamp(1, 300);
    let offset = q.offset.unwrap_or(0).max(0);
    let status_f = q.status.as_deref().filter(|s| !s.is_empty());

    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM notification_outbox WHERE outlet_id = $1 AND ($2::TEXT IS NULL OR status = $2)",
    )
    .bind(auth.outlet_id)
    .bind(status_f)
    .fetch_one(&state.pool)
    .await?;

    let rows = sqlx::query(
        r#"
        SELECT n.id, n.event_id, n.device_id, n.event_type, n.recipient, n.status,
               n.attempts, n.max_attempts, n.last_error, n.last_receipt_type,
               n.delivered_at, n.read_at, n.played_at,
               n.next_attempt_at, n.created_at, n.published_at,
               (SELECT l.provider_message_id FROM notification_logs l WHERE l.outbox_id = n.id AND l.provider_message_id IS NOT NULL ORDER BY l.created_at DESC LIMIT 1) AS provider_message_id,
               (SELECT l.delivery_status FROM notification_logs l WHERE l.outbox_id = n.id ORDER BY l.created_at DESC LIMIT 1) AS last_delivery_status
        FROM notification_outbox n
        WHERE n.outlet_id = $1
          AND ($2::TEXT IS NULL OR n.status = $2)
        ORDER BY n.created_at DESC
        LIMIT $3 OFFSET $4
        "#,
    )
    .bind(auth.outlet_id)
    .bind(status_f)
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.pool)
    .await?;

    let data: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id"),
                "event_id": r.get::<String, _>("event_id"),
                "device_id": r.get::<Option<String>, _>("device_id"),
                "event_type": r.get::<String, _>("event_type"),
                "recipient": r.get::<String, _>("recipient"),
                "status": r.get::<String, _>("status"),
                "attempts": r.get::<i32, _>("attempts"),
                "max_attempts": r.get::<i32, _>("max_attempts"),
                "last_error": r.get::<Option<String>, _>("last_error"),
                "last_receipt_type": r.get::<Option<String>, _>("last_receipt_type"),
                "provider_message_id": r.get::<Option<String>, _>("provider_message_id"),
                "last_delivery_status": r.get::<Option<String>, _>("last_delivery_status"),
                "delivered_at": r.get::<Option<DateTime<Utc>>, _>("delivered_at").map(|d| d.to_rfc3339()),
                "read_at": r.get::<Option<DateTime<Utc>>, _>("read_at").map(|d| d.to_rfc3339()),
                "played_at": r.get::<Option<DateTime<Utc>>, _>("played_at").map(|d| d.to_rfc3339()),
                "next_attempt_at": r.get::<DateTime<Utc>, _>("next_attempt_at").to_rfc3339(),
                "created_at": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
                "published_at": r.get::<Option<DateTime<Utc>>, _>("published_at").map(|d| d.to_rfc3339()),
            })
        })
        .collect();

    let mut resp = Json(data).into_response();
    if let Ok(v) = HeaderValue::from_str(&total.to_string()) {
        resp.headers_mut().insert("x-total-count", v);
    }
    Ok(resp)
}

async fn retry_notification(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    auth.require_permission("integration.manage")?;
    let res = sqlx::query(
        r#"
        UPDATE notification_outbox
        SET status = 'PENDING',
            attempts = 0,
            next_attempt_at = NOW(),
            locked_at = NULL,
            last_error = NULL
        WHERE id = $1 AND outlet_id = $2 AND status IN ('FAILED', 'DEAD_LETTER')
        "#,
    )
    .bind(id)
    .bind(auth.outlet_id)
    .execute(&state.pool)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::not_found(
            "Notifikasi gagal/dead-letter tidak ditemukan pada outlet ini",
        ));
    }

    write_audit(
        &state.pool,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "integration.whatsapp.retry",
        "NOTIFICATION_OUTBOX",
        Some(&id.to_string()),
        "SUCCESS",
        None,
        None,
    )
    .await?;

    Ok(Json(json!({ "ok": true })))
}

/// Hardened GOWA v10.7.0 inbound webhook receiver (GOWA-001..008, GOWA-016, GOWA-019):
/// 1. Requires `X-Webhook-Timestamp` (overflow-safe range check)
/// 2. Requires `X-Webhook-Signature-256` (`sha256=HMAC("<ts>.<body>")`)
/// 3. Requires `X-Hub-Signature-256` (`sha256=HMAC("<body>")`)
/// 4. Requires valid bounded `X-Webhook-Request-Id`
/// 5. Resolves `device_jid` deterministically (NO `LIMIT 1`, NO NULL outlet wildcard)
/// 6. Persists durably to `whatsapp_webhook_inbox` (`processing_status='RECEIVED'`)
///    with unique `request_id` AND `event_fingerprint`; actual ACK processing runs asynchronously
///    inside `run_webhook_inbox_worker` in an atomic DB transaction.
async fn receive_gowa_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    raw_body: String,
) -> AppResult<Json<Value>> {
    let secret = &state.config.gowa_webhook_secret;
    if secret.trim().is_empty() {
        state.integration_metrics.webhook_rejected.fetch_add(1, Ordering::Relaxed);
        return Err(AppError::unauthorized(
            "GOWA_WEBHOOK_SECRET belum dikonfigurasi pada server POS",
        ));
    }

    let ts_header = headers
        .get("x-webhook-timestamp")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| {
            state.integration_metrics.webhook_rejected.fetch_add(1, Ordering::Relaxed);
            AppError::unauthorized("Header X-Webhook-Timestamp wajib ada")
        })?;

    verify_gowa_timestamp(
        ts_header,
        Utc::now().timestamp(),
        state.config.gowa_webhook_tolerance_secs,
    )
    .map_err(|msg| {
        state.integration_metrics.webhook_rejected.fetch_add(1, Ordering::Relaxed);
        AppError::unauthorized(msg)
    })?;

    let sig_ts = headers
        .get("x-webhook-signature-256")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| {
            state.integration_metrics.webhook_rejected.fetch_add(1, Ordering::Relaxed);
            AppError::unauthorized("Header X-Webhook-Signature-256 wajib ada")
        })?;

    if !verify_gowa_timestamp_signature(secret, ts_header, &raw_body, sig_ts) {
        state.integration_metrics.webhook_rejected.fetch_add(1, Ordering::Relaxed);
        let _ = write_audit(
            &state.pool,
            None,
            None,
            Some("gowa-webhook"),
            "integration.whatsapp.webhook_invalid_sig",
            "WEBHOOK",
            None,
            "DENIED",
            Some("X-Webhook-Signature-256 tidak valid"),
            None,
        )
        .await;
        return Err(AppError::unauthorized("Signature webhook GOWA tidak valid"));
    }

    // GOWA-008: Require body signature as well (fail closed, no silent weakening)
    let sig_body = headers
        .get("x-hub-signature-256")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| {
            state.integration_metrics.webhook_rejected.fetch_add(1, Ordering::Relaxed);
            AppError::unauthorized("Header X-Hub-Signature-256 wajib ada")
        })?;

    if !verify_gowa_body_signature(secret, &raw_body, sig_body) {
        state.integration_metrics.webhook_rejected.fetch_add(1, Ordering::Relaxed);
        let _ = write_audit(
            &state.pool,
            None,
            None,
            Some("gowa-webhook"),
            "integration.whatsapp.webhook_invalid_body_sig",
            "WEBHOOK",
            None,
            "DENIED",
            Some("X-Hub-Signature-256 tidak valid"),
            None,
        )
        .await;
        return Err(AppError::unauthorized("X-Hub-Signature-256 tidak valid"));
    }

    let request_id_raw = headers
        .get("x-webhook-request-id")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| {
            state.integration_metrics.webhook_rejected.fetch_add(1, Ordering::Relaxed);
            AppError::bad_request("Header X-Webhook-Request-Id wajib ada")
        })?;
    let request_id = validate_request_id(request_id_raw).ok_or_else(|| {
        state.integration_metrics.webhook_rejected.fetch_add(1, Ordering::Relaxed);
        AppError::bad_request("Format atau panjang X-Webhook-Request-Id tidak valid")
    })?;

    let payload: Value = serde_json::from_str(&raw_body).map_err(|_| {
        state.integration_metrics.webhook_rejected.fetch_add(1, Ordering::Relaxed);
        AppError::bad_request("Payload webhook bukan JSON valid")
    })?;

    let event_name = payload
        .get("event")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::bad_request("Field event wajib ada"))?
        .to_string();

    // H-02: Reject empty, whitespace-only, or oversized `payload.ids` early for `message.ack`
    if event_name == "message.ack" {
        let Some(ids) = payload
            .get("payload")
            .and_then(|p| p.get("ids"))
            .and_then(|v| v.as_array())
        else {
            state.integration_metrics.webhook_rejected.fetch_add(1, Ordering::Relaxed);
            return Err(AppError::bad_request("payload.ids wajib berupa array pada event message.ack"));
        };
        extract_valid_ack_ids(ids).map_err(|msg| {
            state.integration_metrics.webhook_rejected.fetch_add(1, Ordering::Relaxed);
            AppError::bad_request(msg)
        })?;
    }

    // GOWA-001..003 & M-03: Deterministic device resolution without wildcard/LIMIT 1.
    // `message.ack` and non-device events strictly require `device_jid`.
    // Device lifecycle events (`device.connected`, `device.disconnected`, `device.paired`,
    // `device.logged_out`, `device.temporary_ban`) may fall back to unique `device_id` when
    // `device_jid` is absent/empty (matching GOWA `event_device.go`).
    let identity = resolve_webhook_device_identity(&event_name, &payload).map_err(|msg| {
        state.integration_metrics.webhook_rejected.fetch_add(1, Ordering::Relaxed);
        AppError::bad_request(msg)
    })?;

    let (mapping, expected_device_id, lookup_key) = match &identity {
        WebhookDeviceIdentity::ByJid {
            device_jid,
            expected_device_id,
        } => (
            sqlx::query(
                "SELECT outlet_id, device_id, enabled FROM whatsapp_device_configs WHERE device_jid = $1",
            )
            .bind(device_jid)
            .fetch_all(&state.pool)
            .await?,
            expected_device_id.clone(),
            device_jid.clone(),
        ),
        WebhookDeviceIdentity::ByDeviceId { device_id } => (
            sqlx::query(
                "SELECT outlet_id, device_id, enabled FROM whatsapp_device_configs WHERE device_id = $1",
            )
            .bind(device_id)
            .fetch_all(&state.pool)
            .await?,
            Some(device_id.clone()),
            format!("device_id:{device_id}"),
        ),
    };

    if mapping.is_empty() {
        state.integration_metrics.webhook_rejected.fetch_add(1, Ordering::Relaxed);
        let _ = write_audit(
            &state.pool,
            None,
            None,
            Some("gowa-webhook"),
            "integration.whatsapp.unknown_device",
            "WEBHOOK",
            Some(&lookup_key),
            "DENIED",
            Some("device_jid/device_id tidak terdaftar pada outlet mana pun"),
            Some(json!({ "request_id": request_id, "event": event_name })),
        )
        .await;
        return Err(AppError::forbidden("Perangkat GOWA tidak terdaftar"));
    }
    if mapping.len() > 1 {
        state.integration_metrics.webhook_rejected.fetch_add(1, Ordering::Relaxed);
        return Err(AppError::conflict("Pemetaan perangkat GOWA ambigu (lebih dari satu outlet)"));
    }

    let outlet_id: Uuid = mapping[0].get("outlet_id");
    let device_id: String = mapping[0].get("device_id");
    if let Some(exp_id) = expected_device_id {
        if exp_id != device_id {
            state.integration_metrics.webhook_rejected.fetch_add(1, Ordering::Relaxed);
            let _ = write_audit(
                &state.pool,
                Some(outlet_id),
                None,
                Some("gowa-webhook"),
                "integration.whatsapp.device_mismatch",
                "WEBHOOK",
                Some(&lookup_key),
                "DENIED",
                Some("device_id tidak cocok dengan pemetaan device_jid"),
                Some(json!({ "request_id": request_id, "event": event_name, "claimed_device_id": exp_id })),
            )
            .await;
            return Err(AppError::conflict("device_id tidak cocok dengan pemetaan device_jid"));
        }
    }

    let fingerprint = compute_event_fingerprint(
        &event_name,
        &identity.fingerprint_key(),
        ts_header,
        &raw_body,
    );

    state.integration_metrics.webhook_received.fetch_add(1, Ordering::Relaxed);

    // Persist durably into inbox with processing_status='RECEIVED'
    // Replay protection: both `request_id` AND `event_fingerprint` have UNIQUE indexes.
    let inserted = sqlx::query(
        r#"
        INSERT INTO whatsapp_webhook_inbox
            (request_id, outlet_id, device_id, event_name, payload, processing_status, event_fingerprint, next_attempt_at)
        VALUES ($1, $2, $3, $4, $5, 'RECEIVED', $6, NOW())
        ON CONFLICT DO NOTHING
        "#,
    )
    .bind(&request_id)
    .bind(outlet_id)
    .bind(&device_id)
    .bind(&event_name)
    .bind(&payload)
    .bind(&fingerprint)
    .execute(&state.pool)
    .await?;

    if inserted.rows_affected() == 0 {
        state.integration_metrics.webhook_duplicate.fetch_add(1, Ordering::Relaxed);
        return Ok(Json(json!({ "ok": true, "duplicate_ignored": true })));
    }

    Ok(Json(json!({
        "ok": true,
        "event": event_name,
        "processing_status": "RECEIVED",
    })))
}
