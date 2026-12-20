use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::services::{
    audit::write_audit,
    loyalty::reverse_points_for_order_tx,
    pos_hub::{finalize_verified_payment_tx, notify_realtime},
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
use sha2::Sha256;
use sqlx::Row;
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/payments", get(list_payments))
        .route("/payments/cash", post(pay_cash))
        .route("/payments/initiate", post(initiate_electronic))
        .route("/payments/:id/sandbox-simulate", post(sandbox_simulate_callback))
        .route("/payments/webhook", post(payment_webhook))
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

async fn pay_cash(
    State(state): State<AppState>,
    auth: AuthUser,
    headers: HeaderMap,
    Json(req): Json<CashPaymentReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("payment.create")?;
    let idem_key = headers
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let mut tx = state.pool.begin().await?;

    if let Some(ref key) = idem_key {
        let existing: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM payments WHERE idempotency_key = $1")
                .bind(key)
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
        "SELECT id FROM cashier_shifts WHERE cashier_id = $1 AND status = 'OPEN'",
    )
    .bind(auth.user_id)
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

    notify_realtime(
        &state.realtime,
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
    pub method: String, // QRIS | DEBIT_CARD | CREDIT_CARD
}

async fn initiate_electronic(
    State(state): State<AppState>,
    auth: AuthUser,
    headers: HeaderMap,
    Json(req): Json<InitiateElectronicReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("payment.create")?;
    let method = req.method.to_uppercase();
    if !matches!(method.as_str(), "QRIS" | "DEBIT_CARD" | "CREDIT_CARD") {
        return Err(AppError::bad_request("Metode harus QRIS, DEBIT_CARD, atau CREDIT_CARD"));
    }

    let idem_key = headers
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let mut tx = state.pool.begin().await?;
    let ord = sqlx::query("SELECT total_amount, status, payment_status FROM orders WHERE id = $1 FOR UPDATE")
        .bind(req.order_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::not_found("Order tidak ditemukan"))?;

    if ord.get::<String, _>("status") == "CANCELLED" {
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
    let provider_ref = format!("SBX-{}-{}", method, &Uuid::new_v4().to_string()[..8].to_uppercase());

    let payment_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO payments
            (outlet_id, order_id, payment_ref, method, provider, provider_mode, provider_ref,
             amount, status, idempotency_key, created_by)
        VALUES ($1, $2, $3, $4, 'SANDBOX_ADAPTER', 'SANDBOX', $5, $6, 'PENDING', $7, $8)
        RETURNING id
        "#,
    )
    .bind(auth.outlet_id)
    .bind(req.order_id)
    .bind(&payment_ref)
    .bind(&method)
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
        "provider_ref": provider_ref,
        "provider_mode": "SANDBOX",
        "method": method,
        "amount": total_amount.to_string(),
        "status": "PENDING",
        "notice": "MODE SANDBOX (non-live). Pembayaran belum dianggap lunas sampai webhook terverifikasi diterima.",
        "qr_payload": format!("SANDBOX-QRIS:{provider_ref}:{total_amount}"),
    })))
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
    let row = sqlx::query("SELECT provider_mode, provider_ref, status FROM payments WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::not_found("Pembayaran tidak ditemukan"))?;

    if row.get::<String, _>("provider_mode") != "SANDBOX" {
        return Err(AppError::forbidden("Simulasi hanya diizinkan pada mode SANDBOX"));
    }
    let provider_ref: String = row.get::<Option<String>, _>("provider_ref").unwrap_or_default();
    let payload_str = serde_json::to_string(&json!({
        "provider_ref": provider_ref,
        "status": req.outcome.to_uppercase(),
        "reason": req.reason,
    }))
    .unwrap();
    let sig = compute_hmac(&state.config.payment_webhook_secret, &payload_str);

    let mut headers = HeaderMap::new();
    headers.insert("x-signature", sig.parse().unwrap());
    process_webhook_inner(&state, &headers, &payload_str, Some(auth.user_id), Some(&auth.username)).await
}

async fn payment_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> AppResult<Json<Value>> {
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
    let prow = sqlx::query("SELECT id, order_id, status FROM payments WHERE provider_ref = $1 FOR UPDATE")
        .bind(provider_ref)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::not_found("Referensi pembayaran tidak ditemukan"))?;

    let payment_id: Uuid = prow.get("id");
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

        notify_realtime(
            &state.realtime,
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

        notify_realtime(
            &state.realtime,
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
    if req.amount <= Decimal::ZERO || req.reason.trim().is_empty() {
        return Err(AppError::bad_request("Nominal refund dan alasan wajib diisi"));
    }

    let mut tx = state.pool.begin().await?;
    let p = sqlx::query(
        r#"
        SELECT p.id, p.order_id, p.shift_id, p.method, p.amount, p.refunded_amount, p.status,
               o.member_id
        FROM payments p
        JOIN orders o ON o.id = p.order_id
        WHERE p.id = $1 FOR UPDATE OF p
        "#,
    )
    .bind(id)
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
        if let Some(sid) = shift_id {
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
