use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::services::{
    audit::write_audit,
    loyalty::reverse_points_for_order_tx,
    payments::{
        build_payment_provider, midtrans::MidtransProvider, CreateQrisRequest,
        InternalPaymentStatus, PaymentProvider, ProviderRefundRequest,
    },
    pos_hub::{finalize_verified_payment_tx, notify_realtime_for_outlet},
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
use hmac::{Hmac, Mac};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::Row;
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/payments", get(list_payments))
        .route("/payments/cash", post(pay_cash))
        .route("/payments/initiate", post(initiate_electronic))
        .route("/payments/qris", post(create_qris_payment))
        .route("/payments/:id", get(get_payment_status))
        .route("/payments/:id/check", post(check_payment_status))
        .route("/payments/:id/expire", post(expire_payment))
        .route("/payments/:id/sandbox-simulate", post(sandbox_simulate_callback))
        .route("/payments/webhook", post(payment_webhook))
        .route("/webhooks/midtrans", post(midtrans_webhook))
        .route("/payments/:id/refund", post(refund_payment))
}

#[derive(Deserialize)]
pub struct PageQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

async fn list_payments(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(page): Query<PageQuery>,
) -> AppResult<axum::response::Response> {
    auth.require_permission("payment.view")?;
    let limit = page.limit.unwrap_or(200).clamp(1, 500);
    let offset = page.offset.unwrap_or(0).max(0);
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM payments WHERE outlet_id = $1")
        .bind(auth.outlet_id)
        .fetch_one(&state.pool)
        .await?;

    let rows = sqlx::query(
        r#"
        SELECT p.id, p.order_id, o.order_number, p.payment_ref, p.method, p.provider,
               p.provider_mode, p.provider_ref, p.amount, p.tendered_amount, p.change_amount,
               p.status, p.refunded_amount, p.failure_reason, p.verified_at, p.created_at,
               u.full_name AS cashier_name, r.id AS receipt_id, r.receipt_number
        FROM payments p
        JOIN orders o ON o.id = p.order_id
        JOIN users u ON u.id = p.created_by
        LEFT JOIN receipts r ON r.payment_id = p.id
        WHERE p.outlet_id = $1
        ORDER BY p.created_at DESC
        LIMIT $2 OFFSET $3
        "#,
    )
    .bind(auth.outlet_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.pool)
    .await?;

    let data: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id"),
                "order_id": r.get::<Uuid, _>("order_id"),
                "order_number": r.get::<String, _>("order_number"),
                "payment_ref": r.get::<String, _>("payment_ref"),
                "method": r.get::<String, _>("method"),
                "provider": r.get::<String, _>("provider"),
                "provider_mode": r.get::<String, _>("provider_mode"),
                "provider_ref": r.get::<Option<String>, _>("provider_ref"),
                "amount": r.get::<Decimal, _>("amount").to_string(),
                "tendered_amount": r.get::<Option<Decimal>, _>("tendered_amount").map(|d| d.to_string()),
                "change_amount": r.get::<Option<Decimal>, _>("change_amount").map(|d| d.to_string()),
                "status": r.get::<String, _>("status"),
                "refunded_amount": r.get::<Decimal, _>("refunded_amount").to_string(),
                "failure_reason": r.get::<Option<String>, _>("failure_reason"),
                "cashier_name": r.get::<String, _>("cashier_name"),
                "receipt_id": r.get::<Option<Uuid>, _>("receipt_id"),
                "receipt_number": r.get::<Option<String>, _>("receipt_number"),
                "verified_at": r.get::<Option<DateTime<Utc>>, _>("verified_at").map(|d| d.to_rfc3339()),
                "created_at": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();

    let mut resp = Json(data).into_response();
    if let Ok(v) = HeaderValue::from_str(&total.to_string()) {
        resp.headers_mut().insert("x-total-count", v);
    }
    Ok(resp)
}

#[derive(Deserialize)]
pub struct CashPaymentReq {
    pub order_id: Uuid,
    pub tendered_amount: Decimal,
}

fn enforce_payment_rate_limit(
    limiter: &crate::rate_limit::RateLimiter,
    key: &str,
    msg: &str,
) -> AppResult<()> {
    if let Err(retry) = limiter.check(key) {
        return Err(AppError::too_many_requests(
            format!("{msg} Coba lagi dalam {retry} detik."),
            retry,
        ));
    }
    Ok(())
}

async fn pay_cash(
    State(state): State<AppState>,
    auth: AuthUser,
    headers: HeaderMap,
    Json(req): Json<CashPaymentReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("payment.create")?;
    enforce_payment_rate_limit(
        &state.payment_write_limiter,
        &format!("payw:{}:{}", auth.outlet_id, auth.user_id),
        "Terlalu banyak transaksi pembayaran.",
    )?;
    let idem_key = headers
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let mut tx = state.pool.begin().await?;

    if let Some(ref key) = idem_key {
        let existing: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM payments WHERE idempotency_key = $1 AND outlet_id = $2",
        )
        .bind(key)
        .bind(auth.outlet_id)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(pid) = existing {
            let outcome = finalize_verified_payment_tx(&mut tx, pid, Some(auth.user_id), Some(&auth.username)).await?;
            tx.commit().await?;
            return Ok(Json(json!({
                "payment_id": pid,
                "status": "SUCCEEDED",
                "idempotent_replay": true,
                "receipt_id": outcome.receipt_id,
                "receipt_number": outcome.receipt_number,
            })));
        }
    }

    let ord = sqlx::query(
        "SELECT id, order_number, total_amount, status, payment_status FROM orders WHERE id = $1 AND outlet_id = $2 FOR UPDATE",
    )
    .bind(req.order_id)
    .bind(auth.outlet_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("Order tidak ditemukan"))?;

    let order_status: String = ord.get("status");
    let pay_status: String = ord.get("payment_status");
    let total_amount: Decimal = ord.get("total_amount");

    if order_status == "CANCELLED" || order_status == "REJECTED" {
        return Err(AppError::conflict("Order sudah dibatalkan"));
    }
    if pay_status == "PAID" {
        return Err(AppError::conflict("Order sudah lunas"));
    }
    if req.tendered_amount < total_amount {
        return Err(AppError::bad_request(format!(
            "Nominal tunai kurang dari tagihan ({total_amount})"
        )));
    }
    let change_amount = (req.tendered_amount - total_amount).round_dp(2);

    // Link active shift if cashier has one open
    let shift_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM cashier_shifts WHERE cashier_id = $1 AND outlet_id = $2 AND status = 'OPEN'",
    )
    .bind(auth.user_id)
    .bind(auth.outlet_id)
    .fetch_optional(&mut *tx)
    .await?;

    let payment_ref = format!(
        "PAY-{}-{}",
        Utc::now().format("%Y%m%d%H%M%S"),
        &Uuid::new_v4().to_string()[..5].to_uppercase()
    );

    let payment_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO payments
            (outlet_id, order_id, shift_id, payment_ref, method, provider, provider_mode,
             amount, tendered_amount, change_amount, status, idempotency_key, created_by, verified_at)
        VALUES ($1, $2, $3, $4, 'CASH', 'INTERNAL', 'INTERNAL', $5, $6, $7, 'SUCCEEDED', $8, $9, NOW())
        RETURNING id
        "#,
    )
    .bind(auth.outlet_id)
    .bind(req.order_id)
    .bind(shift_id)
    .bind(&payment_ref)
    .bind(total_amount)
    .bind(req.tendered_amount)
    .bind(change_amount)
    .bind(idem_key.as_deref())
    .bind(auth.user_id)
    .fetch_one(&mut *tx)
    .await?;

    if let Some(sid) = shift_id {
        sqlx::query(
            r#"
            INSERT INTO cash_drawer_movements (outlet_id, shift_id, movement_type, amount, reason, reference_id, created_by)
            VALUES ($1, $2, 'CASH_SALE', $3, $4, $5, $6)
            "#,
        )
        .bind(auth.outlet_id)
        .bind(sid)
        .bind(total_amount)
        .bind(format!("Pembayaran tunai {}", ord.get::<String, _>("order_number")))
        .bind(payment_id)
        .bind(auth.user_id)
        .execute(&mut *tx)
        .await?;
    }

    let outcome = finalize_verified_payment_tx(&mut tx, payment_id, Some(auth.user_id), Some(&auth.username)).await?;
    tx.commit().await?;

    notify_realtime_for_outlet(
        &state.realtime,
        auth.outlet_id,
        "PAYMENT_SUCCEEDED",
        None,
        json!({ "order_id": req.order_id, "payment_id": payment_id, "receipt_number": outcome.receipt_number }),
    );

    Ok(Json(json!({
        "payment_id": payment_id,
        "payment_ref": payment_ref,
        "status": "SUCCEEDED",
        "amount": total_amount.to_string(),
        "tendered_amount": req.tendered_amount.to_string(),
        "change_amount": change_amount.to_string(),
        "receipt_id": outcome.receipt_id,
        "receipt_number": outcome.receipt_number,
        "inventory_warnings": outcome.inventory_warnings,
        "points_earned": outcome.points_earned,
    })))
}

#[derive(Deserialize)]
pub struct InitiateElectronicReq {
    pub order_id: Uuid,
    pub method: Option<String>,
    pub payment_method: Option<String>,
}

async fn create_qris_payment(
    State(state): State<AppState>,
    auth: AuthUser,
    headers: HeaderMap,
    Json(req): Json<InitiateElectronicReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("payment.create")?;
    enforce_payment_rate_limit(
        &state.payment_write_limiter,
        &format!("payw:{}:{}", auth.outlet_id, auth.user_id),
        "Terlalu banyak permintaan pembuatan QRIS.",
    )?;
    let method = req
        .payment_method
        .as_deref()
        .or(req.method.as_deref())
        .unwrap_or("QRIS")
        .to_uppercase();
    if method != "QRIS" {
        return Err(AppError::bad_request("Endpoint ini hanya mendukung metode QRIS"));
    }
    initiate_electronic_inner(&state, &auth, &headers, req.order_id, "QRIS").await
}

async fn initiate_electronic(
    State(state): State<AppState>,
    auth: AuthUser,
    headers: HeaderMap,
    Json(req): Json<InitiateElectronicReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("payment.create")?;
    enforce_payment_rate_limit(
        &state.payment_write_limiter,
        &format!("payw:{}:{}", auth.outlet_id, auth.user_id),
        "Terlalu banyak inisiasi pembayaran elektronik.",
    )?;
    let method = req
        .method
        .as_deref()
        .or(req.payment_method.as_deref())
        .unwrap_or("")
        .to_uppercase();
    if !matches!(method.as_str(), "QRIS" | "DEBIT_CARD" | "CREDIT_CARD") {
        return Err(AppError::bad_request("Metode harus QRIS, DEBIT_CARD, atau CREDIT_CARD"));
    }
    initiate_electronic_inner(&state, &auth, &headers, req.order_id, &method).await
}

async fn initiate_electronic_inner(
    state: &AppState,
    auth: &AuthUser,
    headers: &HeaderMap,
    order_id: Uuid,
    method: &str,
) -> AppResult<Json<Value>> {
    let idem_key = headers
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    // Check idempotency BEFORE calling external provider or inserting (MT-010)
    if let Some(ref key) = idem_key {
        let existing = sqlx::query(
            r#"
            SELECT id, payment_ref, provider, provider_mode, provider_ref, provider_order_id,
                   environment, currency, amount, status, qr_code_url, qr_string, expires_at
            FROM payments
            WHERE idempotency_key = $1 AND outlet_id = $2
            "#,
        )
        .bind(key)
        .bind(auth.outlet_id)
        .fetch_optional(&state.pool)
        .await?;

        if let Some(r) = existing {
            let amt: Decimal = r.get("amount");
            let qr_str: Option<String> = r.get("qr_string");
            return Ok(Json(json!({
                "payment_id": r.get::<Uuid, _>("id"),
                "payment_ref": r.get::<String, _>("payment_ref"),
                "provider": r.get::<String, _>("provider"),
                "provider_mode": r.get::<String, _>("provider_mode"),
                "provider_ref": r.get::<Option<String>, _>("provider_ref"),
                "provider_order_id": r.get::<Option<String>, _>("provider_order_id"),
                "environment": r.get::<String, _>("environment"),
                "currency": r.get::<String, _>("currency"),
                "method": method,
                "amount": amt.to_string(),
                "status": r.get::<String, _>("status"),
                "qr_code_url": r.get::<Option<String>, _>("qr_code_url"),
                "qr_string": qr_str,
                "qr_payload": qr_str,
                "expires_at": r.get::<Option<DateTime<Utc>>, _>("expires_at").map(|d| d.to_rfc3339()),
                "idempotent_replay": true,
            })));
        }
    }

    let mut tx = state.pool.begin().await?;
    let ord = sqlx::query(
        "SELECT total_amount, status, payment_status FROM orders WHERE id = $1 AND outlet_id = $2 FOR UPDATE",
    )
    .bind(order_id)
    .bind(auth.outlet_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("Order tidak ditemukan"))?;

    let ord_status: String = ord.get("status");
    if ord_status == "CANCELLED" || ord_status == "REJECTED" {
        return Err(AppError::conflict("Order sudah dibatalkan"));
    }
    if ord.get::<String, _>("payment_status") == "PAID" {
        return Err(AppError::conflict("Order sudah lunas"));
    }
    let total_amount: Decimal = ord.get("total_amount");

    let payment_ref = format!(
        "EPAY-{}-{}",
        Utc::now().format("%Y%m%d%H%M%S"),
        &Uuid::new_v4().to_string()[..5].to_uppercase()
    );

    if method == "QRIS" {
        let provider = build_payment_provider(&state.config);
        let qris_res = provider
            .create_qris(CreateQrisRequest {
                provider_order_id: payment_ref.clone(),
                amount: total_amount,
                currency: "IDR".to_string(),
                expiry_minutes: state.config.midtrans_payment_expiry_mins,
            })
            .await
            .map_err(|e| AppError::bad_request(e.message))?;

        let payment_id: Uuid = sqlx::query_scalar(
            r#"
            INSERT INTO payments
                (outlet_id, order_id, payment_ref, method, provider, provider_mode, provider_ref,
                 provider_order_id, provider_transaction_id, provider_status, environment, currency,
                 qr_code_url, qr_string, expires_at, amount, status, idempotency_key, created_by)
            VALUES ($1, $2, $3, 'QRIS', $4, $5, $6, $7, $8, $9, $10, 'IDR', $11, $12, $13, $14, 'PENDING', $15, $16)
            RETURNING id
            "#,
        )
        .bind(auth.outlet_id)
        .bind(order_id)
        .bind(&payment_ref)
        .bind(qris_res.provider)
        .bind(qris_res.provider_mode)
        .bind(&qris_res.provider_order_id)
        .bind(&qris_res.provider_order_id)
        .bind(qris_res.provider_transaction_id.as_deref())
        .bind(&qris_res.provider_status)
        .bind(qris_res.environment)
        .bind(qris_res.qr_code_url.as_deref())
        .bind(qris_res.qr_string.as_deref())
        .bind(qris_res.expires_at)
        .bind(total_amount)
        .bind(idem_key.as_deref())
        .bind(auth.user_id)
        .fetch_one(&mut *tx)
        .await?;

        sqlx::query(
            "INSERT INTO payment_attempts (payment_id, attempt_number, status, payload) VALUES ($1, 1, 'PENDING', $2)",
        )
        .bind(payment_id)
        .bind(&qris_res.raw_metadata)
        .execute(&mut *tx)
        .await?;

        write_audit(
            &mut *tx,
            Some(auth.outlet_id),
            Some(auth.user_id),
            Some(&auth.username),
            "payment.qris.create",
            "PAYMENT",
            Some(&payment_id.to_string()),
            "SUCCESS",
            None,
            Some(json!({ "provider": qris_res.provider, "environment": qris_res.environment, "amount": total_amount.to_string() })),
        )
        .await?;

        tx.commit().await?;

        return Ok(Json(json!({
            "payment_id": payment_id,
            "payment_ref": payment_ref,
            "provider": qris_res.provider,
            "provider_mode": qris_res.provider_mode,
            "provider_ref": qris_res.provider_order_id,
            "provider_order_id": qris_res.provider_order_id,
            "environment": qris_res.environment,
            "currency": "IDR",
            "method": "QRIS",
            "amount": total_amount.to_string(),
            "status": "PENDING",
            "qr_code_url": qris_res.qr_code_url,
            "qr_string": qris_res.qr_string,
            "qr_payload": qris_res.qr_string,
            "expires_at": qris_res.expires_at.to_rfc3339(),
            "notice": if qris_res.provider == "midtrans" {
                "QRIS Dynamic aktif. Menunggu konfirmasi pembayaran terverifikasi dari Midtrans."
            } else {
                "MODE SANDBOX (non-live). Pembayaran belum dianggap lunas sampai webhook terverifikasi diterima."
            },
        })));
    }

    let provider_ref = format!("SBX-{}-{}", method, &Uuid::new_v4().to_string()[..8].to_uppercase());
    let payment_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO payments
            (outlet_id, order_id, payment_ref, method, provider, provider_mode, provider_ref,
             provider_order_id, environment, amount, status, idempotency_key, created_by)
        VALUES ($1, $2, $3, $4, 'SANDBOX_ADAPTER', 'SANDBOX', $5, $5, 'sandbox', $6, 'PENDING', $7, $8)
        RETURNING id
        "#,
    )
    .bind(auth.outlet_id)
    .bind(order_id)
    .bind(&payment_ref)
    .bind(method)
    .bind(&provider_ref)
    .bind(total_amount)
    .bind(idem_key.as_deref())
    .bind(auth.user_id)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO payment_attempts (payment_id, attempt_number, status, payload) VALUES ($1, 1, 'PENDING', $2)",
    )
    .bind(payment_id)
    .bind(json!({ "provider_mode": "SANDBOX", "method": method, "provider_ref": provider_ref }))
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(Json(json!({
        "payment_id": payment_id,
        "payment_ref": payment_ref,
        "provider": "SANDBOX_ADAPTER",
        "provider_ref": provider_ref,
        "provider_mode": "SANDBOX",
        "environment": "sandbox",
        "method": method,
        "amount": total_amount.to_string(),
        "status": "PENDING",
        "notice": "MODE SANDBOX (non-live). Pembayaran belum dianggap lunas sampai webhook terverifikasi diterima.",
        "qr_payload": format!("SANDBOX-QRIS:{provider_ref}:{total_amount}"),
    })))
}

async fn get_payment_status(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    auth.require_permission("payment.view")?;
    enforce_payment_rate_limit(
        &state.payment_read_limiter,
        &format!("payr:{}:{}", auth.outlet_id, auth.user_id),
        "Terlalu banyak permintaan status pembayaran.",
    )?;
    let r = sqlx::query(
        r#"
        SELECT p.id, p.order_id, o.order_number, p.payment_ref, p.method, p.provider,
               p.provider_mode, p.provider_ref, p.provider_order_id, p.provider_transaction_id,
               p.provider_status, p.environment, p.currency, p.amount, p.status,
               p.qr_code_url, p.qr_string, p.expires_at, p.paid_at, p.failure_reason,
               r.id AS receipt_id, r.receipt_number
        FROM payments p
        JOIN orders o ON o.id = p.order_id
        LEFT JOIN receipts r ON r.payment_id = p.id
        WHERE p.id = $1 AND p.outlet_id = $2
        "#,
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::not_found("Pembayaran tidak ditemukan"))?;

    Ok(Json(json!({
        "payment_id": r.get::<Uuid, _>("id"),
        "order_id": r.get::<Uuid, _>("order_id"),
        "order_number": r.get::<String, _>("order_number"),
        "payment_ref": r.get::<String, _>("payment_ref"),
        "method": r.get::<String, _>("method"),
        "provider": r.get::<String, _>("provider"),
        "provider_mode": r.get::<String, _>("provider_mode"),
        "provider_order_id": r.get::<Option<String>, _>("provider_order_id"),
        "provider_transaction_id": r.get::<Option<String>, _>("provider_transaction_id"),
        "provider_status": r.get::<Option<String>, _>("provider_status"),
        "environment": r.get::<String, _>("environment"),
        "currency": r.get::<String, _>("currency"),
        "amount": r.get::<Decimal, _>("amount").to_string(),
        "status": r.get::<String, _>("status"),
        "qr_code_url": r.get::<Option<String>, _>("qr_code_url"),
        "qr_string": r.get::<Option<String>, _>("qr_string"),
        "expires_at": r.get::<Option<DateTime<Utc>>, _>("expires_at").map(|d| d.to_rfc3339()),
        "paid_at": r.get::<Option<DateTime<Utc>>, _>("paid_at").map(|d| d.to_rfc3339()),
        "failure_reason": r.get::<Option<String>, _>("failure_reason"),
        "receipt_id": r.get::<Option<Uuid>, _>("receipt_id"),
        "receipt_number": r.get::<Option<String>, _>("receipt_number"),
    })))
}

async fn check_payment_status(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    auth.require_permission("payment.view")?;
    enforce_payment_rate_limit(
        &state.payment_read_limiter,
        &format!("payr:{}:{}", auth.outlet_id, auth.user_id),
        "Terlalu banyak pengecekan status pembayaran.",
    )?;
    let p = sqlx::query(
        r#"
        SELECT id, order_id, provider, provider_order_id, provider_ref, amount, status
        FROM payments
        WHERE id = $1 AND outlet_id = $2
        "#,
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::not_found("Pembayaran tidak ditemukan"))?;

    let cur_status: String = p.get("status");
    let provider_name: String = p.get("provider");
    if cur_status == "SUCCEEDED" || provider_name != "midtrans" {
        return get_payment_status(State(state), auth, Path(id)).await;
    }

    let lookup_id: String = p
        .get::<Option<String>, _>("provider_order_id")
        .or_else(|| p.get("provider_ref"))
        .ok_or_else(|| AppError::bad_request("provider_order_id belum tersedia"))?;
    let local_amount: Decimal = p.get("amount");

    let provider = build_payment_provider(&state.config);
    let prov_status = provider
        .get_status(&lookup_id)
        .await
        .map_err(|e| AppError::bad_request(e.message))?;

    if let Some(gross) = prov_status.gross_amount {
        if gross != local_amount {
            let mut tx = state.pool.begin().await?;
            sqlx::query(
                r#"
                INSERT INTO payment_reconciliation_logs
                    (outlet_id, payment_id, provider, provider_transaction_id, local_status, provider_status, reconciliation_result, details, actor_username)
                VALUES ($1, $2, 'midtrans', $3, $4, $5, 'AMOUNT_MISMATCH', $6, $7)
                "#,
            )
            .bind(auth.outlet_id)
            .bind(id)
            .bind(prov_status.provider_transaction_id.as_deref())
            .bind(&cur_status)
            .bind(&prov_status.provider_status)
            .bind(format!("Expected {local_amount}, Midtrans returned {gross}"))
            .bind(&auth.username)
            .execute(&mut *tx)
            .await?;
            tx.commit().await?;
            return Err(AppError::conflict("Nominal transaksi Midtrans tidak sesuai tagihan"));
        }
    }

    let mut tx = state.pool.begin().await?;
    let locked = sqlx::query("SELECT id, order_id, status FROM payments WHERE id = $1 AND outlet_id = $2 FOR UPDATE")
        .bind(id)
        .bind(auth.outlet_id)
        .fetch_one(&mut *tx)
        .await?;
    let locked_status: String = locked.get("status");
    let order_id: Uuid = locked.get("order_id");

    let mut settled_now = false;
    match (locked_status.as_str(), prov_status.internal_status) {
        ("PENDING" | "INITIATED", Some(InternalPaymentStatus::Succeeded)) => {
            sqlx::query(
                "UPDATE payments SET status = 'SUCCEEDED', provider_transaction_id = COALESCE($2, provider_transaction_id), provider_status = $3, verified_at = NOW(), paid_at = NOW(), updated_at = NOW() WHERE id = $1",
            )
            .bind(id)
            .bind(prov_status.provider_transaction_id.as_deref())
            .bind(&prov_status.provider_status)
            .execute(&mut *tx)
            .await?;
            let _ = finalize_verified_payment_tx(&mut tx, id, Some(auth.user_id), Some(&auth.username)).await?;
            settled_now = true;
        }
        ("PENDING" | "INITIATED", Some(InternalPaymentStatus::Expired)) => {
            sqlx::query(
                "UPDATE payments SET status = 'EXPIRED', provider_transaction_id = COALESCE($2, provider_transaction_id), provider_status = $3, failure_reason = 'QRIS kedaluwarsa', updated_at = NOW() WHERE id = $1",
            )
            .bind(id)
            .bind(prov_status.provider_transaction_id.as_deref())
            .bind(&prov_status.provider_status)
            .execute(&mut *tx)
            .await?;
        }
        ("PENDING" | "INITIATED", Some(next @ (InternalPaymentStatus::Failed | InternalPaymentStatus::Cancelled))) => {
            let next_st = next.as_str();
            sqlx::query(
                "UPDATE payments SET status = $2, provider_transaction_id = COALESCE($3, provider_transaction_id), provider_status = $4, failure_reason = 'Pembayaran dibatalkan / gagal', updated_at = NOW() WHERE id = $1",
            )
            .bind(id)
            .bind(next_st)
            .bind(prov_status.provider_transaction_id.as_deref())
            .bind(&prov_status.provider_status)
            .execute(&mut *tx)
            .await?;
        }
        ("EXPIRED" | "FAILED" | "CANCELLED", Some(InternalPaymentStatus::Succeeded)) => {
            sqlx::query(
                r#"
                INSERT INTO payment_reconciliation_logs
                    (outlet_id, payment_id, provider, provider_transaction_id, local_status, provider_status, reconciliation_result, details, actor_username)
                VALUES ($1, $2, 'midtrans', $3, $4, $5, 'TERMINAL_CONFLICT', 'Late settlement detected during inquiry; manual reconciliation required', $6)
                "#,
            )
            .bind(auth.outlet_id)
            .bind(id)
            .bind(prov_status.provider_transaction_id.as_deref())
            .bind(&locked_status)
            .bind(&prov_status.provider_status)
            .bind(&auth.username)
            .execute(&mut *tx)
            .await?;
        }
        _ => {}
    }

    tx.commit().await?;
    if settled_now {
        notify_realtime_for_outlet(
            &state.realtime,
            auth.outlet_id,
            "PAYMENT_SUCCEEDED",
            None,
            json!({ "order_id": order_id, "payment_id": id }),
        );
    }
    get_payment_status(State(state), auth, Path(id)).await
}

async fn expire_payment(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    auth.require_permission("payment.create")?;
    enforce_payment_rate_limit(
        &state.payment_write_limiter,
        &format!("payw:{}:{}", auth.outlet_id, auth.user_id),
        "Terlalu banyak permintaan expire pembayaran.",
    )?;
    let p = sqlx::query(
        "SELECT id, provider, provider_order_id, provider_ref, status FROM payments WHERE id = $1 AND outlet_id = $2",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::not_found("Pembayaran tidak ditemukan"))?;

    let status: String = p.get("status");
    if status != "PENDING" && status != "INITIATED" {
        return Err(AppError::conflict("Hanya transaksi PENDING yang dapat dibatalkan/expire"));
    }

    let lookup_id: String = p
        .get::<Option<String>, _>("provider_order_id")
        .or_else(|| p.get("provider_ref"))
        .unwrap_or_default();
    if p.get::<String, _>("provider") == "midtrans" && !lookup_id.is_empty() {
        let provider = build_payment_provider(&state.config);
        let _ = provider
            .expire(&lookup_id)
            .await
            .map_err(|e| AppError::conflict(e.message))?;
    }

    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "UPDATE payments SET status = 'EXPIRED', provider_status = 'expire', failure_reason = 'Dibatalkan / kedaluwarsa oleh kasir', updated_at = NOW() WHERE id = $1 AND outlet_id = $2 AND status IN ('PENDING', 'INITIATED')",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .execute(&mut *tx)
    .await?;

    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "payment.qris.expire",
        "PAYMENT",
        Some(&id.to_string()),
        "SUCCESS",
        None,
        None,
    )
    .await?;
    tx.commit().await?;

    Ok(Json(json!({ "ok": true, "payment_id": id, "status": "EXPIRED" })))
}

fn compute_hmac(secret: &str, body: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC key");
    mac.update(body.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

fn verify_hmac(secret: &str, body: &str, provided_hex: &str) -> bool {
    let Ok(sig_bytes) = hex::decode(provided_hex.trim()) else {
        return false;
    };
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC key");
    mac.update(body.as_bytes());
    mac.verify_slice(&sig_bytes).is_ok()
}

#[derive(Deserialize)]
pub struct SandboxSimulateReq {
    pub outcome: String, // SUCCEEDED | FAILED
    pub reason: Option<String>,
}

/// Dev/QA helper that signs and dispatches a real internal webhook call through the same verification logic.
async fn sandbox_simulate_callback(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<SandboxSimulateReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("payment.create")?;
    let row = sqlx::query("SELECT provider, provider_mode, provider_ref, status FROM payments WHERE id = $1 AND outlet_id = $2")
        .bind(id)
        .bind(auth.outlet_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::not_found("Pembayaran tidak ditemukan"))?;

    if row.get::<String, _>("provider_mode") != "SANDBOX" || row.get::<String, _>("provider") != "SANDBOX_ADAPTER" {
        return Err(AppError::forbidden("Simulasi hanya diizinkan pada SANDBOX_ADAPTER"));
    }
    let provider_ref: String = row.get::<Option<String>, _>("provider_ref").unwrap_or_default();
    let payload_str = serde_json::to_string(&json!({
        "provider_ref": provider_ref,
        "status": req.outcome.to_uppercase(),
        "reason": req.reason,
    }))
    .map_err(|e| AppError::Internal(format!("Gagal membuat payload simulasi: {e}")))?;
    let sig = compute_hmac(&state.config.payment_webhook_secret, &payload_str);

    let mut headers = HeaderMap::new();
    let sig_hdr = sig
        .parse()
        .map_err(|_| AppError::Internal("Header signature simulasi tidak valid".to_string()))?;
    headers.insert("x-signature", sig_hdr);
    process_webhook_inner(&state, &headers, &payload_str, Some(auth.user_id), Some(&auth.username)).await
}

async fn midtrans_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> AppResult<Json<Value>> {
    let ip = crate::routes::auth::client_ip_from_headers(&headers);
    enforce_payment_rate_limit(
        &state.webhook_limiter,
        &format!("wh:midtrans:{ip}"),
        "Terlalu banyak callback webhook.",
    )?;
    let midtrans = MidtransProvider::from_config(&state.config);
    let payload_hash = hex::encode(Sha256::digest(body.as_bytes()));

    let ev = match midtrans.verify_webhook(&body, &headers) {
        Ok(ev) => ev,
        Err(err) => {
            let sanitized_val: Value = serde_json::from_str::<Value>(&body)
                .map(|v| {
                    json!({
                        "order_id": v.get("order_id"),
                        "status_code": v.get("status_code"),
                        "transaction_status": v.get("transaction_status"),
                    })
                })
                .unwrap_or_else(|_| json!({ "invalid_json": true }));
            let _ = sqlx::query(
                r#"
                INSERT INTO payment_webhook_events
                    (provider, provider_event_ref, payload_hash, payload, signature_valid, processing_status, error_message, processed_at)
                VALUES ('midtrans', $1, $2, $3, FALSE, 'FAILED', $4, NOW())
                ON CONFLICT DO NOTHING
                "#,
            )
            .bind(format!("invalid:{}", &payload_hash[..24]))
            .bind(&payload_hash)
            .bind(&sanitized_val)
            .bind(&err.message)
            .execute(&state.pool)
            .await;

            let _ = write_audit(
                &state.pool,
                None,
                None,
                Some("midtrans-webhook"),
                "payment.midtrans.webhook_rejected",
                "WEBHOOK",
                None,
                "DENIED",
                Some(&err.message),
                None,
            )
            .await;

            return Err(if err.http_status == 401 {
                AppError::unauthorized(err.message)
            } else {
                AppError::bad_request(err.message)
            });
        }
    };

    let mut tx = state.pool.begin().await?;
    let inserted = sqlx::query(
        r#"
        INSERT INTO payment_webhook_events
            (provider, provider_event_ref, provider_order_id, payload_hash, payload, signature_valid, processing_status)
        VALUES ('midtrans', $1, $2, $3, $4, TRUE, 'RECEIVED')
        ON CONFLICT DO NOTHING
        "#,
    )
    .bind(&ev.provider_event_ref)
    .bind(&ev.provider_order_id)
    .bind(&payload_hash)
    .bind(&ev.raw_sanitized)
    .execute(&mut *tx)
    .await?;

    if inserted.rows_affected() == 0 {
        tx.commit().await?;
        return Ok(Json(json!({ "ok": true, "duplicate_ignored": true })));
    }

    let prow = sqlx::query(
        "SELECT id, outlet_id, order_id, amount, currency, status FROM payments WHERE provider_order_id = $1 OR provider_ref = $1 FOR UPDATE",
    )
    .bind(&ev.provider_order_id)
    .fetch_optional(&mut *tx)
    .await?;

    let Some(prow) = prow else {
        sqlx::query(
            "UPDATE payment_webhook_events SET processing_status = 'FAILED', error_message = 'Order ID tidak ditemukan', processed_at = NOW() WHERE provider = 'midtrans' AND payload_hash = $1",
        )
        .bind(&payload_hash)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        return Err(AppError::not_found("Referensi pembayaran tidak ditemukan"));
    };

    let payment_id: Uuid = prow.get("id");
    let outlet_id: Uuid = prow.get("outlet_id");
    let order_id: Uuid = prow.get("order_id");
    let local_amount: Decimal = prow.get("amount");
    let local_currency: String = prow.get("currency");
    let cur_status: String = prow.get("status");

    // Gross amount & currency integrity verification (NEVER mark SUCCEEDED on mismatch)
    if ev.currency != local_currency || ev.gross_amount != local_amount {
        sqlx::query(
            r#"
            INSERT INTO payment_reconciliation_logs
                (outlet_id, payment_id, provider, provider_transaction_id, local_status, provider_status, reconciliation_result, details, actor_username)
            VALUES ($1, $2, 'midtrans', $3, $4, $5, 'AMOUNT_MISMATCH', $6, 'midtrans-webhook')
            "#,
        )
        .bind(outlet_id)
        .bind(payment_id)
        .bind(ev.provider_transaction_id.as_deref())
        .bind(&cur_status)
        .bind(&ev.provider_status)
        .bind(format!("Expected {local_amount} {local_currency}, got {} {}", ev.gross_amount, ev.currency))
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            "UPDATE payment_webhook_events SET payment_id = $2, outlet_id = $3, processing_status = 'RECONCILE', error_message = 'AMOUNT_OR_CURRENCY_MISMATCH', processed_at = NOW() WHERE provider = 'midtrans' AND payload_hash = $1",
        )
        .bind(&payload_hash)
        .bind(payment_id)
        .bind(outlet_id)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        return Err(AppError::bad_request("Nominal atau mata uang notifikasi Midtrans tidak sesuai"));
    }

    sqlx::query("INSERT INTO payment_attempts (payment_id, attempt_number, status, payload) VALUES ($1, 2, $2, $3)")
        .bind(payment_id)
        .bind(&ev.provider_status)
        .bind(&ev.raw_sanitized)
        .execute(&mut *tx)
        .await?;

    let mut settled_now = false;
    let mut receipt_id_out: Option<Uuid> = None;
    let mut receipt_no_out: Option<String> = None;

    match (cur_status.as_str(), ev.internal_status) {
        ("SUCCEEDED" | "REFUNDED" | "PARTIALLY_REFUNDED", Some(InternalPaymentStatus::Succeeded)) => {
            sqlx::query(
                "UPDATE payment_webhook_events SET payment_id = $2, outlet_id = $3, processing_status = 'IGNORED', processed_at = NOW() WHERE provider = 'midtrans' AND payload_hash = $1",
            )
            .bind(&payload_hash)
            .bind(payment_id)
            .bind(outlet_id)
            .execute(&mut *tx)
            .await?;
            tx.commit().await?;
            return Ok(Json(json!({ "ok": true, "payment_id": payment_id, "duplicate_ignored": true })));
        }
        ("SUCCEEDED" | "REFUNDED" | "PARTIALLY_REFUNDED", _) => {
            sqlx::query(
                r#"
                INSERT INTO payment_reconciliation_logs
                    (outlet_id, payment_id, provider, provider_transaction_id, local_status, provider_status, reconciliation_result, details, actor_username)
                VALUES ($1, $2, 'midtrans', $3, $4, $5, 'TERMINAL_CONFLICT', 'Status SUCCEEDED tidak boleh berubah mundur', 'midtrans-webhook')
                "#,
            )
            .bind(outlet_id)
            .bind(payment_id)
            .bind(ev.provider_transaction_id.as_deref())
            .bind(&cur_status)
            .bind(&ev.provider_status)
            .execute(&mut *tx)
            .await?;
            sqlx::query(
                "UPDATE payment_webhook_events SET payment_id = $2, outlet_id = $3, processing_status = 'RECONCILE', processed_at = NOW() WHERE provider = 'midtrans' AND payload_hash = $1",
            )
            .bind(&payload_hash)
            .bind(payment_id)
            .bind(outlet_id)
            .execute(&mut *tx)
            .await?;
            tx.commit().await?;
            return Ok(Json(json!({ "ok": true, "payment_id": payment_id, "reconciliation_required": true })));
        }
        ("EXPIRED" | "FAILED" | "CANCELLED", Some(InternalPaymentStatus::Succeeded)) => {
            // Late settlement: require explicit reconciliation, do NOT blindly mutate terminal state
            sqlx::query(
                r#"
                INSERT INTO payment_reconciliation_logs
                    (outlet_id, payment_id, provider, provider_transaction_id, local_status, provider_status, reconciliation_result, details, actor_username)
                VALUES ($1, $2, 'midtrans', $3, $4, $5, 'TERMINAL_CONFLICT', 'Late settlement received after local EXPIRED/FAILED/CANCELLED', 'midtrans-webhook')
                "#,
            )
            .bind(outlet_id)
            .bind(payment_id)
            .bind(ev.provider_transaction_id.as_deref())
            .bind(&cur_status)
            .bind(&ev.provider_status)
            .execute(&mut *tx)
            .await?;
            sqlx::query(
                "UPDATE payment_webhook_events SET payment_id = $2, outlet_id = $3, processing_status = 'RECONCILE', processed_at = NOW() WHERE provider = 'midtrans' AND payload_hash = $1",
            )
            .bind(&payload_hash)
            .bind(payment_id)
            .bind(outlet_id)
            .execute(&mut *tx)
            .await?;
            tx.commit().await?;
            return Ok(Json(json!({ "ok": true, "payment_id": payment_id, "reconciliation_required": true })));
        }
        ("PENDING" | "INITIATED", Some(InternalPaymentStatus::Succeeded)) => {
            sqlx::query(
                "UPDATE payments SET status = 'SUCCEEDED', provider_transaction_id = COALESCE($2, provider_transaction_id), provider_status = $3, verified_at = NOW(), paid_at = NOW(), updated_at = NOW() WHERE id = $1",
            )
            .bind(payment_id)
            .bind(ev.provider_transaction_id.as_deref())
            .bind(&ev.provider_status)
            .execute(&mut *tx)
            .await?;
            let outcome = finalize_verified_payment_tx(&mut tx, payment_id, None, Some("midtrans-webhook")).await?;
            receipt_id_out = Some(outcome.receipt_id);
            receipt_no_out = Some(outcome.receipt_number);
            settled_now = true;
        }
        ("PENDING" | "INITIATED", Some(InternalPaymentStatus::Expired)) => {
            sqlx::query(
                "UPDATE payments SET status = 'EXPIRED', provider_transaction_id = COALESCE($2, provider_transaction_id), provider_status = $3, failure_reason = 'QRIS kedaluwarsa (Midtrans)', updated_at = NOW() WHERE id = $1",
            )
            .bind(payment_id)
            .bind(ev.provider_transaction_id.as_deref())
            .bind(&ev.provider_status)
            .execute(&mut *tx)
            .await?;
        }
        ("PENDING" | "INITIATED", Some(next @ (InternalPaymentStatus::Failed | InternalPaymentStatus::Cancelled))) => {
            let next_st = next.as_str();
            sqlx::query(
                "UPDATE payments SET status = $2, provider_transaction_id = COALESCE($3, provider_transaction_id), provider_status = $4, failure_reason = 'Pembayaran gagal / dibatalkan (Midtrans)', updated_at = NOW() WHERE id = $1",
            )
            .bind(payment_id)
            .bind(next_st)
            .bind(ev.provider_transaction_id.as_deref())
            .bind(&ev.provider_status)
            .execute(&mut *tx)
            .await?;
            if next_st == "FAILED" {
                sqlx::query("UPDATE orders SET payment_status = 'PAYMENT_FAILED', updated_at = NOW() WHERE id = $1 AND payment_status <> 'PAID'")
                    .bind(order_id)
                    .execute(&mut *tx)
                    .await?;
            }
        }
        (_, None) => {
            sqlx::query(
                r#"
                INSERT INTO payment_reconciliation_logs
                    (outlet_id, payment_id, provider, provider_transaction_id, local_status, provider_status, reconciliation_result, details, actor_username)
                VALUES ($1, $2, 'midtrans', $3, $4, $5, 'ERROR', 'Status provider tidak dikenal; diabaikan aman', 'midtrans-webhook')
                "#,
            )
            .bind(outlet_id)
            .bind(payment_id)
            .bind(ev.provider_transaction_id.as_deref())
            .bind(&cur_status)
            .bind(&ev.provider_status)
            .execute(&mut *tx)
            .await?;
        }
        _ => {}
    }

    sqlx::query(
        "UPDATE payment_webhook_events SET payment_id = $2, outlet_id = $3, processing_status = 'PROCESSED', processed_at = NOW() WHERE provider = 'midtrans' AND payload_hash = $1",
    )
    .bind(&payload_hash)
    .bind(payment_id)
    .bind(outlet_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    if settled_now {
        notify_realtime_for_outlet(
            &state.realtime,
            outlet_id,
            "PAYMENT_SUCCEEDED",
            None,
            json!({ "order_id": order_id, "payment_id": payment_id, "receipt_number": receipt_no_out }),
        );
    }

    Ok(Json(json!({
        "ok": true,
        "payment_id": payment_id,
        "receipt_id": receipt_id_out,
        "receipt_number": receipt_no_out,
    })))
}

async fn payment_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> AppResult<Json<Value>> {
    let ip = crate::routes::auth::client_ip_from_headers(&headers);
    enforce_payment_rate_limit(
        &state.webhook_limiter,
        &format!("wh:generic:{ip}"),
        "Terlalu banyak callback webhook.",
    )?;
    process_webhook_inner(&state, &headers, &body, None, Some("webhook")).await
}

async fn process_webhook_inner(
    state: &AppState,
    headers: &HeaderMap,
    body: &str,
    actor_id: Option<Uuid>,
    actor_username: Option<&str>,
) -> AppResult<Json<Value>> {
    let sig = headers
        .get("x-signature")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::unauthorized("Header X-Signature webhook tidak ditemukan"))?;

    if !verify_hmac(&state.config.payment_webhook_secret, body, sig) {
        return Err(AppError::unauthorized("Tanda tangan webhook (HMAC) tidak valid"));
    }

    let val: Value = serde_json::from_str(body)
        .map_err(|_| AppError::bad_request("Payload webhook bukan JSON valid"))?;
    let provider_ref = val
        .get("provider_ref")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::bad_request("provider_ref wajib ada"))?;
    let status = val
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or("FAILED")
        .to_uppercase();
    let reason = val.get("reason").and_then(|v| v.as_str());

    let mut tx = state.pool.begin().await?;
    let prow = sqlx::query("SELECT id, outlet_id, order_id, status FROM payments WHERE provider_ref = $1 FOR UPDATE")
        .bind(provider_ref)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::not_found("Referensi pembayaran tidak ditemukan"))?;

    let payment_id: Uuid = prow.get("id");
    let outlet_id: Uuid = prow.get("outlet_id");
    let order_id: Uuid = prow.get("order_id");
    let cur_status: String = prow.get("status");

    // Idempotent duplicate callback handling
    if cur_status == "SUCCEEDED" {
        return Ok(Json(json!({
            "ok": true,
            "payment_id": payment_id,
            "status": "SUCCEEDED",
            "duplicate_ignored": true,
        })));
    }

    sqlx::query("INSERT INTO payment_attempts (payment_id, attempt_number, status, payload) VALUES ($1, 2, $2, $3)")
        .bind(payment_id)
        .bind(&status)
        .bind(&val)
        .execute(&mut *tx)
        .await?;

    if status == "SUCCEEDED" {
        sqlx::query("UPDATE payments SET status = 'SUCCEEDED', verified_at = NOW(), updated_at = NOW() WHERE id = $1")
            .bind(payment_id)
            .execute(&mut *tx)
            .await?;
        let outcome = finalize_verified_payment_tx(&mut tx, payment_id, actor_id, actor_username).await?;
        tx.commit().await?;

        notify_realtime_for_outlet(
            &state.realtime,
            outlet_id,
            "PAYMENT_SUCCEEDED",
            None,
            json!({ "order_id": order_id, "payment_id": payment_id, "receipt_number": outcome.receipt_number }),
        );
        return Ok(Json(json!({
            "ok": true,
            "payment_id": payment_id,
            "status": "SUCCEEDED",
            "receipt_id": outcome.receipt_id,
            "receipt_number": outcome.receipt_number,
            "inventory_warnings": outcome.inventory_warnings,
            "points_earned": outcome.points_earned,
        })));
    } else {
        sqlx::query("UPDATE payments SET status = 'FAILED', failure_reason = $2, updated_at = NOW() WHERE id = $1")
            .bind(payment_id)
            .bind(reason.unwrap_or("Pembayaran gagal / kedaluwarsa"))
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE orders SET payment_status = 'PAYMENT_FAILED', updated_at = NOW() WHERE id = $1 AND payment_status <> 'PAID'")
            .bind(order_id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;

        notify_realtime_for_outlet(
            &state.realtime,
            outlet_id,
            "PAYMENT_FAILED",
            None,
            json!({ "order_id": order_id, "payment_id": payment_id }),
        );
        return Ok(Json(json!({
            "ok": true,
            "payment_id": payment_id,
            "status": "FAILED",
        })));
    }
}

#[derive(Deserialize)]
pub struct RefundReq {
    pub amount: Decimal,
    pub reason: String,
}

async fn refund_payment(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<RefundReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("payment.refund")?;
    enforce_payment_rate_limit(
        &state.payment_write_limiter,
        &format!("payw:{}:{}", auth.outlet_id, auth.user_id),
        "Terlalu banyak permintaan refund.",
    )?;
    if req.amount <= Decimal::ZERO || req.reason.trim().is_empty() {
        return Err(AppError::bad_request("Nominal refund dan alasan wajib diisi"));
    }

    let mut tx = state.pool.begin().await?;
    let p = sqlx::query(
        r#"
        SELECT p.id, p.order_id, p.shift_id, p.method, p.provider, p.provider_order_id, p.provider_ref,
               p.amount, p.refunded_amount, p.status, o.member_id
        FROM payments p
        JOIN orders o ON o.id = p.order_id
        WHERE p.id = $1 AND p.outlet_id = $2 FOR UPDATE OF p
        "#,
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("Pembayaran tidak ditemukan"))?;

    let status: String = p.get("status");
    if !matches!(status.as_str(), "SUCCEEDED" | "PARTIALLY_REFUNDED") {
        return Err(AppError::conflict("Hanya pembayaran berhasil yang dapat di-refund"));
    }

    let amount: Decimal = p.get("amount");
    let refunded: Decimal = p.get("refunded_amount");
    let refundable = amount - refunded;
    if req.amount > refundable {
        return Err(AppError::bad_request(format!(
            "Nominal refund melebihi batas yang dapat dikembalikan ({refundable})"
        )));
    }

    let new_refunded = (refunded + req.amount).round_dp(2);
    let new_status = if new_refunded >= amount {
        "REFUNDED"
    } else {
        "PARTIALLY_REFUNDED"
    };
    let order_id: Uuid = p.get("order_id");
    let method: String = p.get("method");
    let shift_id: Option<Uuid> = p.get("shift_id");
    let member_id: Option<Uuid> = p.get("member_id");

    let refund_id: Uuid = sqlx::query_scalar(
        "INSERT INTO refunds (outlet_id, payment_id, order_id, amount, reason, created_by) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
    )
    .bind(auth.outlet_id)
    .bind(id)
    .bind(order_id)
    .bind(req.amount)
    .bind(req.reason.trim())
    .bind(auth.user_id)
    .fetch_one(&mut *tx)
    .await?;

    let provider_name: String = p.get("provider");
    if provider_name == "midtrans" {
        let lookup_id: String = p
            .get::<Option<String>, _>("provider_order_id")
            .or_else(|| p.get("provider_ref"))
            .ok_or_else(|| AppError::bad_request("provider_order_id Midtrans tidak ditemukan"))?;
        let provider = build_payment_provider(&state.config);
        provider
            .refund(ProviderRefundRequest {
                provider_order_id: lookup_id,
                refund_key: refund_id.to_string(),
                amount: req.amount,
                reason: req.reason.trim().to_string(),
            })
            .await
            .map_err(|e| AppError::bad_request(e.message))?;
    }

    sqlx::query("UPDATE payments SET refunded_amount = $2, status = $3, updated_at = NOW() WHERE id = $1")
        .bind(id)
        .bind(new_refunded)
        .bind(new_status)
        .execute(&mut *tx)
        .await?;

    sqlx::query("UPDATE orders SET payment_status = $2, updated_at = NOW() WHERE id = $1")
        .bind(order_id)
        .bind(new_status)
        .execute(&mut *tx)
        .await?;

    if method == "CASH" {
        // Utamakan shift OPEN milik kasir yang memproses refund; jangan mengubah shift yang sudah ditutup
        let mut target_shift_id: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM cashier_shifts WHERE outlet_id = $1 AND cashier_id = $2 AND status = 'OPEN' LIMIT 1",
        )
        .bind(auth.outlet_id)
        .bind(auth.user_id)
        .fetch_optional(&mut *tx)
        .await?;

        if target_shift_id.is_none() {
            if let Some(orig_sid) = shift_id {
                let orig_open: Option<Uuid> = sqlx::query_scalar(
                    "SELECT id FROM cashier_shifts WHERE id = $1 AND outlet_id = $2 AND status = 'OPEN'",
                )
                .bind(orig_sid)
                .bind(auth.outlet_id)
                .fetch_optional(&mut *tx)
                .await?;
                target_shift_id = orig_open;
            }
        }

        if let Some(sid) = target_shift_id {
            sqlx::query(
                "INSERT INTO cash_drawer_movements (outlet_id, shift_id, movement_type, amount, reason, reference_id, created_by) VALUES ($1, $2, 'CASH_REFUND', $3, $4, $5, $6)",
            )
            .bind(auth.outlet_id)
            .bind(sid)
            .bind(req.amount)
            .bind(req.reason.trim())
            .bind(refund_id)
            .bind(auth.user_id)
            .execute(&mut *tx)
            .await?;
        }
    }

    if new_status == "REFUNDED" {
        if let Some(mid) = member_id {
            let _ = reverse_points_for_order_tx(
                &mut tx,
                auth.outlet_id,
                mid,
                order_id,
                req.reason.trim(),
                Some(auth.user_id),
            )
            .await?;
        }
    }

    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "payment.refund",
        "PAYMENT",
        Some(&id.to_string()),
        "SUCCESS",
        Some(req.reason.trim()),
        Some(json!({ "refund_id": refund_id, "amount": req.amount.to_string(), "new_status": new_status })),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(json!({ "ok": true, "refund_id": refund_id, "status": new_status })))
}
