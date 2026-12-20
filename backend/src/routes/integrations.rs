use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::services::audit::write_audit;
use crate::services::gowa::{
    enqueue_notification_tx, normalize_phone, verify_gowa_body_signature,
    verify_gowa_timestamp, verify_gowa_timestamp_signature, GowaClient,
};
use crate::AppState;
use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue},
    response::IntoResponse,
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
        .route("/integrations/whatsapp/status", get(get_status))
        .route(
            "/integrations/whatsapp/config",
            get(get_config).put(update_config),
        )
        .route("/integrations/whatsapp/test", post(test_connection))
        .route("/integrations/whatsapp/notifications", get(list_notifications))
        .route(
            "/integrations/whatsapp/notifications/:id/retry",
            post(retry_notification),
        )
        .route("/integrations/whatsapp/webhook", post(receive_gowa_webhook))
}

async fn get_config(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Value>> {
    auth.require_permission("integration.view")?;
    let row = sqlx::query(
        r#"
        SELECT id, outlet_id, device_id, enabled, sandbox_mode, config_ref,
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

    // Safety rail: disallow disabling sandbox_mode in this build without explicit production approval
    if req.sandbox_mode == Some(false) {
        return Err(AppError::forbidden(
            "Mode produksi WhatsApp belum diizinkan pada tahap integrasi sandbox.",
        ));
    }

    let cleaned_recipients: Option<Vec<String>> = req.allowed_test_recipients.map(|list| {
        list.into_iter()
            .filter_map(|p| normalize_phone(&p))
            .collect()
    });
    let cleaned_low_stock = req
        .low_stock_recipient
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .and_then(normalize_phone);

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
            enabled = COALESCE($3, enabled),
            allowed_test_recipients = COALESCE($4, allowed_test_recipients),
            low_stock_recipient = COALESCE($5, low_stock_recipient),
            events_enabled = COALESCE($6, events_enabled),
            updated_at = NOW()
        WHERE outlet_id = $1
        "#,
    )
    .bind(auth.outlet_id)
    .bind(req.device_id.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.enabled)
    .bind(cleaned_recipients.as_deref())
    .bind(cleaned_low_stock.as_deref())
    .bind(req.events_enabled.as_ref())
    .execute(&mut *tx)
    .await?;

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
        Some(json!({ "enabled": req.enabled, "device_id": req.device_id })),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

async fn get_status(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Value>> {
    auth.require_permission("integration.view")?;
    let cfg = sqlx::query(
        "SELECT device_id, enabled, sandbox_mode, config_ref FROM whatsapp_device_configs WHERE outlet_id = $1",
    )
    .bind(auth.outlet_id)
    .fetch_optional(&state.pool)
    .await?;

    let device_id = cfg
        .as_ref()
        .map(|r| r.get::<String, _>("device_id"))
        .unwrap_or_else(|| "pos-sandbox-1".to_string());
    let enabled = cfg
        .as_ref()
        .map(|r| r.get::<bool, _>("enabled"))
        .unwrap_or(false);
    let sandbox_mode = cfg
        .as_ref()
        .map(|r| r.get::<bool, _>("sandbox_mode"))
        .unwrap_or(true);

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

    // Outbox counts strictly scoped to outlet_id
    let counts = sqlx::query(
        r#"
        SELECT status, COUNT(*)::BIGINT AS cnt
        FROM notification_outbox
        WHERE outlet_id = $1
        GROUP BY status
        "#,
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
        "enabled": enabled,
        "sandbox_mode": sandbox_mode,
        "worker_enabled": state.config.notification_worker_enabled,
        "gowa_configured": gowa.is_configured(),
        "gowa_reachable": gowa_reachable,
        "device_status": device_state,
        "error": status_error,
        "outbox_stats": stats,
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
                "outlet_name": "Kopi Senja & Kitchen (SANDBOX TEST)",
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
        SELECT n.id, n.event_id, n.event_type, n.recipient, n.status, n.attempts, n.max_attempts,
               n.last_error, n.next_attempt_at, n.created_at, n.published_at,
               (SELECT l.provider_message_id FROM notification_logs l WHERE l.outbox_id = n.id ORDER BY l.created_at DESC LIMIT 1) AS provider_message_id,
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
                "event_type": r.get::<String, _>("event_type"),
                "recipient": r.get::<String, _>("recipient"),
                "status": r.get::<String, _>("status"),
                "attempts": r.get::<i32, _>("attempts"),
                "max_attempts": r.get::<i32, _>("max_attempts"),
                "last_error": r.get::<Option<String>, _>("last_error"),
                "provider_message_id": r.get::<Option<String>, _>("provider_message_id"),
                "last_delivery_status": r.get::<Option<String>, _>("last_delivery_status"),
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

/// Verified GOWA v10.7.0 inbound webhook receiver.
/// Strictly validates `X-Webhook-Timestamp`, `X-Webhook-Signature-256` (`HMAC("<ts>.<body>")`),
/// optional `X-Hub-Signature-256` (`HMAC("<body>")`), and deduplicates via `X-Webhook-Request-Id`.
async fn receive_gowa_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    raw_body: String,
) -> AppResult<Json<Value>> {
    let secret = &state.config.gowa_webhook_secret;
    if secret.trim().is_empty() {
        return Err(AppError::unauthorized(
            "GOWA_WEBHOOK_SECRET belum dikonfigurasi pada server POS",
        ));
    }

    let ts_header = headers
        .get("x-webhook-timestamp")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::unauthorized("Header X-Webhook-Timestamp wajib ada"))?;

    verify_gowa_timestamp(
        ts_header,
        Utc::now().timestamp(),
        state.config.gowa_webhook_tolerance_secs,
    )
    .map_err(AppError::unauthorized)?;

    let sig_ts = headers
        .get("x-webhook-signature-256")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::unauthorized("Header X-Webhook-Signature-256 wajib ada"))?;

    if !verify_gowa_timestamp_signature(secret, ts_header, &raw_body, sig_ts) {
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

    if let Some(sig_body) = headers.get("x-hub-signature-256").and_then(|v| v.to_str().ok()) {
        if !verify_gowa_body_signature(secret, &raw_body, sig_body) {
            return Err(AppError::unauthorized("X-Hub-Signature-256 tidak valid"));
        }
    }

    let request_id = headers
        .get("x-webhook-request-id")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::bad_request("Header X-Webhook-Request-Id wajib ada"))?;

    let payload: Value = serde_json::from_str(&raw_body)
        .map_err(|_| AppError::bad_request("Payload webhook bukan JSON valid"))?;

    let event_name = payload
        .get("event")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_string();
    let device_id = payload
        .get("device_id")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    // Resolve outlet_id from device_id (isolated multi-outlet lookup)
    let outlet_id: Option<Uuid> = if let Some(ref did) = device_id {
        sqlx::query_scalar("SELECT outlet_id FROM whatsapp_device_configs WHERE device_id = $1 LIMIT 1")
            .bind(did)
            .fetch_optional(&state.pool)
            .await?
    } else {
        None
    };

    // Idempotent deduplication by X-Webhook-Request-Id
    let inserted = sqlx::query(
        r#"
        INSERT INTO whatsapp_webhook_inbox (request_id, outlet_id, device_id, event_name, payload)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (request_id) DO NOTHING
        "#,
    )
    .bind(&request_id)
    .bind(outlet_id)
    .bind(device_id.as_deref())
    .bind(&event_name)
    .bind(&payload)
    .execute(&state.pool)
    .await?;

    if inserted.rows_affected() == 0 {
        return Ok(Json(json!({ "ok": true, "duplicate_ignored": true })));
    }

    // Handle delivery acknowledgement (`message.ack`): upgrade SENT -> DELIVERED
    if event_name == "message.ack" {
        if let Some(ids) = payload
            .get("payload")
            .and_then(|p| p.get("ids"))
            .and_then(|v| v.as_array())
        {
            for id_val in ids {
                if let Some(msg_id) = id_val.as_str() {
                    let updated_outbox: Vec<Uuid> = sqlx::query_scalar(
                        r#"
                        UPDATE notification_logs
                        SET delivery_status = 'DELIVERED', updated_at = NOW()
                        WHERE provider_message_id = $1
                          AND ($2::UUID IS NULL OR outlet_id = $2)
                        RETURNING outbox_id
                        "#,
                    )
                    .bind(msg_id)
                    .bind(outlet_id)
                    .fetch_all(&state.pool)
                    .await?;

                    for oid in updated_outbox {
                        sqlx::query(
                            "UPDATE notification_outbox SET status = 'DELIVERED' WHERE id = $1 AND status = 'SENT'",
                        )
                        .bind(oid)
                        .execute(&state.pool)
                        .await?;
                    }
                }
            }
        }
    }

    Ok(Json(json!({ "ok": true, "event": event_name })))
}
