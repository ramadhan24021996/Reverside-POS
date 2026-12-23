use crate::config::Config;
use crate::error::AppResult;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use chrono::Utc;
use hmac::{Hmac, Mac};
use rand::Rng;
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Postgres, Row, Transaction};
use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};
use std::time::{Duration, Instant};
use tokio::sync::watch;
use uuid::Uuid;

static CONFIGURED_MAX_ATTEMPTS: AtomicI32 = AtomicI32::new(crate::config::DEFAULT_GOWA_MAX_ATTEMPTS);

/// Configure canonical retry limit once at startup from `Config::gowa_max_attempts` (H-05).
pub fn configure_max_attempts(max_attempts: i32) {
    CONFIGURED_MAX_ATTEMPTS.store(
        crate::config::clamp_gowa_max_attempts(max_attempts),
        Ordering::Relaxed,
    );
}

/// Canonical retry limit shared by `pos_hub.rs`, `inventory.rs`, and `integrations.rs` (H-05).
pub fn configured_max_attempts() -> i32 {
    CONFIGURED_MAX_ATTEMPTS.load(Ordering::Relaxed)
}

type HmacSha256 = Hmac<Sha256>;

pub const VALID_EVENTS: [&str; 5] = [
    "ORDER_CREATED",
    "PAYMENT_SUCCESS",
    "ORDER_READY",
    "RECEIPT_ISSUED",
    "LOW_STOCK",
];

pub const MAX_ACK_IDS_PER_EVENT: usize = 100;
pub const MAX_WEBHOOK_REQUEST_ID_LEN: usize = 120;
pub const MAX_WEBHOOK_BODY_BYTES: usize = 256 * 1024; // 256 KB
pub const MAX_DEVICE_ID_LEN: usize = 80;

pub const DEVICE_LIFECYCLE_EVENTS: [&str; 5] = [
    "device.connected",
    "device.disconnected",
    "device.paired",
    "device.logged_out",
    "device.temporary_ban",
];

/// Returns true for GOWA device lifecycle events that may omit `device_jid`
/// when no JID is currently bound (e.g. `device.disconnected`, pre-save `device.paired`,
/// or `device.logged_out`).
pub fn is_device_lifecycle_event(event_name: &str) -> bool {
    DEVICE_LIFECYCLE_EVENTS.contains(&event_name.trim())
}

/// Validate a GOWA slot `device_id` (bounded safe identifier, no path traversal or whitespace).
pub fn validate_device_id(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_DEVICE_ID_LEN {
        return None;
    }
    if trimmed.contains("..") {
        return None;
    }
    if !trimmed
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b':'))
    {
        return None;
    }
    Some(trimmed.to_string())
}

/// Deterministic identity extracted from an inbound GOWA webhook payload (M-03).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebhookDeviceIdentity {
    ByJid {
        device_jid: String,
        expected_device_id: Option<String>,
    },
    ByDeviceId {
        device_id: String,
    },
}

impl WebhookDeviceIdentity {
    /// Deterministic key string used for replay fingerprinting.
    pub fn fingerprint_key(&self) -> String {
        match self {
            Self::ByJid { device_jid, .. } => device_jid.clone(),
            Self::ByDeviceId { device_id } => format!("device_id:{device_id}"),
        }
    }
}

/// Resolve how an inbound GOWA webhook payload must be mapped to a registered outlet device.
/// - If `device_jid` is present and non-empty: normalize and resolve by unique `device_jid`
///   (and cross-check `device_id` when also supplied on device lifecycle events).
/// - If `device_jid` is absent/empty:
///   - Only permitted for device lifecycle events (`device.connected`, `device.disconnected`,
///     `device.paired`, `device.logged_out`, `device.temporary_ban`), requiring a valid `device_id`.
///   - Non-device events (e.g. `message.ack`, `message`) strictly require `device_jid`.
pub fn resolve_webhook_device_identity(
    event_name: &str,
    payload: &Value,
) -> Result<WebhookDeviceIdentity, &'static str> {
    let raw_jid = payload
        .get("device_jid")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let raw_device_id = payload
        .get("device_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let validated_device_id = match raw_device_id {
        Some(raw) => Some(
            validate_device_id(raw)
                .ok_or("Format device_id tidak valid")?,
        ),
        None => None,
    };

    if let Some(jid) = raw_jid {
        let norm_jid = normalize_device_jid(jid).ok_or("Format device_jid tidak valid")?;
        return Ok(WebhookDeviceIdentity::ByJid {
            device_jid: norm_jid,
            expected_device_id: validated_device_id,
        });
    }

    if is_device_lifecycle_event(event_name) {
        let device_id = validated_device_id
            .ok_or("Field device_jid atau device_id wajib ada pada event device.*")?;
        return Ok(WebhookDeviceIdentity::ByDeviceId { device_id });
    }

    Err("Field device_jid wajib ada pada payload event ini")
}

/// Lightweight runtime observability counters (GOWA-017, §15).
#[derive(Default)]
pub struct IntegrationMetrics {
    pub webhook_received: AtomicU64,
    pub webhook_rejected: AtomicU64,
    pub webhook_duplicate: AtomicU64,
    pub webhook_processing_failed: AtomicU64,
    pub worker_recovery_count: AtomicU64,
    pub last_gowa_latency_ms: AtomicU64,
}

impl IntegrationMetrics {
    pub fn snapshot(&self) -> Value {
        serde_json::json!({
            "webhook_received": self.webhook_received.load(Ordering::Relaxed),
            "webhook_rejected": self.webhook_rejected.load(Ordering::Relaxed),
            "webhook_duplicate": self.webhook_duplicate.load(Ordering::Relaxed),
            "webhook_processing_failed": self.webhook_processing_failed.load(Ordering::Relaxed),
            "worker_recovery_count": self.worker_recovery_count.load(Ordering::Relaxed),
            "last_gowa_latency_ms": self.last_gowa_latency_ms.load(Ordering::Relaxed),
        })
    }
}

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

/// Normalize a WhatsApp device JID (`628xxx:1@s.whatsapp.net` -> `628xxx@s.whatsapp.net`).
/// Keeps server suffix intact and strips linked-device AD suffix `:N` for deterministic lookup (GOWA-001).
pub fn normalize_device_jid(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let (user_part, server_part) = trimmed.split_once('@')?;
    if user_part.is_empty() || server_part.is_empty() || server_part.contains(' ') {
        return None;
    }
    let bare_user = user_part.split(':').next().unwrap_or(user_part).trim();
    if bare_user.is_empty() || !bare_user.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_') {
        return None;
    }
    Some(format!("{bare_user}@{}", server_part.to_lowercase()))
}

/// Validate `X-Webhook-Request-Id` header (printable ASCII, bounded length).
pub fn validate_request_id(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_WEBHOOK_REQUEST_ID_LEN {
        return None;
    }
    if !trimmed.bytes().all(|b| (0x21..=0x7E).contains(&b)) {
        return None;
    }
    Some(trimmed.to_string())
}

/// Compute a deterministic SHA-256 fingerprint for replay defense-in-depth (GOWA-007).
pub fn compute_event_fingerprint(
    event_name: &str,
    device_jid: &str,
    timestamp_header: &str,
    raw_body: &str,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(event_name.as_bytes());
    hasher.update(b"|");
    hasher.update(device_jid.as_bytes());
    hasher.update(b"|");
    hasher.update(timestamp_header.trim().as_bytes());
    hasher.update(b"|");
    hasher.update(raw_body.as_bytes());
    hex::encode(hasher.finalize())
}

/// Explicit receipt type classification matching GOWA `event_receipt.go` (GOWA-004).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceiptType {
    Delivered,
    Read,
    ReadSelf,
    Played,
    Unknown,
}

impl ReceiptType {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_lowercase().as_str() {
            "delivered" => Self::Delivered,
            "read" => Self::Read,
            "read-self" | "readself" => Self::ReadSelf,
            "played" => Self::Played,
            _ => Self::Unknown,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Delivered => "delivered",
            Self::Read => "read",
            Self::ReadSelf => "read-self",
            Self::Played => "played",
            Self::Unknown => "unknown",
        }
    }

    /// Strict monotonic precedence order (H-03):
    /// `unknown` (0) < `delivered` (1) < `read-self` (2) < `read` (3) < `played` (4).
    /// Prevents late `read`/`read-self`/`delivered` events from overwriting a higher receipt status.
    pub fn rank(&self) -> u8 {
        match self {
            Self::Unknown => 0,
            Self::Delivered => 1,
            Self::ReadSelf => 2,
            Self::Read => 3,
            Self::Played => 4,
        }
    }

    pub fn can_advance_from(&self, current_raw: Option<&str>) -> bool {
        let current = current_raw.map(Self::parse).unwrap_or(Self::Unknown);
        self.rank() > current.rank()
    }
}

/// Extract valid non-empty trimmed message IDs from a `message.ack` `payload.ids` array (H-02).
/// Never fabricates synthetic IDs.
pub fn extract_valid_ack_ids(ids: &[Value]) -> Result<Vec<String>, &'static str> {
    if ids.len() > MAX_ACK_IDS_PER_EVENT {
        return Err("TOO_MANY_ACK_IDS: melebihi batas maksimum per event");
    }
    let cleaned: Vec<String> = ids
        .iter()
        .filter_map(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();
    if cleaned.is_empty() {
        return Err("EMPTY_ACK_IDS: payload.ids tidak mengandung message ID yang valid");
    }
    Ok(cleaned)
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

/// Determine next inbox status after a processing failure.
pub fn next_inbox_failure_status(attempts_after: i32, max_attempts: i32) -> &'static str {
    if attempts_after >= max_attempts.max(1) {
        "DEAD_LETTER"
    } else {
        "RETRY"
    }
}

/// Overflow-safe timestamp verification against replay tolerance (GOWA-016).
pub fn verify_gowa_timestamp(ts_header: &str, now_unix: i64, tolerance_secs: i64) -> Result<i64, &'static str> {
    let ts: i64 = ts_header.trim().parse().map_err(|_| "Timestamp webhook bukan angka valid")?;
    if ts <= 0 {
        return Err("Timestamp webhook tidak boleh negatif atau nol");
    }
    let tol: u64 = tolerance_secs.max(1) as u64;
    let diff: u64 = now_unix.abs_diff(ts);
    if diff > tol {
        return Err("Timestamp webhook kedaluwarsa (di luar toleransi replay)");
    }
    Ok(ts)
}

/// Verify HMAC-SHA256 hex digest using constant-time comparison (optionally prefixed with `sha256=`).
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
/// `sha256=HMAC_SHA256("<timestamp>.<body>", secret)` (from `src/infrastructure/whatsapp/webhook.go`).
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

/// Validate a GOWA `POST /send/message` JSON response strictly (GOWA-009, GOWA-010).
/// NEVER uses human-readable `results.status` text as a status enum or defaults missing `message_id` to `SENT`.
pub fn parse_gowa_send_response(body: &Value) -> Result<String, &'static str> {
    let msg_id = body
        .get("results")
        .and_then(|r| r.get("message_id"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    msg_id
        .map(|s| s.to_string())
        .ok_or("MISSING_MESSAGE_ID: GOWA tidak mengembalikan results.message_id yang valid")
}

/// Render human-readable Bahasa Indonesia message template for each POS notification event.
pub fn render_message_template(event_type: &str, payload: &Value) -> Result<String, &'static str> {
    if !VALID_EVENTS.contains(&event_type) {
        return Err("Tipe event notifikasi tidak dikenal");
    }
    let order_no = payload.get("order_number").and_then(|v| v.as_str()).unwrap_or("-");
    let outlet = payload.get("outlet_name").and_then(|v| v.as_str()).unwrap_or("Reverside POS");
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

    let cfg = sqlx::query(
        "SELECT device_id, enabled, events_enabled FROM whatsapp_device_configs WHERE outlet_id = $1",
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
    let device_id: String = c.get("device_id");
    let events_enabled: Value = c.get("events_enabled");
    if !events_enabled.get(event_type).and_then(|v| v.as_bool()).unwrap_or(false) {
        return Ok(false);
    }

    let res = sqlx::query(
        r#"
        INSERT INTO notification_outbox
            (event_id, outlet_id, device_id, event_type, recipient, payload, status, attempts, max_attempts, next_attempt_at)
        VALUES ($1, $2, $3, $4, $5, $6, 'PENDING', 0, $7, NOW())
        ON CONFLICT (event_id) DO NOTHING
        "#,
    )
    .bind(event_id)
    .bind(outlet_id)
    .bind(&device_id)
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
    pub message_id: String,
    pub latency_ms: u64,
}

#[derive(Debug)]
pub struct GowaSendError {
    pub code: &'static str,
    pub message: String,
    pub retryable: bool,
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

    /// Request a short-lived QR code image from GOWA `/devices/{device_id}/login` and return as a data URL.
    /// Never exposes `GOWA_BASE_URL` or `GOWA_BASIC_AUTH` to the browser.
    pub async fn fetch_login_qr(&self, device_id: &str) -> Result<(String, u64), String> {
        if !self.is_configured() {
            return Err("GOWA_BASE_URL belum dikonfigurasi".to_string());
        }
        let device_id = validate_device_id(device_id)
            .ok_or_else(|| "Device ID GOWA tidak valid".to_string())?;
        let login_url = format!("{}/devices/{}/login", self.base_url, device_id);
        let resp = self
            .apply_auth(self.http.get(&login_url).header("X-Device-Id", &device_id))
            .send()
            .await
            .map_err(|e| format!("Gagal meminta QR pairing GOWA: {e}"))?;
        let status = resp.status();
        let body: Value = resp
            .json()
            .await
            .map_err(|e| format!("Respons QR GOWA tidak valid: {e}"))?;
        if !status.is_success() {
            let msg = body
                .get("message")
                .and_then(|v| v.as_str())
                .unwrap_or("Gagal meminta QR pairing");
            return Err(format!("GOWA HTTP {}: {msg}", status.as_u16()));
        }

        let qr_link = body
            .pointer("/results/qr_link")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "QR link tidak tersedia (kemungkinan device sudah login)".to_string())?;
        let qr_duration = body
            .pointer("/results/qr_duration")
            .and_then(|v| v.as_u64())
            .unwrap_or(30);

        // Extract path only and enforce `/statics/qrcode/` prefix to avoid SSRF via untrusted URLs
        let qr_path = if let Some(idx) = qr_link.find("/statics/qrcode/") {
            &qr_link[idx..]
        } else {
            return Err("Path QR GOWA tidak sesuai pola yang diizinkan".to_string());
        };
        if qr_path.contains("..") || qr_path.contains('?') || qr_path.contains('#') {
            return Err("Path QR GOWA mengandung karakter tidak valid".to_string());
        }

        let img_url = format!("{}{}", self.base_url, qr_path);
        let img_resp = self
            .apply_auth(self.http.get(&img_url))
            .send()
            .await
            .map_err(|e| format!("Gagal mengunduh gambar QR GOWA: {e}"))?;
        if !img_resp.status().is_success() {
            return Err(format!("Gagal mengunduh gambar QR (HTTP {})", img_resp.status().as_u16()));
        }
        let bytes = img_resp
            .bytes()
            .await
            .map_err(|e| format!("Gagal membaca byte QR: {e}"))?;
        if bytes.is_empty() || bytes.len() > 512 * 1024 {
            return Err("Ukuran gambar QR tidak valid".to_string());
        }

        let data_url = format!("data:image/png;base64,{}", BASE64.encode(&bytes));
        Ok((data_url, qr_duration))
    }

    /// Send text message via GOWA v10.7.0 `POST /send/message`.
    /// Validates HTTP status, JSON schema, and mandatory non-empty `results.message_id` (GOWA-009, GOWA-010).
    pub async fn send_text(
        &self,
        device_id: &str,
        phone: &str,
        message: &str,
        idempotency_key: &str,
    ) -> Result<GowaSendResult, GowaSendError> {
        if !self.is_configured() {
            return Err(GowaSendError {
                code: "NOT_CONFIGURED",
                message: "GOWA_BASE_URL belum dikonfigurasi".to_string(),
                retryable: true,
            });
        }
        let start = Instant::now();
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
        let resp = rb.send().await.map_err(|e| GowaSendError {
            code: if e.is_timeout() { "TIMEOUT_UNCERTAIN" } else { "NETWORK_ERROR" },
            message: format!("Koneksi/timeout ke GOWA gagal: {e}"),
            retryable: true,
        })?;
        let latency_ms = start.elapsed().as_millis() as u64;
        let status = resp.status();
        let raw_text = resp.text().await.map_err(|e| GowaSendError {
            code: "INVALID_RESPONSE_BODY",
            message: format!("Gagal membaca response GOWA: {e}"),
            retryable: true,
        })?;

        let body: Value = serde_json::from_str(&raw_text).map_err(|_| GowaSendError {
            code: "INVALID_RESPONSE_JSON",
            message: format!("HTTP {} bukan JSON valid dari GOWA", status.as_u16()),
            retryable: status.is_server_error(),
        })?;

        if !status.is_success() {
            let code_str = body.get("code").and_then(|v| v.as_str()).unwrap_or("GOWA_ERROR");
            let msg = body.get("message").and_then(|v| v.as_str()).unwrap_or("request gagal");
            let (err_code, retryable) = match status.as_u16() {
                401 => ("AUTH_ERROR", false),
                403 => ("FORBIDDEN", false),
                400 | 422 => ("INVALID_PAYLOAD", false),
                429 => ("RATE_LIMITED", true),
                500..=599 => ("GOWA_SERVER_ERROR", true),
                _ => ("HTTP_ERROR", true),
            };
            return Err(GowaSendError {
                code: err_code,
                message: format!("HTTP {} [{code_str}]: {msg}", status.as_u16()),
                retryable,
            });
        }

        let message_id = parse_gowa_send_response(&body).map_err(|msg| GowaSendError {
            code: "MISSING_MESSAGE_ID",
            message: msg.to_string(),
            // Do NOT blindly resend without checking idempotency / reconciling
            retryable: false,
        })?;

        Ok(GowaSendResult {
            message_id,
            latency_ms,
        })
    }
}

/// Recover stale `PROCESSING` locks for BOTH outbox and webhook inbox periodically (GOWA-012).
pub async fn recover_stale_processing_locks(pool: &PgPool) -> Result<u64, sqlx::Error> {
    let outbox_res = sqlx::query(
        r#"
        UPDATE notification_outbox
        SET status = 'FAILED',
            locked_at = NULL,
            last_error = COALESCE(last_error, 'Recovered from stale PROCESSING lock'),
            next_attempt_at = NOW()
        WHERE status = 'PROCESSING'
          AND locked_at < NOW() - INTERVAL '2 minutes'
        "#,
    )
    .execute(pool)
    .await?;

    let inbox_res = sqlx::query(
        r#"
        UPDATE whatsapp_webhook_inbox
        SET processing_status = 'RETRY',
            locked_at = NULL,
            last_error = COALESCE(last_error, 'Recovered from stale inbox PROCESSING lock'),
            next_attempt_at = NOW(),
            updated_at = NOW()
        WHERE processing_status = 'PROCESSING'
          AND locked_at < NOW() - INTERVAL '2 minutes'
        "#,
    )
    .execute(pool)
    .await?;

    Ok(outbox_res.rows_affected() + inbox_res.rows_affected())
}

/// Atomically persist `SENT` state across `notification_outbox` and `notification_logs` (GOWA-011).
async fn persist_sent_atomic(
    pool: &PgPool,
    outbox_id: Uuid,
    outlet_id: Uuid,
    device_id: &str,
    recipient: &str,
    event_type: &str,
    provider_message_id: &str,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        r#"
        UPDATE notification_outbox
        SET status = 'SENT',
            device_id = $2,
            attempts = attempts + 1,
            published_at = NOW(),
            locked_at = NULL,
            last_error = NULL
        WHERE id = $1
        "#,
    )
    .bind(outbox_id)
    .bind(device_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO notification_logs
            (outbox_id, outlet_id, device_id, provider, provider_message_id, recipient, message_type, delivery_status)
        VALUES ($1, $2, $3, 'GOWA', $4, $5, $6, 'SENT')
        "#,
    )
    .bind(outbox_id)
    .bind(outlet_id)
    .bind(device_id)
    .bind(provider_message_id)
    .bind(recipient)
    .bind(event_type)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(())
}

/// Claim and process a batch of due `notification_outbox` records.
pub async fn process_due_notifications(
    pool: &PgPool,
    gowa: &GowaClient,
    metrics: &IntegrationMetrics,
) -> Result<usize, sqlx::Error> {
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

        let dev_id = match device_id {
            Some(ref d) if !d.trim().is_empty() => d.clone(),
            _ => {
                mark_delivery_skipped(pool, id, outlet_id, "unknown", &recipient, &event_type, "MISSING_DEVICE_CONFIG").await?;
                continue;
            }
        };

        if !enabled {
            mark_delivery_skipped(pool, id, outlet_id, &dev_id, &recipient, &event_type, "DISABLED").await?;
            continue;
        }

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
                    &dev_id,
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
                mark_delivery_failed(pool, id, outlet_id, &dev_id, &recipient, &event_type, attempts + 1, max_attempts, e, "TEMPLATE_ERROR", false).await?;
                continue;
            }
        };

        // GOWA-013: always reuse stable `event_id` as Idempotency-Key across retries
        match gowa.send_text(&dev_id, &recipient, &message, &event_id).await {
            Ok(res) => {
                metrics.last_gowa_latency_ms.store(res.latency_ms, Ordering::Relaxed);
                if let Err(db_err) = persist_sent_atomic(
                    pool,
                    id,
                    outlet_id,
                    &dev_id,
                    &recipient,
                    &event_type,
                    &res.message_id,
                )
                .await
                {
                    tracing::error!(
                        outbox_id = %id,
                        event_id = %event_id,
                        provider_message_id = %res.message_id,
                        error = %db_err,
                        "CRITICAL: GOWA accepted message but DB persist failed; keep event_id for idempotent reconciliation"
                    );
                    let _ = mark_delivery_failed(
                        pool,
                        id,
                        outlet_id,
                        &dev_id,
                        &recipient,
                        &event_type,
                        attempts + 1,
                        max_attempts,
                        "DB_PERSIST_AFTER_SEND: rekonsiliasi dibutuhkan",
                        "DB_PERSIST_AFTER_SEND",
                        true,
                    )
                    .await;
                    continue;
                }

                tracing::info!(
                    outbox_id = %id,
                    event_id = %event_id,
                    outlet_id = %outlet_id,
                    device_id = %dev_id,
                    provider_message_id = %res.message_id,
                    event_type = %event_type,
                    latency_ms = res.latency_ms,
                    "WhatsApp notification SENT via GOWA (awaiting verified ack)"
                );
            }
            Err(err) => {
                mark_delivery_failed(
                    pool,
                    id,
                    outlet_id,
                    &dev_id,
                    &recipient,
                    &event_type,
                    attempts + 1,
                    max_attempts,
                    &err.message,
                    err.code,
                    err.retryable,
                )
                .await?;
            }
        }
    }

    Ok(count)
}

/// Process durable `whatsapp_webhook_inbox` rows inside atomic transactions (GOWA-001, 002, 004, 005, 006, 017).
pub async fn process_due_webhook_inbox(
    pool: &PgPool,
    metrics: &IntegrationMetrics,
) -> Result<usize, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let rows = sqlx::query(
        r#"
        SELECT id, request_id, outlet_id, device_id, event_name, payload, attempts, max_attempts
        FROM whatsapp_webhook_inbox
        WHERE processing_status IN ('RECEIVED', 'RETRY')
          AND next_attempt_at <= NOW()
        ORDER BY received_at ASC
        LIMIT 20
        FOR UPDATE SKIP LOCKED
        "#,
    )
    .fetch_all(&mut *tx)
    .await?;

    let mut claimed = Vec::with_capacity(rows.len());
    for r in rows {
        let id: Uuid = r.get("id");
        sqlx::query(
            "UPDATE whatsapp_webhook_inbox SET processing_status = 'PROCESSING', locked_at = NOW(), updated_at = NOW() WHERE id = $1",
        )
        .bind(id)
        .execute(&mut *tx)
        .await?;
        claimed.push(r);
    }
    tx.commit().await?;

    let count = claimed.len();
    for r in claimed {
        let inbox_id: Uuid = r.get("id");
        let request_id: String = r.get("request_id");
        let outlet_id: Option<Uuid> = r.get("outlet_id");
        let device_id: Option<String> = r.get("device_id");
        let event_name: String = r.get("event_name");
        let payload: Value = r.get("payload");
        let attempts: i32 = r.get("attempts");
        let max_attempts: i32 = r.get("max_attempts");

        if let Err(err_msg) = apply_inbox_event_tx(pool, inbox_id, &request_id, outlet_id, device_id.as_deref(), &event_name, &payload).await {
            metrics.webhook_processing_failed.fetch_add(1, Ordering::Relaxed);
            let next_attempts = attempts + 1;
            let next_status = next_inbox_failure_status(next_attempts, max_attempts);
            let backoff = compute_backoff_secs(next_attempts) as i64;
            let next_at = Utc::now() + chrono::Duration::seconds(backoff);
            let truncated: String = err_msg.chars().take(400).collect();

            sqlx::query(
                r#"
                UPDATE whatsapp_webhook_inbox
                SET processing_status = $2,
                    attempts = $3,
                    next_attempt_at = $4,
                    locked_at = NULL,
                    last_error = $5,
                    updated_at = NOW()
                WHERE id = $1
                "#,
            )
            .bind(inbox_id)
            .bind(next_status)
            .bind(next_attempts)
            .bind(next_at)
            .bind(&truncated)
            .execute(pool)
            .await?;

            tracing::warn!(
                inbox_id = %inbox_id,
                request_id = %request_id,
                event_name = %event_name,
                status = %next_status,
                attempt = next_attempts,
                "Webhook inbox processing failed"
            );
        }
    }

    Ok(count)
}

async fn apply_inbox_event_tx(
    pool: &PgPool,
    inbox_id: Uuid,
    request_id: &str,
    outlet_id: Option<Uuid>,
    device_id: Option<&str>,
    event_name: &str,
    payload: &Value,
) -> Result<(), String> {
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;
    let mut receipt_type_str: Option<String> = None;

    if event_name == "message.ack" {
        // GOWA-002: NEVER allow wildcard update when outlet_id is unknown!
        let oid = outlet_id.ok_or_else(|| "UNKNOWN_OUTLET: device_jid tidak terpetakan ke outlet mana pun".to_string())?;
        let dev = device_id.ok_or_else(|| "UNKNOWN_DEVICE: device_id tidak ditemukan".to_string())?;

        let inner = payload
            .get("payload")
            .ok_or_else(|| "INVALID_ACK_PAYLOAD: field payload hilang".to_string())?;

        let rt_raw = inner
            .get("receipt_type")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");
        let rt = ReceiptType::parse(rt_raw);
        receipt_type_str = Some(rt.as_str().to_string());

        let ids_arr = inner
            .get("ids")
            .and_then(|v| v.as_array())
            .ok_or_else(|| "INVALID_ACK_IDS: payload.ids harus berupa array".to_string())?;

        let valid_ids = extract_valid_ack_ids(ids_arr).map_err(|e| e.to_string())?;

        // Only update known receipt types; unknown leaves status intact (§7.2)
        if rt != ReceiptType::Unknown {
            for msg_id in valid_ids {
                // Strict outlet + device scoped monotonic update (H-03: never downgrade played -> read -> read-self -> delivered)
                let outbox_ids: Vec<Uuid> = match rt {
                    ReceiptType::Delivered => sqlx::query_scalar(
                        r#"
                        UPDATE notification_logs
                        SET delivery_status = 'DELIVERED',
                            receipt_type = COALESCE(receipt_type, 'delivered'),
                            delivered_at = COALESCE(delivered_at, NOW()),
                            updated_at = NOW()
                        WHERE provider_message_id = $1
                          AND outlet_id = $2
                          AND device_id = $3
                          AND delivery_status IN ('SENT', 'DELIVERED')
                        RETURNING outbox_id
                        "#,
                    )
                    .bind(&msg_id)
                    .bind(oid)
                    .bind(dev)
                    .fetch_all(&mut *tx)
                    .await
                    .map_err(|e| e.to_string())?,
                    ReceiptType::Read | ReceiptType::ReadSelf => sqlx::query_scalar(
                        r#"
                        UPDATE notification_logs
                        SET delivery_status = 'DELIVERED',
                            receipt_type = CASE
                                WHEN receipt_type = 'played' THEN 'played'
                                WHEN receipt_type = 'read' AND $4 = 'read-self' THEN 'read'
                                ELSE $4
                            END,
                            delivered_at = COALESCE(delivered_at, NOW()),
                            read_at = COALESCE(read_at, NOW()),
                            updated_at = NOW()
                        WHERE provider_message_id = $1
                          AND outlet_id = $2
                          AND device_id = $3
                          AND delivery_status IN ('SENT', 'DELIVERED')
                        RETURNING outbox_id
                        "#,
                    )
                    .bind(&msg_id)
                    .bind(oid)
                    .bind(dev)
                    .bind(rt.as_str())
                    .fetch_all(&mut *tx)
                    .await
                    .map_err(|e| e.to_string())?,
                    ReceiptType::Played => sqlx::query_scalar(
                        r#"
                        UPDATE notification_logs
                        SET delivery_status = 'DELIVERED',
                            receipt_type = 'played',
                            delivered_at = COALESCE(delivered_at, NOW()),
                            played_at = COALESCE(played_at, NOW()),
                            updated_at = NOW()
                        WHERE provider_message_id = $1
                          AND outlet_id = $2
                          AND device_id = $3
                          AND delivery_status IN ('SENT', 'DELIVERED')
                        RETURNING outbox_id
                        "#,
                    )
                    .bind(&msg_id)
                    .bind(oid)
                    .bind(dev)
                    .fetch_all(&mut *tx)
                    .await
                    .map_err(|e| e.to_string())?,
                    ReceiptType::Unknown => Vec::new(),
                };

                for outbox_id in outbox_ids {
                    match rt {
                        ReceiptType::Delivered => {
                            sqlx::query(
                                r#"
                                UPDATE notification_outbox
                                SET status = 'DELIVERED',
                                    last_receipt_type = COALESCE(last_receipt_type, 'delivered'),
                                    delivered_at = COALESCE(delivered_at, NOW())
                                WHERE id = $1 AND outlet_id = $2 AND status IN ('SENT', 'DELIVERED')
                                "#,
                            )
                            .bind(outbox_id)
                            .bind(oid)
                            .execute(&mut *tx)
                            .await
                            .map_err(|e| e.to_string())?;
                        }
                        ReceiptType::Read | ReceiptType::ReadSelf => {
                            sqlx::query(
                                r#"
                                UPDATE notification_outbox
                                SET status = 'DELIVERED',
                                    last_receipt_type = CASE
                                        WHEN last_receipt_type = 'played' THEN 'played'
                                        WHEN last_receipt_type = 'read' AND $3 = 'read-self' THEN 'read'
                                        ELSE $3
                                    END,
                                    delivered_at = COALESCE(delivered_at, NOW()),
                                    read_at = COALESCE(read_at, NOW())
                                WHERE id = $1 AND outlet_id = $2 AND status IN ('SENT', 'DELIVERED')
                                "#,
                            )
                            .bind(outbox_id)
                            .bind(oid)
                            .bind(rt.as_str())
                            .execute(&mut *tx)
                            .await
                            .map_err(|e| e.to_string())?;
                        }
                        ReceiptType::Played => {
                            sqlx::query(
                                r#"
                                UPDATE notification_outbox
                                SET status = 'DELIVERED',
                                    last_receipt_type = 'played',
                                    delivered_at = COALESCE(delivered_at, NOW()),
                                    played_at = COALESCE(played_at, NOW())
                                WHERE id = $1 AND outlet_id = $2 AND status IN ('SENT', 'DELIVERED')
                                "#,
                            )
                            .bind(outbox_id)
                            .bind(oid)
                            .execute(&mut *tx)
                            .await
                            .map_err(|e| e.to_string())?;
                        }
                        ReceiptType::Unknown => {}
                    }
                }

                tracing::info!(
                    request_id = %request_id,
                    outlet_id = %oid,
                    device_id = %dev,
                    provider_message_id = %msg_id,
                    receipt_type = %rt.as_str(),
                    "Processed message.ack receipt"
                );
            }
        }
    } else if is_device_lifecycle_event(event_name) {
        tracing::info!(
            request_id = %request_id,
            outlet_id = ?outlet_id,
            device_id = ?device_id,
            event_name = %event_name,
            "Processed GOWA device lifecycle event"
        );
    }

    sqlx::query(
        r#"
        UPDATE whatsapp_webhook_inbox
        SET processing_status = 'PROCESSED',
            receipt_type = COALESCE($2, receipt_type),
            attempts = attempts + 1,
            processed_at = NOW(),
            locked_at = NULL,
            last_error = NULL,
            updated_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(inbox_id)
    .bind(receipt_type_str.as_deref())
    .execute(&mut *tx)
    .await
    .map_err(|e| e.to_string())?;

    tx.commit().await.map_err(|e| e.to_string())?;
    Ok(())
}

async fn mark_delivery_skipped(
    pool: &PgPool,
    outbox_id: Uuid,
    outlet_id: Uuid,
    device_id: &str,
    recipient: &str,
    event_type: &str,
    code: &str,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        "UPDATE notification_outbox SET status = 'DEAD_LETTER', device_id = $2, locked_at = NULL, last_error = $3 WHERE id = $1",
    )
    .bind(outbox_id)
    .bind(device_id)
    .bind(code)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        r#"
        INSERT INTO notification_logs
            (outbox_id, outlet_id, device_id, provider, recipient, message_type, delivery_status, error_code)
        VALUES ($1, $2, $3, 'GOWA', $4, $5, 'SKIPPED', $6)
        "#,
    )
    .bind(outbox_id)
    .bind(outlet_id)
    .bind(device_id)
    .bind(recipient)
    .bind(event_type)
    .bind(code)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn mark_delivery_failed(
    pool: &PgPool,
    outbox_id: Uuid,
    outlet_id: Uuid,
    device_id: &str,
    recipient: &str,
    event_type: &str,
    next_attempts: i32,
    max_attempts: i32,
    err_msg: &str,
    error_code: &str,
    retryable: bool,
) -> Result<(), sqlx::Error> {
    let next_status = if retryable {
        next_failure_status(next_attempts, max_attempts)
    } else {
        "DEAD_LETTER"
    };
    let backoff_secs = compute_backoff_secs(next_attempts) as i64;
    let next_at = Utc::now() + chrono::Duration::seconds(backoff_secs);
    let truncated: String = err_msg.chars().take(400).collect();

    let mut tx = pool.begin().await?;
    sqlx::query(
        r#"
        UPDATE notification_outbox
        SET status = $2,
            device_id = $3,
            attempts = $4,
            next_attempt_at = $5,
            locked_at = NULL,
            last_error = $6
        WHERE id = $1
        "#,
    )
    .bind(outbox_id)
    .bind(next_status)
    .bind(device_id)
    .bind(next_attempts)
    .bind(next_at)
    .bind(&truncated)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO notification_logs
            (outbox_id, outlet_id, device_id, provider, recipient, message_type, delivery_status, error_code)
        VALUES ($1, $2, $3, 'GOWA', $4, $5, 'FAILED', $6)
        "#,
    )
    .bind(outbox_id)
    .bind(outlet_id)
    .bind(device_id)
    .bind(recipient)
    .bind(event_type)
    .bind(error_code)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    tracing::warn!(
        outbox_id = %outbox_id,
        outlet_id = %outlet_id,
        device_id = %device_id,
        status = %next_status,
        error_code = %error_code,
        attempt = next_attempts,
        max_attempts = max_attempts,
        retry_in_secs = backoff_secs,
        "WhatsApp notification delivery failed"
    );
    Ok(())
}

/// Long-running isolated notification + webhook inbox worker with periodic stale-lock recovery
/// and graceful shutdown (GOWA-005, GOWA-006, GOWA-012).
pub async fn run_notification_worker(
    pool: PgPool,
    gowa: GowaClient,
    metrics: std::sync::Arc<IntegrationMetrics>,
    poll_interval_ms: u64,
    mut shutdown: watch::Receiver<bool>,
) {
    let interval = Duration::from_millis(poll_interval_ms.max(500));
    let mut last_recovery = Instant::now() - Duration::from_secs(60);

    loop {
        // Periodic recovery every 30 seconds (not just at startup!)
        if last_recovery.elapsed() >= Duration::from_secs(30) {
            if let Ok(recovered) = recover_stale_processing_locks(&pool).await {
                if recovered > 0 {
                    metrics.worker_recovery_count.fetch_add(recovered, Ordering::Relaxed);
                    tracing::info!(recovered, "Recovered stale PROCESSING locks");
                }
            }
            last_recovery = Instant::now();
        }

        if let Err(e) = process_due_webhook_inbox(&pool, &metrics).await {
            tracing::warn!(error = %e, "Webhook inbox worker batch error");
        }
        if let Err(e) = process_due_notifications(&pool, &gowa, &metrics).await {
            tracing::warn!(error = %e, "Notification worker batch error");
        }

        tokio::select! {
            _ = tokio::time::sleep(interval) => {}
            _ = shutdown.changed() => {
                if *shutdown.borrow() {
                    tracing::info!("Notification & inbox worker shutting down gracefully");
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
    fn test_normalize_device_jid() {
        assert_eq!(
            normalize_device_jid("628123456789:1@s.whatsapp.net"),
            Some("628123456789@s.whatsapp.net".to_string())
        );
        assert_eq!(
            normalize_device_jid("628123456789@S.WHATSAPP.NET"),
            Some("628123456789@s.whatsapp.net".to_string())
        );
        assert_eq!(normalize_device_jid("not-a-jid"), None);
        assert_eq!(normalize_device_jid("@s.whatsapp.net"), None);
    }

    #[test]
    fn test_validate_request_id() {
        assert!(validate_request_id("550e8400-e29b-41d4-a716-446655440000").is_some());
        assert!(validate_request_id("").is_none());
        assert!(validate_request_id("bad id with spaces").is_none());
        assert!(validate_request_id(&"a".repeat(121)).is_none());
    }

    #[test]
    fn test_receipt_type_classification() {
        assert_eq!(ReceiptType::parse("delivered"), ReceiptType::Delivered);
        assert_eq!(ReceiptType::parse("read"), ReceiptType::Read);
        assert_eq!(ReceiptType::parse("read-self"), ReceiptType::ReadSelf);
        assert_eq!(ReceiptType::parse("played"), ReceiptType::Played);
        assert_eq!(ReceiptType::parse("weird"), ReceiptType::Unknown);
    }

    #[test]
    fn test_parse_gowa_send_response_requires_message_id() {
        let ok = json!({ "status": 200, "code": "SUCCESS", "results": { "message_id": "3EB0ABC", "status": "Message sent to 6281..." } });
        assert_eq!(parse_gowa_send_response(&ok), Ok("3EB0ABC".to_string()));

        let missing = json!({ "status": 200, "code": "SUCCESS", "results": { "status": "Message sent to 6281..." } });
        assert!(parse_gowa_send_response(&missing).is_err());

        let empty = json!({ "status": 200, "results": { "message_id": "   " } });
        assert!(parse_gowa_send_response(&empty).is_err());
    }

    #[test]
    fn test_backoff_and_dead_letter() {
        let d1 = compute_backoff_secs(1);
        let d4 = compute_backoff_secs(4);
        assert!((1..=2).contains(&d1));
        assert!((4..=8).contains(&d4));
        assert!(compute_backoff_secs(20) <= 60);
        assert_eq!(next_failure_status(4, 5), "FAILED");
        assert_eq!(next_failure_status(5, 5), "DEAD_LETTER");
        assert_eq!(next_inbox_failure_status(4, 5), "RETRY");
        assert_eq!(next_inbox_failure_status(5, 5), "DEAD_LETTER");
    }

    #[test]
    fn test_timestamp_overflow_safe() {
        assert!(verify_gowa_timestamp("1766200000", 1766200100, 300).is_ok());
        assert!(verify_gowa_timestamp("1766200200", 1766200000, 300).is_ok());
        assert!(verify_gowa_timestamp("1766200500", 1766200000, 300).is_err());
        assert!(verify_gowa_timestamp("-10", 1766200000, 300).is_err());
        assert!(verify_gowa_timestamp("0", 1766200000, 300).is_err());
        assert!(verify_gowa_timestamp("9223372036854775807", 1766200000, 300).is_err());
        assert!(verify_gowa_timestamp("-9223372036854775808", 1766200000, 300).is_err());
        assert!(verify_gowa_timestamp("not-a-number", 1766200000, 300).is_err());
    }

    #[test]
    fn test_gowa_v10_signatures() {
        let secret = "test_gowa_secret_1234567890";
        let ts = "1766200000";
        let body = r#"{"event":"message.ack","device_jid":"628111@s.whatsapp.net","payload":{"ids":["msg-1"],"receipt_type":"delivered"}}"#;

        let mut mac_ts = HmacSha256::new_from_slice(secret.as_bytes()).unwrap();
        mac_ts.update(format!("{ts}.{body}").as_bytes());
        let sig_ts = format!("sha256={}", hex::encode(mac_ts.finalize().into_bytes()));

        let mut mac_b = HmacSha256::new_from_slice(secret.as_bytes()).unwrap();
        mac_b.update(body.as_bytes());
        let sig_b = format!("sha256={}", hex::encode(mac_b.finalize().into_bytes()));

        assert!(verify_gowa_timestamp_signature(secret, ts, body, &sig_ts));
        assert!(!verify_gowa_timestamp_signature(secret, ts, body, "sha256=deadbeef"));
        assert!(!verify_gowa_timestamp_signature("wrong_secret", ts, body, &sig_ts));
        assert!(verify_gowa_body_signature(secret, body, &sig_b));
        assert!(!verify_gowa_body_signature(secret, body, "sha256=deadbeef"));
    }

    #[test]
    fn test_render_message_templates() {
        let msg = render_message_template(
            "PAYMENT_SUCCESS",
            &json!({ "outlet_name": "Kopi Senja", "order_number": "ORD-1", "total_amount": "50000" }),
        )
        .unwrap();
        assert!(msg.contains("ORD-1"));
        assert!(render_message_template("UNKNOWN", &json!({})).is_err());
    }

    #[test]
    fn test_validate_device_id() {
        assert_eq!(validate_device_id("pos-sandbox-1"), Some("pos-sandbox-1".to_string()));
        assert_eq!(validate_device_id("outlet_01.wa:1"), Some("outlet_01.wa:1".to_string()));
        assert!(validate_device_id("").is_none());
        assert!(validate_device_id("../etc/passwd").is_none());
        assert!(validate_device_id("a/b").is_none());
        assert!(validate_device_id("bad id").is_none());
        assert!(validate_device_id(&"x".repeat(81)).is_none());
    }

    #[test]
    fn test_device_lifecycle_event_contract() {
        for ev in [
            "device.connected",
            "device.disconnected",
            "device.paired",
            "device.logged_out",
            "device.temporary_ban",
        ] {
            assert!(is_device_lifecycle_event(ev), "{ev} harus dikenali sebagai device event");
        }
        assert!(!is_device_lifecycle_event("message.ack"));
        assert!(!is_device_lifecycle_event("message"));
        assert!(!is_device_lifecycle_event("unknown.event"));
    }

    #[test]
    fn test_resolve_webhook_device_identity_scenarios() {
        // 1. device.connected with device_jid -> ByJid
        let p = json!({ "event": "device.connected", "device_jid": "628111:1@s.whatsapp.net", "device_id": "pos-sandbox-1" });
        assert_eq!(
            resolve_webhook_device_identity("device.connected", &p),
            Ok(WebhookDeviceIdentity::ByJid {
                device_jid: "628111@s.whatsapp.net".to_string(),
                expected_device_id: Some("pos-sandbox-1".to_string()),
            })
        );

        // 2. device.disconnected without device_jid -> ByDeviceId fallback
        let p = json!({ "event": "device.disconnected", "device_id": "pos-sandbox-1" });
        assert_eq!(
            resolve_webhook_device_identity("device.disconnected", &p),
            Ok(WebhookDeviceIdentity::ByDeviceId {
                device_id: "pos-sandbox-1".to_string(),
            })
        );

        // 3. device.paired with empty device_jid -> ByDeviceId fallback
        let p = json!({ "event": "device.paired", "device_jid": "", "device_id": "pos-sandbox-1" });
        assert_eq!(
            resolve_webhook_device_identity("device.paired", &p),
            Ok(WebhookDeviceIdentity::ByDeviceId {
                device_id: "pos-sandbox-1".to_string(),
            })
        );

        // 4. device.logged_out with neither device_jid nor device_id -> rejected
        let p = json!({ "event": "device.logged_out" });
        assert!(resolve_webhook_device_identity("device.logged_out", &p).is_err());

        // 5. device.disconnected with invalid device_id -> rejected
        let p = json!({ "event": "device.disconnected", "device_id": "../evil" });
        assert!(resolve_webhook_device_identity("device.disconnected", &p).is_err());

        // 6. message.ack WITHOUT device_jid (even if device_id supplied) -> strictly rejected
        let p = json!({ "event": "message.ack", "device_id": "pos-sandbox-1", "payload": { "ids": ["m1"] } });
        assert!(resolve_webhook_device_identity("message.ack", &p).is_err());

        // 7. device.connected with malformed device_jid -> rejected
        let p = json!({ "event": "device.connected", "device_jid": "not-a-jid" });
        assert!(resolve_webhook_device_identity("device.connected", &p).is_err());
    }

    #[test]
    fn test_device_id_fingerprint_distinct_from_jid() {
        let by_id = WebhookDeviceIdentity::ByDeviceId {
            device_id: "pos-sandbox-1".to_string(),
        };
        let by_jid = WebhookDeviceIdentity::ByJid {
            device_jid: "628111@s.whatsapp.net".to_string(),
            expected_device_id: Some("pos-sandbox-1".to_string()),
        };
        let fp1 = compute_event_fingerprint("device.disconnected", &by_id.fingerprint_key(), "1766200000", "{}");
        let fp2 = compute_event_fingerprint("device.disconnected", &by_jid.fingerprint_key(), "1766200000", "{}");
        assert_ne!(fp1, fp2);
    }

    #[test]
    fn test_receipt_monotonicity_precedence() {
        assert!(ReceiptType::Delivered.can_advance_from(None));
        assert!(ReceiptType::Read.can_advance_from(Some("delivered")));
        assert!(!ReceiptType::Delivered.can_advance_from(Some("read")));
        assert!(!ReceiptType::Read.can_advance_from(Some("played")));
        assert!(!ReceiptType::ReadSelf.can_advance_from(Some("played")));
        assert!(!ReceiptType::ReadSelf.can_advance_from(Some("read")));
        assert!(ReceiptType::Played.can_advance_from(Some("read")));
        assert!(!ReceiptType::Read.can_advance_from(Some("read")));
    }

    #[test]
    fn test_extract_valid_ack_ids() {
        assert!(extract_valid_ack_ids(&[]).is_err());
        assert!(extract_valid_ack_ids(&[json!(""), json!("   ")]).is_err());
        assert!(extract_valid_ack_ids(&[json!(123), json!(null)]).is_err());
        assert_eq!(
            extract_valid_ack_ids(&[json!("  "), json!(" 3EB01 "), json!("3EB02")]),
            Ok(vec!["3EB01".to_string(), "3EB02".to_string()])
        );
        let too_many: Vec<Value> = (0..=MAX_ACK_IDS_PER_EVENT).map(|i| json!(format!("m-{i}"))).collect();
        assert!(extract_valid_ack_ids(&too_many).is_err());
    }

    #[test]
    fn test_configured_max_attempts() {
        configure_max_attempts(7);
        assert_eq!(configured_max_attempts(), 7);
        configure_max_attempts(0);
        assert_eq!(configured_max_attempts(), crate::config::MIN_GOWA_MAX_ATTEMPTS);
        configure_max_attempts(50);
        assert_eq!(configured_max_attempts(), crate::config::MAX_GOWA_MAX_ATTEMPTS);
        configure_max_attempts(crate::config::DEFAULT_GOWA_MAX_ATTEMPTS);
        assert_eq!(configured_max_attempts(), 5);
    }
}
