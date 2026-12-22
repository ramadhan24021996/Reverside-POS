pub mod midtrans;
pub mod sandbox_adapter;

use crate::config::Config;
use async_trait::async_trait;
use axum::http::HeaderMap;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde_json::Value;
use std::sync::Arc;

pub const MIDTRANS_SANDBOX_BASE_URL: &str = "https://api.sandbox.midtrans.com";
pub const MIDTRANS_PRODUCTION_BASE_URL: &str = "https://api.midtrans.com";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InternalPaymentStatus {
    Initiated,
    Pending,
    Succeeded,
    Failed,
    Expired,
    Cancelled,
    Refunded,
    PartiallyRefunded,
}

impl InternalPaymentStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Initiated => "INITIATED",
            Self::Pending => "PENDING",
            Self::Succeeded => "SUCCEEDED",
            Self::Failed => "FAILED",
            Self::Expired => "EXPIRED",
            Self::Cancelled => "CANCELLED",
            Self::Refunded => "REFUNDED",
            Self::PartiallyRefunded => "PARTIALLY_REFUNDED",
        }
    }

    pub fn is_terminal_success(&self) -> bool {
        matches!(self, Self::Succeeded | Self::PartiallyRefunded | Self::Refunded)
    }
}

#[derive(Debug, Clone)]
pub struct CreateQrisRequest {
    pub provider_order_id: String,
    pub amount: Decimal,
    pub currency: String,
    pub expiry_minutes: i64,
}

#[derive(Debug, Clone)]
pub struct CreateQrisResponse {
    pub provider: &'static str,
    pub provider_mode: &'static str,
    pub environment: &'static str,
    pub provider_order_id: String,
    pub provider_transaction_id: Option<String>,
    pub provider_status: String,
    pub qr_code_url: Option<String>,
    pub qr_string: Option<String>,
    pub expires_at: DateTime<Utc>,
    pub raw_metadata: Value,
}

#[derive(Debug, Clone)]
pub struct ProviderTxStatus {
    pub provider: &'static str,
    pub provider_order_id: String,
    pub provider_transaction_id: Option<String>,
    pub provider_status: String,
    pub internal_status: Option<InternalPaymentStatus>,
    pub gross_amount: Option<Decimal>,
    pub currency: Option<String>,
    pub raw_metadata: Value,
}

#[derive(Debug, Clone)]
pub struct ProviderRefundRequest {
    pub provider_order_id: String,
    pub refund_key: String,
    pub amount: Decimal,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct ProviderRefundResponse {
    pub provider_status: String,
    pub raw_metadata: Value,
}

#[derive(Debug, Clone)]
pub struct VerifiedWebhookEvent {
    pub provider: &'static str,
    pub provider_event_ref: String,
    pub provider_order_id: String,
    pub provider_transaction_id: Option<String>,
    pub provider_status: String,
    pub internal_status: Option<InternalPaymentStatus>,
    pub gross_amount: Decimal,
    pub currency: String,
    pub raw_sanitized: Value,
}

#[derive(Debug)]
pub struct ProviderError {
    pub code: &'static str,
    pub message: String,
    pub http_status: u16,
}

#[async_trait]
pub trait PaymentProvider: Send + Sync {
    fn provider_name(&self) -> &'static str;
    fn environment_name(&self) -> &'static str;
    async fn create_qris(&self, req: CreateQrisRequest) -> Result<CreateQrisResponse, ProviderError>;
    async fn get_status(&self, provider_order_id: &str) -> Result<ProviderTxStatus, ProviderError>;
    async fn expire(&self, provider_order_id: &str) -> Result<ProviderTxStatus, ProviderError>;
    async fn refund(&self, req: ProviderRefundRequest) -> Result<ProviderRefundResponse, ProviderError>;
    fn verify_webhook(&self, raw_body: &str, headers: &HeaderMap) -> Result<VerifiedWebhookEvent, ProviderError>;
}

/// Build the configured PaymentProvider cleanly from Config without silent fallback across environments.
pub fn build_payment_provider(config: &Config) -> Arc<dyn PaymentProvider> {
    if config.payment_provider.eq_ignore_ascii_case("midtrans") {
        Arc::new(midtrans::MidtransProvider::from_config(config))
    } else {
        Arc::new(sandbox_adapter::SandboxAdapter::from_config(config))
    }
}

/// Constant-time comparison of two equal-length byte slices.
pub fn constant_time_eq(lhs: &[u8], rhs: &[u8]) -> bool {
    if lhs.len() != rhs.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&a, &b) in lhs.iter().zip(rhs.iter()) {
        diff |= a ^ b;
    }
    diff == 0
}
