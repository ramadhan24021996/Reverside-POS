use crate::config::Config;
use crate::error::AppResult;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use chrono::Utc;
use hmac::{Hmac, Mac};
use rand::Rng;
use serde_json::Value;
use sha2::Sha256;
use sqlx::{PgPool, Postgres, Row, Transaction};
use std::time::Duration;
use tokio::sync::watch;
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;

pub const VALID_EVENTS: [&str; 5] = [
    "ORDER_CREATED",
    "PAYMENT_SUCCESS",
    "ORDER_READY",
    "RECEIPT_ISSUED",
    "LOW_STOCK",
];

/// Normalize Indonesian phone numbers to digits-only format accepted by GOWA (`628...`).
pub fn normalize_phone(raw: &str) -> Option<String> {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() < 8 || digits.len() > 16 {
        return None;
    }
    if let Some(rest) = digits.strip_prefix('0') {
        Some(format!("62{rest}"))
    } else {
        Some(digits)
    }
}

/// Exponential backoff with equal jitter (1s -> 2s -> 4s -> 8s ... capped at 60s).
pub fn compute_backoff_secs(attempt: i32) -> u64 {
    let exp = (attempt.max(1) - 1).min(6) as u32;
    let cap = (1u64 << exp).min(60);
    let half = (cap / 2).max(1);
    let jitter = if cap > half {
        rand::thread_rng().gen_range(0..=(cap - half))
    } else {
        0
    };
    half + jitter
}

/// Determine next outbox status after a delivery failure.
pub fn next_failure_status(attempts_after: i32, max_attempts: i32) -> &'static str {
    if attempts_after >= max_attempts.max(1) {
        "DEAD_LETTER"
    } else {
        "FAILED"
    }
}

/// Verify GOWA webhook timestamp (`X-Webhook-Timestamp`, Unix seconds) against replay tolerance.
pub fn verify_gowa_timestamp(ts_header: &str, now_unix: i64, tolerance_secs: i64) -> Result<i64, &'static str> {
    let ts: i64 = ts_header.trim().parse().map_err(|_| "Timestamp webhook bukan angka valid")?;
    let diff = (now_unix - ts).abs();
    if diff > tolerance_secs.max(1) {
        return Err("Timestamp webhook kedaluwarsa (di luar toleransi replay)");
    }
    Ok(ts)
}

/// Verify HMAC-SHA256 hex digest (optionally prefixed with `sha256=`).
pub fn verify_hmac_sha256(secret: &str, data: &[u8], provided_header: &str) -> bool {
    if secret.trim().is_empty() {
        return false;
    }
    let hex_part = provided_header
        .trim()
        .strip_prefix("sha256=")
        .unwrap_or_else(|| provided_header.trim());
    let Ok(sig_bytes) = hex::decode(hex_part) else {
        return false;
    };
    let Ok(mut mac) = HmacSha256::new_from_slice(secret.as_bytes()) else {
        return false;
    };
    mac.update(data);
    mac.verify_slice(&sig_bytes).is_ok()
}

/// Verify GOWA v10.7.0 `X-Webhook-Signature-256` format:
/// `sha256=HMAC_SHA256("<timestamp>.<body>", secret)` (verified from `src/infrastructure/whatsapp/webhook.go`).
pub fn verify_gowa_timestamp_signature(
    secret: &str,
    ts_header: &str,
    raw_body: &str,
    sig_header: &str,
) -> bool {
    let mut signed = Vec::with_capacity(ts_header.len() + 1 + raw_body.len());
    signed.extend_from_slice(ts_header.trim().as_bytes());
    signed.push(b'.');
    signed.extend_from_slice(raw_body.as_bytes());
    verify_hmac_sha256(secret, &signed, sig_header)
}

/// Verify GOWA v10.7.0 `X-Hub-Signature-256` format: `sha256=HMAC_SHA256("<body>", secret)`.
pub fn verify_gowa_body_signature(secret: &str, raw_body: &str, sig_header: &str) -> bool {
    verify_hmac_sha256(secret, raw_body.as_bytes(), sig_header)
}

/// Render human-readable Bahasa Indonesia message template for each POS notification event.
pub fn render_message_template(event_type: &str, payload: &Value) -> Result<String, &'static str> {
    if !VALID_EVENTS.contains(&event_type) {
        return Err("Tipe event notifikasi tidak dikenal");
    }
    let order_no = payload.get("order_number").and_then(|v| v.as_str()).unwrap_or("-");
    let outlet = payload.get("outlet_name").and_then(|v| v.as_str()).unwrap_or("Kopi Senja & Kitchen");
    let total = payload.get("total_amount").and_then(|v| v.as_str()).unwrap_or("0");
    let receipt_no = payload.get("receipt_number").and_then(|v| v.as_str()).unwrap_or("-");
    let ing_name = payload.get("ingredient_name").and_then(|v| v.as_str()).unwrap_or("-");
    let balance = payload.get("balance").and_then(|v| v.as_str()).unwrap_or("0");
    let unit = payload.get("unit").and_then(|v| v.as_str()).unwrap_or("");
    let min_stock = payload.get("min_stock").and_then(|v| v.as_str()).unwrap_or("0");

    let msg = match event_type {
        "ORDER_CREATED" => format!(
            "[{outlet}] Pesanan Anda *{order_no}* telah diterima dan sedang diproses. Total estimasi: Rp {total}."
        ),
        "PAYMENT_SUCCESS" => format!(
            "[{outlet}] Pembayaran untuk pesanan *{order_no}* sebesar Rp {total} telah kami terima. Terima kasih!"
        ),
        "ORDER_READY" => format!(
            "[{outlet}] Pesanan Anda *{order_no}* sudah *SIAP* diambil/disajikan. Selamat menikmati!"
        ),
        "RECEIPT_ISSUED" => format!(
            "[{outlet}] Struk digital *{receipt_no}* untuk pesanan *{order_no}* (Rp {total}) telah diterbitkan."
        ),
        "LOW_STOCK" => format!(
            "[ALERT STOK — {outlet}] Bahan *{ing_name}* menipis: sisa {balance} {unit} (batas minimum: {min_stock} {unit})."
        ),
        _ => return Err("Tipe event tidak valid"),
    };
    Ok(msg)
}

/// Transactionally enqueue a WhatsApp notification event into `notification_outbox`.
/// Strictly idempotent via `event_id` UNIQUE constraint; never sends before DB commit.
pub async fn enqueue_notification_tx(
    tx: &mut Transaction<'_, Postgres>,
    outlet_id: Uuid,
    event_id: &str,
    event_type: &str,
    recipient_raw: &str,
    payload: Value,
    max_attempts: i32,
) -> AppResult<bool> {
    if !VALID_EVENTS.contains(&event_type) {
        return Ok(false);
    }
    let Some(recipient) = normalize_phone(recipient_raw) else {
        return Ok(false);
    };

    // Check outlet config; only enqueue if gateway is enabled and this event type is enabled
    let cfg = sqlx::query(
        "SELECT enabled, events_enabled FROM whatsapp_device_configs WHERE outlet_id = $1",
    )
    .bind(outlet_id)
    .fetch_optional(&mut **tx)
    .await?;

    let Some(c) = cfg else {
        return Ok(false);
    };
    let enabled: bool = c.get("enabled");
    if !enabled {
        return Ok(false);
    }
    let events_enabled: Value = c.get("events_enabled");
    if !events_enabled.get(event_type).and_then(|v| v.as_bool()).unwrap_or(false) {
        return Ok(false);
    }

    let res = sqlx::query(
        r#"
        INSERT INTO notification_outbox
            (event_id, outlet_id, event_type, recipient, payload, status, attempts, max_attempts, next_attempt_at)
        VALUES ($1, $2, $3, $4, $5, 'PENDING', 0, $6, NOW())
        ON CONFLICT (event_id) DO NOTHING
        "#,
    )
    .bind(event_id)
    .bind(outlet_id)
    .bind(event_type)
    .bind(&recipient)
    .bind(&payload)
    .bind(max_attempts.max(1))
    .execute(&mut **tx)
    .await?;

    Ok(res.rows_affected() > 0)
}

#[derive(Clone)]
pub struct GowaClient {
    http: reqwest::Client,
    base_url: String,
    basic_auth: String,
}

#[derive(Debug)]
pub struct GowaSendResult {
    pub message_id: Option<String>,
    pub raw_status: String,
}

impl GowaClient {
    pub fn from_config(config: &Config) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(config.gowa_timeout_secs.max(2)))
            .build()
            .expect("reqwest client");
        Self {
            http,
            base_url: config.gowa_base_url.clone(),
            basic_auth: config.gowa_basic_auth.clone(),
        }
    }

    pub fn is_configured(&self) -> bool {
        !self.base_url.is_empty()
    }

    fn apply_auth(&self, rb: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        if !self.basic_auth.trim().is_empty() {
            let encoded = BASE64.encode(self.basic_auth.trim().as_bytes());
            rb.header("Authorization", format!("Basic {encoded}"))
        } else {
            rb
        }
    }

    /// Check GOWA `/health` probe.
    pub async fn health(&self) -> Result<bool, String> {
        if !self.is_configured() {
            return Err("GOWA_BASE_URL belum dikonfigurasi".to_string());
        }
        let url = format!("{}/health", self.base_url);
        let resp = self
            .http
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Gagal menghubungi GOWA: {e}"))?;
        Ok(resp.status().is_success())
    }

    /// Query GOWA `GET /devices/{device_id}/status`.
    pub async fn device_status(&self, device_id: &str) -> Result<Value, String> {
        if !self.is_configured() {
            return Err("GOWA_BASE_URL belum dikonfigurasi".to_string());
        }
        let url = format!("{}/devices/{}/status", self.base_url, device_id);
        let rb = self.apply_auth(self.http.get(&url).header("X-Device-Id", device_id));
        let resp = rb
            .send()
            .await
            .map_err(|e| format!("Gagal memeriksa status device: {e}"))?;
        let status = resp.status();
        let body: Value = resp
            .json()
            .await
            .unwrap_or_else(|_| serde_json::json!({ "http_status": status.as_u16() }));
        if !status.is_success() {
            return Err(format!("GOWA status HTTP {}: {}", status.as_u16(), body));
        }
        Ok(body)
    }

    /// Send text message via GOWA v10.7.0 `POST /send/message` with `X-Device-Id` and `Idempotency-Key`.
    pub async fn send_text(
        &self,
        device_id: &str,
        phone: &str,
        message: &str,
        idempotency_key: &str,
    ) -> Result<GowaSendResult, String> {
        if !self.is_configured() {
            return Err("GOWA_BASE_URL belum dikonfigurasi".to_string());
        }
        let url = format!("{}/send/message", self.base_url);
        let payload = serde_json::json!({
            "phone": phone,
            "message": message,
        });
        let rb = self.apply_auth(
            self.http
                .post(&url)
                .header("X-Device-Id", device_id)
                .header("Idempotency-Key", idempotency_key)
                .json(&payload),
        );
        let resp = rb
            .send()
            .await
            .map_err(|e| format!("Koneksi/timeout ke GOWA gagal: {e}"))?;
        let status = resp.status();
        let body: Value = resp
            .json()
            .await
            .unwrap_or_else(|_| serde_json::json!({}));

        if !status.is_success() {
            let code = body.get("code").and_then(|v| v.as_str()).unwrap_or("GOWA_ERROR");
            let msg = body.get("message").and_then(|v| v.as_str()).unwrap_or("request gagal");
            return Err(format!("HTTP {} [{code}]: {msg}", status.as_u16()));
        }

        let message_id = body
            .get("results")
            .and_then(|r| r.get("message_id"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let raw_status = body
            .get("results")
            .and_then(|r| r.get("status"))
            .and_then(|v| v.as_str())
            .unwrap_or("SENT")
            .to_string();

        Ok(GowaSendResult {
            message_id,
            raw_status,
        })
    }
}

/// Recover stale `PROCESSING` locks left behind after a worker/container crash.
pub async fn recover_stale_processing_locks(pool: &PgPool) -> Result<u64, sqlx::Error> {
    let res = sqlx::query(
        r#"
        UPDATE notification_outbox
        SET status = 'FAILED',
            locked_at = NULL,
            last_error = COALESCE(last_error, 'Recovered from stale PROCESSING lock after restart'),
            next_attempt_at = NOW()
        WHERE status = 'PROCESSING'
          AND locked_at < NOW() - INTERVAL '2 minutes'
        "#,
    )
    .execute(pool)
    .await?;
    Ok(res.rows_affected())
}

/// Claim and process a batch of due `notification_outbox` records.
pub async fn process_due_notifications(pool: &PgPool, gowa: &GowaClient) -> Result<usize, sqlx::Error> {
    // 1. Atomically claim due rows (mark PROCESSING so concurrent workers won't double-send)
    let mut tx = pool.begin().await?;
    let rows = sqlx::query(
        r#"
        SELECT n.id, n.event_id, n.outlet_id, n.event_type, n.recipient, n.payload,
               n.attempts, n.max_attempts,
               c.device_id, c.enabled, c.sandbox_mode, c.allowed_test_recipients
        FROM notification_outbox n
        LEFT JOIN whatsapp_device_configs c ON c.outlet_id = n.outlet_id
        WHERE n.status IN ('PENDING', 'FAILED')
          AND n.next_attempt_at <= NOW()
        ORDER BY n.created_at ASC
        LIMIT 10
        FOR UPDATE OF n SKIP LOCKED
        "#,
    )
    .fetch_all(&mut *tx)
    .await?;

    let mut claimed = Vec::with_capacity(rows.len());
    for r in rows {
        let id: Uuid = r.get("id");
        sqlx::query("UPDATE notification_outbox SET status = 'PROCESSING', locked_at = NOW() WHERE id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        claimed.push(r);
    }
    tx.commit().await?;

    let count = claimed.len();
    for r in claimed {
        let id: Uuid = r.get("id");
        let event_id: String = r.get("event_id");
        let outlet_id: Uuid = r.get("outlet_id");
        let event_type: String = r.get("event_type");
        let recipient: String = r.get("recipient");
        let payload: Value = r.get("payload");
        let attempts: i32 = r.get("attempts");
        let max_attempts: i32 = r.get("max_attempts");
        let device_id: Option<String> = r.get("device_id");
        let enabled: bool = r.get::<Option<bool>, _>("enabled").unwrap_or(false);
        let sandbox_mode: bool = r.get::<Option<bool>, _>("sandbox_mode").unwrap_or(true);
        let allowed_test: Vec<String> = r
            .get::<Option<Vec<String>>, _>("allowed_test_recipients")
            .unwrap_or_default();

        if !enabled {
            mark_delivery_skipped(pool, id, outlet_id, &recipient, &event_type, "DISABLED").await?;
            continue;
        }

        // Sandbox guard: never send to non-whitelisted numbers in sandbox mode
        if sandbox_mode {
            let norm_allowed: Vec<String> = allowed_test
                .iter()
                .filter_map(|p| normalize_phone(p))
                .collect();
            if !norm_allowed.contains(&recipient) {
                mark_delivery_skipped(
                    pool,
                    id,
                    outlet_id,
                    &recipient,
                    &event_type,
                    "SANDBOX_NOT_WHITELISTED",
                )
                .await?;
                continue;
            }
        }

        let message = match render_message_template(&event_type, &payload) {
            Ok(m) => m,
            Err(e) => {
                mark_delivery_failed(pool, id, outlet_id, &recipient, &event_type, attempts + 1, max_attempts, e, "TEMPLATE_ERROR").await?;
                continue;
            }
        };

        let dev_id = device_id.unwrap_or_else(|| "pos-sandbox-1".to_string());
        let send_res = gowa.send_text(&dev_id, &recipient, &message, &event_id).await;

        match send_res {
            Ok(res) => {
                // IMPORTANT: GOWA accepting the send request sets status = SENT, NOT DELIVERED.
                // DELIVERED is only set upon verified GOWA `message.ack` webhook.
                sqlx::query(
                    r#"
                    UPDATE notification_outbox
                    SET status = 'SENT',
                        attempts = attempts + 1,
                        published_at = NOW(),
                        locked_at = NULL,
                        last_error = NULL
                    WHERE id = $1
                    "#,
                )
                .bind(id)
                .execute(pool)
                .await?;

                sqlx::query(
                    r#"
                    INSERT INTO notification_logs
                        (outbox_id, outlet_id, provider, provider_message_id, recipient, message_type, delivery_status)
                    VALUES ($1, $2, 'GOWA', $3, $4, $5, 'SENT')
                    "#,
                )
                .bind(id)
                .bind(outlet_id)
                .bind(res.message_id.as_deref())
                .bind(&recipient)
                .bind(&event_type)
                .execute(pool)
                .await?;

                tracing::info!(
                    outbox_id = %id,
                    outlet_id = %outlet_id,
                    event_type = %event_type,
                    "WhatsApp notification SENT via GOWA (awaiting ack for DELIVERED)"
                );
            }
            Err(err_msg) => {
                mark_delivery_failed(
                    pool,
                    id,
                    outlet_id,
                    &recipient,
                    &event_type,
                    attempts + 1,
                    max_attempts,
                    &err_msg,
                    "SEND_ERROR",
                )
                .await?;
            }
        }
    }

    Ok(count)
}

async fn mark_delivery_skipped(
    pool: &PgPool,
    outbox_id: Uuid,
    outlet_id: Uuid,
    recipient: &str,
    event_type: &str,
    code: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE notification_outbox SET status = 'DEAD_LETTER', locked_at = NULL, last_error = $2 WHERE id = $1",
    )
    .bind(outbox_id)
    .bind(code)
    .execute(pool)
    .await?;
    sqlx::query(
        r#"
        INSERT INTO notification_logs
            (outbox_id, outlet_id, provider, recipient, message_type, delivery_status, error_code)
        VALUES ($1, $2, 'GOWA', $3, $4, 'SKIPPED', $5)
        "#,
    )
    .bind(outbox_id)
    .bind(outlet_id)
    .bind(recipient)
    .bind(event_type)
    .bind(code)
    .execute(pool)
    .await?;
    Ok(())
}

async fn mark_delivery_failed(
    pool: &PgPool,
    outbox_id: Uuid,
    outlet_id: Uuid,
    recipient: &str,
    event_type: &str,
    next_attempts: i32,
    max_attempts: i32,
    err_msg: &str,
    error_code: &str,
) -> Result<(), sqlx::Error> {
    let next_status = next_failure_status(next_attempts, max_attempts);
    let backoff_secs = compute_backoff_secs(next_attempts) as i64;
    let next_at = Utc::now() + chrono::Duration::seconds(backoff_secs);
    let truncated: String = err_msg.chars().take(400).collect();

    sqlx::query(
        r#"
        UPDATE notification_outbox
        SET status = $2,
            attempts = $3,
            next_attempt_at = $4,
            locked_at = NULL,
            last_error = $5
        WHERE id = $1
        "#,
    )
    .bind(outbox_id)
    .bind(next_status)
    .bind(next_attempts)
    .bind(next_at)
    .bind(&truncated)
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO notification_logs
            (outbox_id, outlet_id, provider, recipient, message_type, delivery_status, error_code)
        VALUES ($1, $2, 'GOWA', $3, $4, 'FAILED', $5)
        "#,
    )
    .bind(outbox_id)
    .bind(outlet_id)
    .bind(recipient)
    .bind(event_type)
    .bind(error_code)
    .execute(pool)
    .await?;

    tracing::warn!(
        outbox_id = %outbox_id,
        outlet_id = %outlet_id,
        status = %next_status,
        attempt = next_attempts,
        max_attempts = max_attempts,
        retry_in_secs = backoff_secs,
        "WhatsApp notification delivery failed"
    );
    Ok(())
}

/// Long-running isolated notification worker with stale-lock recovery and graceful shutdown.
pub async fn run_notification_worker(
    pool: PgPool,
    gowa: GowaClient,
    poll_interval_ms: u64,
    mut shutdown: watch::Receiver<bool>,
) {
    if let Ok(recovered) = recover_stale_processing_locks(&pool).await {
        if recovered > 0 {
            tracing::info!(recovered, "Recovered stale notification PROCESSING locks");
        }
    }

    let interval = Duration::from_millis(poll_interval_ms.max(500));
    loop {
        if let Err(e) = process_due_notifications(&pool, &gowa).await {
            tracing::warn!(error = %e, "Notification worker batch error");
        }
        tokio::select! {
            _ = tokio::time::sleep(interval) => {}
            _ = shutdown.changed() => {
                if *shutdown.borrow() {
                    tracing::info!("Notification worker shutting down gracefully");
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_normalize_phone_id() {
        assert_eq!(normalize_phone("0812-3456-7890"), Some("6281234567890".to_string()));
        assert_eq!(normalize_phone("+62 812 3456 7890"), Some("6281234567890".to_string()));
        assert_eq!(normalize_phone("123"), None);
    }

    #[test]
    fn test_backoff_and_dead_letter() {
        let d1 = compute_backoff_secs(1);
        let d4 = compute_backoff_secs(4);
        assert!(d1 >= 1 && d1 <= 2);
        assert!(d4 >= 4 && d4 <= 8);
        assert_eq!(compute_backoff_secs(20) <= 60, true);
        assert_eq!(next_failure_status(4, 5), "FAILED");
        assert_eq!(next_failure_status(5, 5), "DEAD_LETTER");
    }

    #[test]
    fn test_render_message_templates() {
        let msg = render_message_template(
            "PAYMENT_SUCCESS",
            &json!({ "outlet_name": "Kopi Senja", "order_number": "ORD-1", "total_amount": "50000" }),
        )
        .unwrap();
        assert!(msg.contains("ORD-1"));
        assert!(msg.contains("50000"));
        assert!(render_message_template("UNKNOWN", &json!({})).is_err());
    }

    #[test]
    fn test_gowa_v10_signature_and_timestamp() {
        let secret = "test_gowa_secret_1234567890";
        let ts = "1766200000";
        let body = r#"{"event":"message.ack","payload":{"ids":["msg-1"]}}"#;

        let mut mac_ts = HmacSha256::new_from_slice(secret.as_bytes()).unwrap();
        mac_ts.update(format!("{ts}.{body}").as_bytes());
        let sig_ts = format!("sha256={}", hex::encode(mac_ts.finalize().into_bytes()));

        assert!(verify_gowa_timestamp_signature(secret, ts, body, &sig_ts));
        assert!(!verify_gowa_timestamp_signature(secret, ts, body, "sha256=deadbeef"));
        assert!(verify_gowa_timestamp(ts, 1766200100, 300).is_ok());
        assert!(verify_gowa_timestamp(ts, 1766200500, 300).is_err());

        let mut mac_b = HmacSha256::new_from_slice(secret.as_bytes()).unwrap();
        mac_b.update(body.as_bytes());
        let sig_b = format!("sha256={}", hex::encode(mac_b.finalize().into_bytes()));
        assert!(verify_gowa_body_signature(secret, body, &sig_b));
    }
}
