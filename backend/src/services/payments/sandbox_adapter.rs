use super::{
    constant_time_eq, CreateQrisRequest, CreateQrisResponse, InternalPaymentStatus, PaymentProvider,
    ProviderError, ProviderRefundRequest, ProviderRefundResponse, ProviderTxStatus,
    VerifiedWebhookEvent,
};
use crate::config::Config;
use async_trait::async_trait;
use axum::http::HeaderMap;
use chrono::{Duration, Utc};
use hmac::{Hmac, Mac};
use rust_decimal::Decimal;
use serde_json::json;
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

pub struct SandboxAdapter {
    webhook_secret: String,
    expiry_mins: i64,
}

impl SandboxAdapter {
    pub fn from_config(config: &Config) -> Self {
        Self {
            webhook_secret: config.payment_webhook_secret.clone(),
            expiry_mins: config.midtrans_payment_expiry_mins,
        }
    }
}

#[async_trait]
impl PaymentProvider for SandboxAdapter {
    fn provider_name(&self) -> &'static str {
        "SANDBOX_ADAPTER"
    }

    fn environment_name(&self) -> &'static str {
        "sandbox"
    }

    async fn create_qris(&self, req: CreateQrisRequest) -> Result<CreateQrisResponse, ProviderError> {
        let expires_at = Utc::now() + Duration::minutes(req.expiry_minutes.max(self.expiry_mins).max(1));
        let qr_string = format!("SANDBOX-QRIS:{}:{}", req.provider_order_id, req.amount);
        Ok(CreateQrisResponse {
            provider: "SANDBOX_ADAPTER",
            provider_mode: "SANDBOX",
            environment: "sandbox",
            provider_order_id: req.provider_order_id.clone(),
            provider_transaction_id: Some(req.provider_order_id),
            provider_status: "pending".to_string(),
            qr_code_url: None,
            qr_string: Some(qr_string),
            expires_at,
            raw_metadata: json!({ "provider": "SANDBOX_ADAPTER", "mode": "SANDBOX" }),
        })
    }

    async fn get_status(&self, provider_order_id: &str) -> Result<ProviderTxStatus, ProviderError> {
        Ok(ProviderTxStatus {
            provider: "SANDBOX_ADAPTER",
            provider_order_id: provider_order_id.to_string(),
            provider_transaction_id: Some(provider_order_id.to_string()),
            provider_status: "pending".to_string(),
            internal_status: Some(InternalPaymentStatus::Pending),
            gross_amount: None,
            currency: Some("IDR".to_string()),
            raw_metadata: json!({ "provider": "SANDBOX_ADAPTER" }),
        })
    }

    async fn expire(&self, provider_order_id: &str) -> Result<ProviderTxStatus, ProviderError> {
        Ok(ProviderTxStatus {
            provider: "SANDBOX_ADAPTER",
            provider_order_id: provider_order_id.to_string(),
            provider_transaction_id: Some(provider_order_id.to_string()),
            provider_status: "expire".to_string(),
            internal_status: Some(InternalPaymentStatus::Expired),
            gross_amount: None,
            currency: Some("IDR".to_string()),
            raw_metadata: json!({ "provider": "SANDBOX_ADAPTER", "action": "expire" }),
        })
    }

    async fn refund(&self, _req: ProviderRefundRequest) -> Result<ProviderRefundResponse, ProviderError> {
        Ok(ProviderRefundResponse {
            provider_status: "refund".to_string(),
            raw_metadata: json!({ "provider": "SANDBOX_ADAPTER" }),
        })
    }

    fn verify_webhook(&self, raw_body: &str, headers: &HeaderMap) -> Result<VerifiedWebhookEvent, ProviderError> {
        let sig = headers
            .get("x-signature")
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| ProviderError {
                code: "UNAUTHORIZED",
                message: "Header X-Signature webhook tidak ditemukan".to_string(),
                http_status: 401,
            })?;
        let Ok(sig_bytes) = hex::decode(sig.trim()) else {
            return Err(ProviderError {
                code: "UNAUTHORIZED",
                message: "Tanda tangan webhook (HMAC) tidak valid".to_string(),
                http_status: 401,
            });
        };
        let Ok(mut mac) = HmacSha256::new_from_slice(self.webhook_secret.as_bytes()) else {
            return Err(ProviderError {
                code: "CONFIG_ERROR",
                message: "PAYMENT_WEBHOOK_SECRET tidak valid".to_string(),
                http_status: 500,
            });
        };
        mac.update(raw_body.as_bytes());
        let expected = mac.finalize().into_bytes();
        if !constant_time_eq(&expected, &sig_bytes) {
            return Err(ProviderError {
                code: "UNAUTHORIZED",
                message: "Tanda tangan webhook (HMAC) tidak valid".to_string(),
                http_status: 401,
            });
        }
        let val: serde_json::Value = serde_json::from_str(raw_body).map_err(|_| ProviderError {
            code: "INVALID_PAYLOAD",
            message: "Payload webhook bukan JSON valid".to_string(),
            http_status: 400,
        })?;
        let provider_ref = val
            .get("provider_ref")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ProviderError {
                code: "INVALID_PAYLOAD",
                message: "provider_ref wajib ada".to_string(),
                http_status: 400,
            })?
            .to_string();
        let status = val
            .get("status")
            .and_then(|v| v.as_str())
            .unwrap_or("FAILED")
            .to_uppercase();
        let internal_status = match status.as_str() {
            "SUCCEEDED" => Some(InternalPaymentStatus::Succeeded),
            "EXPIRED" => Some(InternalPaymentStatus::Expired),
            "FAILED" => Some(InternalPaymentStatus::Failed),
            _ => None,
        };
        Ok(VerifiedWebhookEvent {
            provider: "SANDBOX_ADAPTER",
            provider_event_ref: format!("sandbox:{provider_ref}:{status}"),
            provider_order_id: provider_ref,
            provider_transaction_id: None,
            provider_status: status,
            internal_status,
            gross_amount: Decimal::ZERO,
            currency: "IDR".to_string(),
            raw_sanitized: val,
        })
    }
}
