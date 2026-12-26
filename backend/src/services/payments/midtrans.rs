use super::{
    constant_time_eq, CreateQrisRequest, CreateQrisResponse, InternalPaymentStatus, PaymentProvider,
    ProviderError, ProviderRefundRequest, ProviderRefundResponse, ProviderTxStatus,
    VerifiedWebhookEvent, MIDTRANS_PRODUCTION_BASE_URL, MIDTRANS_SANDBOX_BASE_URL,
};
use crate::config::Config;
use async_trait::async_trait;
use axum::http::HeaderMap;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use chrono::{DateTime, Duration, NaiveDateTime, TimeZone, Utc};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use sha2::{Digest, Sha512};
use std::str::FromStr;

pub struct MidtransProvider {
    http: reqwest::Client,
    base_url: String,
    server_key: String,
    environment: &'static str,
    provider_mode: &'static str,
}

impl MidtransProvider {
    pub fn from_config(config: &Config) -> Self {
        let is_prod = config.payment_env.eq_ignore_ascii_case("production");
        let (base_url, server_key, environment, provider_mode) = if is_prod {
            (
                config
                    .midtrans_api_base_url
                    .clone()
                    .unwrap_or_else(|| MIDTRANS_PRODUCTION_BASE_URL.to_string()),
                config.midtrans_production_server_key.clone(),
                "production",
                "LIVE",
            )
        } else {
            (
                config
                    .midtrans_api_base_url
                    .clone()
                    .unwrap_or_else(|| MIDTRANS_SANDBOX_BASE_URL.to_string()),
                config.midtrans_sandbox_server_key.clone(),
                "sandbox",
                "SANDBOX",
            )
        };
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(config.midtrans_http_timeout_secs.max(2)))
            .build()
            .expect("midtrans reqwest client");
        Self {
            http,
            base_url,
            server_key,
            environment,
            provider_mode,
        }
    }

    fn auth_header(&self) -> String {
        let encoded = BASE64.encode(format!("{}:", self.server_key.trim()).as_bytes());
        format!("Basic {encoded}")
    }

    /// Official Midtrans Core API v2 notification signature formula:
    /// `hex_lower(SHA512(order_id + status_code + gross_amount + ServerKey))`
    pub fn verify_midtrans_signature(
        server_key: &str,
        order_id: &str,
        status_code: &str,
        gross_amount: &str,
        provided_signature: &str,
    ) -> bool {
        if server_key.trim().is_empty()
            || order_id.trim().is_empty()
            || status_code.trim().is_empty()
            || gross_amount.trim().is_empty()
        {
            return false;
        }
        let Ok(provided_bytes) = hex::decode(provided_signature.trim()) else {
            return false;
        };
        if provided_bytes.len() != 64 {
            return false;
        }
        let mut hasher = Sha512::new();
        hasher.update(order_id.as_bytes());
        hasher.update(status_code.as_bytes());
        hasher.update(gross_amount.as_bytes());
        hasher.update(server_key.trim().as_bytes());
        let expected = hasher.finalize();
        constant_time_eq(&expected, &provided_bytes)
    }

    /// Map official Midtrans `transaction_status` + `fraud_status` explicitly.
    /// Unknown statuses return `None` (NEVER mapped to `Succeeded`).
    pub fn map_midtrans_status(
        transaction_status: &str,
        fraud_status: Option<&str>,
    ) -> Option<InternalPaymentStatus> {
        let ts = transaction_status.trim().to_lowercase();
        let fs = fraud_status.unwrap_or("").trim().to_lowercase();
        match ts.as_str() {
            "pending" => Some(InternalPaymentStatus::Pending),
            "settlement" => {
                if fs.is_empty() || fs == "accept" {
                    Some(InternalPaymentStatus::Succeeded)
                } else {
                    None
                }
            }
            "capture" => {
                if fs == "accept" {
                    Some(InternalPaymentStatus::Succeeded)
                } else if fs == "challenge" {
                    Some(InternalPaymentStatus::Pending)
                } else {
                    Some(InternalPaymentStatus::Failed)
                }
            }
            "expire" => Some(InternalPaymentStatus::Expired),
            "cancel" => Some(InternalPaymentStatus::Cancelled),
            "deny" | "failure" => Some(InternalPaymentStatus::Failed),
            "refund" => Some(InternalPaymentStatus::Refunded),
            "partial_refund" => Some(InternalPaymentStatus::PartiallyRefunded),
            _ => None,
        }
    }

    fn parse_expiry_time(val: &Value, fallback_mins: i64) -> DateTime<Utc> {
        if let Some(s) = val.get("expiry_time").and_then(|v| v.as_str()) {
            if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
                return dt.with_timezone(&Utc);
            }
            if let Ok(naive) = NaiveDateTime::parse_from_str(s.trim(), "%Y-%m-%d %H:%M:%S") {
                // Midtrans returns Asia/Jakarta (+07:00) timestamps when TZ is not appended
                if let Some(offset) = chrono::FixedOffset::east_opt(7 * 3600) {
                    if let Some(dt) = offset.from_local_datetime(&naive).single() {
                        return dt.with_timezone(&Utc);
                    }
                }
            }
        }
        Utc::now() + Duration::minutes(fallback_mins.max(1))
    }

    fn extract_qr_url(val: &Value) -> Option<String> {
        val.get("actions")
            .and_then(|v| v.as_array())
            .and_then(|arr| {
                arr.iter().find(|a| {
                    a.get("name").and_then(|n| n.as_str()) == Some("generate-qr-code")
                })
            })
            .and_then(|a| a.get("url").and_then(|u| u.as_str()))
            .map(|s| s.to_string())
    }
}

#[async_trait]
impl PaymentProvider for MidtransProvider {
    fn provider_name(&self) -> &'static str {
        "midtrans"
    }

    fn environment_name(&self) -> &'static str {
        self.environment
    }

    async fn create_qris(&self, req: CreateQrisRequest) -> Result<CreateQrisResponse, ProviderError> {
        if self.server_key.trim().is_empty() {
            return Err(ProviderError {
                code: "CONFIG_ERROR",
                message: "Server Key Midtrans belum dikonfigurasi".to_string(),
                http_status: 500,
            });
        }
        let gross_int = req.amount.round_dp(0).to_string();
        let url = format!("{}/v2/charge", self.base_url);
        let payload = json!({
            "payment_type": "qris",
            "transaction_details": {
                "order_id": req.provider_order_id,
                "gross_amount": gross_int.parse::<i64>().unwrap_or(0),
            },
            "custom_expiry": {
                "expiry_duration": req.expiry_minutes.max(1),
                "unit": "minute"
            }
        });

        let resp = self
            .http
            .post(&url)
            .header("Accept", "application/json")
            .header("Content-Type", "application/json")
            .header("Authorization", self.auth_header())
            .json(&payload)
            .send()
            .await
            .map_err(|e| ProviderError {
                code: if e.is_timeout() { "PROVIDER_TIMEOUT" } else { "PROVIDER_UNAVAILABLE" },
                message: "Gagal menghubungi layanan pembayaran Midtrans".to_string(),
                http_status: 502,
            })?;

        let status = resp.status();
        let body: Value = resp.json().await.map_err(|_| ProviderError {
            code: "INVALID_PROVIDER_RESPONSE",
            message: "Respons Midtrans tidak valid".to_string(),
            http_status: 502,
        })?;

        let mid_code = body.get("status_code").and_then(|v| v.as_str()).unwrap_or("");
        if !status.is_success() || (mid_code != "201" && mid_code != "200") {
            return Err(ProviderError {
                code: "MIDTRANS_REJECTED",
                message: format!(
                    "Permintaan QRIS ditolak Midtrans (status_code={mid_code})"
                ),
                http_status: 502,
            });
        }

        let tx_id = body
            .get("transaction_id")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let qr_string = body
            .get("qr_string")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let qr_code_url = Self::extract_qr_url(&body);
        if qr_string.is_none() && qr_code_url.is_none() {
            return Err(ProviderError {
                code: "MISSING_QR_DATA",
                message: "Midtrans tidak mengembalikan qr_string maupun URL QR".to_string(),
                http_status: 502,
            });
        }

        let tx_status = body
            .get("transaction_status")
            .and_then(|v| v.as_str())
            .unwrap_or("pending")
            .to_string();

        Ok(CreateQrisResponse {
            provider: "midtrans",
            provider_mode: self.provider_mode,
            environment: self.environment,
            provider_order_id: req.provider_order_id,
            provider_transaction_id: tx_id,
            provider_status: tx_status,
            qr_code_url,
            qr_string,
            expires_at: Self::parse_expiry_time(&body, req.expiry_minutes),
            raw_metadata: json!({
                "status_code": mid_code,
                "acquirer": body.get("acquirer"),
            }),
        })
    }

    async fn get_status(&self, provider_order_id: &str) -> Result<ProviderTxStatus, ProviderError> {
        let url = format!("{}/v2/{}/status", self.base_url, provider_order_id);
        let resp = self
            .http
            .get(&url)
            .header("Accept", "application/json")
            .header("Authorization", self.auth_header())
            .send()
            .await
            .map_err(|e| ProviderError {
                code: if e.is_timeout() { "PROVIDER_TIMEOUT" } else { "PROVIDER_UNAVAILABLE" },
                message: "Gagal memeriksa status ke Midtrans".to_string(),
                http_status: 502,
            })?;

        let status = resp.status();
        let body: Value = resp.json().await.map_err(|_| ProviderError {
            code: "INVALID_PROVIDER_RESPONSE",
            message: "Respons status Midtrans tidak valid".to_string(),
            http_status: 502,
        })?;
        if !status.is_success() {
            return Err(ProviderError {
                code: "MIDTRANS_STATUS_ERROR",
                message: format!("Inquiry status Midtrans gagal (HTTP {})", status.as_u16()),
                http_status: 502,
            });
        }
        let tx_status = body
            .get("transaction_status")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();
        let fraud = body.get("fraud_status").and_then(|v| v.as_str());
        let gross_amount = body
            .get("gross_amount")
            .and_then(|v| v.as_str())
            .and_then(|s| Decimal::from_str(s.trim()).ok());
        Ok(ProviderTxStatus {
            provider: "midtrans",
            provider_order_id: provider_order_id.to_string(),
            provider_transaction_id: body.get("transaction_id").and_then(|v| v.as_str()).map(str::to_string),
            internal_status: Self::map_midtrans_status(&tx_status, fraud),
            provider_status: tx_status,
            gross_amount,
            currency: body.get("currency").and_then(|v| v.as_str()).map(str::to_string),
            raw_metadata: json!({
                "status_code": body.get("status_code"),
                "transaction_status": body.get("transaction_status"),
            }),
        })
    }

    async fn expire(&self, provider_order_id: &str) -> Result<ProviderTxStatus, ProviderError> {
        let url = format!("{}/v2/{}/expire", self.base_url, provider_order_id);
        let resp = self
            .http
            .post(&url)
            .header("Accept", "application/json")
            .header("Authorization", self.auth_header())
            .send()
            .await
            .map_err(|_| ProviderError {
                code: "PROVIDER_UNAVAILABLE",
                message: "Gagal menghubungi Midtrans untuk expire transaksi".to_string(),
                http_status: 502,
            })?;
        let status = resp.status();
        let body: Value = resp.json().await.unwrap_or_else(|_| json!({}));
        if !status.is_success() {
            return Err(ProviderError {
                code: "MIDTRANS_EXPIRE_ERROR",
                message: format!("Expire transaksi Midtrans ditolak (HTTP {})", status.as_u16()),
                http_status: 409,
            });
        }
        let tx_status = body
            .get("transaction_status")
            .and_then(|v| v.as_str())
            .unwrap_or("expire")
            .to_string();
        Ok(ProviderTxStatus {
            provider: "midtrans",
            provider_order_id: provider_order_id.to_string(),
            provider_transaction_id: body.get("transaction_id").and_then(|v| v.as_str()).map(str::to_string),
            internal_status: Self::map_midtrans_status(&tx_status, None),
            provider_status: tx_status,
            gross_amount: None,
            currency: body.get("currency").and_then(|v| v.as_str()).map(str::to_string),
            raw_metadata: json!({ "status_code": body.get("status_code") }),
        })
    }

    async fn refund(&self, req: ProviderRefundRequest) -> Result<ProviderRefundResponse, ProviderError> {
        let url = format!("{}/v2/{}/refund", self.base_url, req.provider_order_id);
        let payload = json!({
            "refund_key": req.refund_key,
            "amount": req.amount.round_dp(0).to_string().parse::<i64>().unwrap_or(0),
            "reason": req.reason,
        });
        let resp = self
            .http
            .post(&url)
            .header("Accept", "application/json")
            .header("Content-Type", "application/json")
            .header("Authorization", self.auth_header())
            .json(&payload)
            .send()
            .await
            .map_err(|_| ProviderError {
                code: "PROVIDER_UNAVAILABLE",
                message: "Gagal menghubungi Midtrans untuk refund".to_string(),
                http_status: 502,
            })?;
        let status = resp.status();
        let body: Value = resp.json().await.unwrap_or_else(|_| json!({}));
        let mid_code = body.get("status_code").and_then(|v| v.as_str()).unwrap_or("");
        if !status.is_success() || (mid_code != "200" && mid_code != "201") {
            return Err(ProviderError {
                code: "MIDTRANS_REFUND_ERROR",
                message: format!("Refund Midtrans ditolak (status_code={mid_code})"),
                http_status: 502,
            });
        }
        Ok(ProviderRefundResponse {
            provider_status: body
                .get("transaction_status")
                .and_then(|v| v.as_str())
                .unwrap_or("refund")
                .to_string(),
            raw_metadata: json!({ "status_code": mid_code, "refund_key": req.refund_key }),
        })
    }

    fn verify_webhook(&self, raw_body: &str, _headers: &HeaderMap) -> Result<VerifiedWebhookEvent, ProviderError> {
        let val: Value = serde_json::from_str(raw_body).map_err(|_| ProviderError {
            code: "INVALID_PAYLOAD",
            message: "Payload webhook Midtrans bukan JSON valid".to_string(),
            http_status: 400,
        })?;
        let order_id = val.get("order_id").and_then(|v| v.as_str()).unwrap_or("").trim();
        let status_code = val.get("status_code").and_then(|v| v.as_str()).unwrap_or("").trim();
        let gross_amount_str = val.get("gross_amount").and_then(|v| v.as_str()).unwrap_or("").trim();
        let sig_key = val.get("signature_key").and_then(|v| v.as_str()).unwrap_or("").trim();
        let tx_status = val.get("transaction_status").and_then(|v| v.as_str()).unwrap_or("").trim();
        let fraud_status = val.get("fraud_status").and_then(|v| v.as_str());
        let tx_id = val.get("transaction_id").and_then(|v| v.as_str()).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
        let currency = val.get("currency").and_then(|v| v.as_str()).unwrap_or("IDR").trim().to_uppercase();

        if order_id.is_empty() || status_code.is_empty() || gross_amount_str.is_empty() || sig_key.is_empty() || tx_status.is_empty() {
            return Err(ProviderError {
                code: "INVALID_PAYLOAD",
                message: "Field wajib notifikasi Midtrans tidak lengkap".to_string(),
                http_status: 400,
            });
        }

        if !Self::verify_midtrans_signature(&self.server_key, order_id, status_code, gross_amount_str, sig_key) {
            return Err(ProviderError {
                code: "UNAUTHORIZED",
                message: "Signature key Midtrans tidak valid".to_string(),
                http_status: 401,
            });
        }

        let gross_amount = Decimal::from_str(gross_amount_str).map_err(|_| ProviderError {
            code: "INVALID_PAYLOAD",
            message: "Format gross_amount Midtrans tidak valid".to_string(),
            http_status: 400,
        })?;

        let event_ref = format!(
            "midtrans:{}:{}:{}",
            tx_id.as_deref().unwrap_or(order_id),
            tx_status.to_lowercase(),
            status_code
        );

        let sanitized = json!({
            "order_id": order_id,
            "transaction_id": tx_id,
            "transaction_status": tx_status,
            "status_code": status_code,
            "gross_amount": gross_amount_str,
            "currency": currency,
            "payment_type": val.get("payment_type"),
            "fraud_status": fraud_status,
        });

        Ok(VerifiedWebhookEvent {
            provider: "midtrans",
            provider_event_ref: event_ref,
            provider_order_id: order_id.to_string(),
            provider_transaction_id: tx_id,
            provider_status: tx_status.to_lowercase(),
            internal_status: Self::map_midtrans_status(tx_status, fraud_status),
            gross_amount,
            currency,
            raw_sanitized: sanitized,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_midtrans_signature_sha512_constant_time() {
        let key = "SB-Mid-server-TestKey123456";
        let order_id = "EPAY-20261220-ABC12";
        let code = "200";
        let amount = "50000.00";

        let mut h = Sha512::new();
        h.update(format!("{order_id}{code}{amount}{key}").as_bytes());
        let valid_sig = hex::encode(h.finalize());

        assert!(MidtransProvider::verify_midtrans_signature(key, order_id, code, amount, &valid_sig));
        assert!(!MidtransProvider::verify_midtrans_signature(key, order_id, code, "50001.00", &valid_sig));
        assert!(!MidtransProvider::verify_midtrans_signature("wrong-key", order_id, code, amount, &valid_sig));
        assert!(!MidtransProvider::verify_midtrans_signature(key, order_id, code, amount, "deadbeef"));
    }

    #[test]
    fn test_midtrans_status_mapping() {
        assert_eq!(MidtransProvider::map_midtrans_status("pending", None), Some(InternalPaymentStatus::Pending));
        assert_eq!(MidtransProvider::map_midtrans_status("settlement", Some("accept")), Some(InternalPaymentStatus::Succeeded));
        assert_eq!(MidtransProvider::map_midtrans_status("settlement", None), Some(InternalPaymentStatus::Succeeded));
        assert_eq!(MidtransProvider::map_midtrans_status("capture", Some("accept")), Some(InternalPaymentStatus::Succeeded));
        assert_eq!(MidtransProvider::map_midtrans_status("capture", Some("challenge")), Some(InternalPaymentStatus::Pending));
        assert_eq!(MidtransProvider::map_midtrans_status("expire", None), Some(InternalPaymentStatus::Expired));
        assert_eq!(MidtransProvider::map_midtrans_status("cancel", None), Some(InternalPaymentStatus::Cancelled));
        assert_eq!(MidtransProvider::map_midtrans_status("deny", None), Some(InternalPaymentStatus::Failed));
        assert_eq!(MidtransProvider::map_midtrans_status("weird_unknown", None), None);
    }

    #[test]
    fn test_midtrans_verify_webhook_rejects_invalid_sig() {
        let mut cfg = Config {
            app_env: "development".to_string(),
            database_url: String::new(),
            migration_database_url: None,
            run_migrations_on_startup: false,
            bind_addr: "0.0.0.0:8080".to_string(),
            session_ttl_hours: 12,
            payment_webhook_secret: "dev".to_string(),
            cors_allowed_origins: vec![],
            enable_dev_seed: false,
            cookie_secure: false,
            allow_legacy_sse_query_token: false,
            login_rate_limit_max: 10,
            login_rate_limit_window_secs: 60,
            admin_rate_limit_max: 30,
            admin_rate_limit_window_secs: 60,
            payment_write_rate_limit_max: 30,
            payment_write_rate_limit_window_secs: 60,
            payment_read_rate_limit_max: 120,
            payment_read_rate_limit_window_secs: 60,
            sse_ticket_rate_limit_max: 20,
            sse_ticket_rate_limit_window_secs: 60,
            webhook_rate_limit_max: 120,
            webhook_rate_limit_window_secs: 60,
            outbox_poll_interval_ms: 1000,
            gowa_base_url: String::new(),
            gowa_basic_auth: String::new(),
            gowa_webhook_secret: String::new(),
            gowa_webhook_tolerance_secs: 300,
            gowa_timeout_secs: 10,
            gowa_max_attempts: 5,
            notification_poll_interval_ms: 2000,
            notification_worker_enabled: false,
            payment_provider: "midtrans".to_string(),
            payment_env: "sandbox".to_string(),
            midtrans_sandbox_server_key: "SB-Mid-server-TestKey123456".to_string(),
            midtrans_sandbox_client_key: String::new(),
            midtrans_production_server_key: String::new(),
            midtrans_production_client_key: String::new(),
            midtrans_api_base_url: None,
            midtrans_http_timeout_secs: 15,
            midtrans_payment_expiry_mins: 15,
            smtp_host: String::new(),
            smtp_port: 587,
            smtp_tls_mode: "STARTTLS".to_string(),
            smtp_username: String::new(),
            smtp_password: String::new(),
            smtp_from_email: String::new(),
            smtp_from_name: "Reverside POS".to_string(),
            printer_dconf_path: "/app/config/d.conf".to_string(),
        };
        let p = MidtransProvider::from_config(&cfg);
        let body = r#"{"order_id":"O1","status_code":"200","gross_amount":"25000.00","transaction_status":"settlement","signature_key":"bad"}"#;
        let err = p.verify_webhook(body, &HeaderMap::new()).unwrap_err();
        assert_eq!(err.http_status, 401);

        let mut h = Sha512::new();
        h.update(b"O120025000.00SB-Mid-server-TestKey123456");
        let sig = hex::encode(h.finalize());
        let ok_body = format!(
            r#"{{"order_id":"O1","transaction_id":"tx-1","status_code":"200","gross_amount":"25000.00","currency":"IDR","transaction_status":"settlement","signature_key":"{sig}"}}"#
        );
        let ev = p.verify_webhook(&ok_body, &HeaderMap::new()).unwrap();
        assert_eq!(ev.gross_amount, dec!(25000.00));
        assert_eq!(ev.internal_status, Some(InternalPaymentStatus::Succeeded));

        cfg.payment_env = "production".to_string();
        assert_eq!(MidtransProvider::from_config(&cfg).environment_name(), "production");
    }
}
