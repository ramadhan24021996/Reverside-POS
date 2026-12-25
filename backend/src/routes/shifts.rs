use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::models::domain::calculate_expected_cash;
use crate::services::audit::write_audit;
use crate::services::pricing::load_outlet_settings_tx;
use crate::AppState;
use axum::{
    extract::{Path, State},
    routing::{get, post},
    Json, Router,
};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/shifts", get(list_shifts))
        .route("/shifts/current", get(current_shift))
        .route("/shifts/open", post(open_shift))
        .route("/shifts/:id/cash-movement", post(record_cash_movement))
        .route("/shifts/:id/close", post(close_shift))
        .route("/shifts/:id/approve", post(approve_shift))
}

async fn list_shifts(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<Vec<Value>>> {
    auth.require_permission("shift.view")?;
    let rows = sqlx::query(
        r#"
        SELECT s.*, u.full_name AS cashier_name, a.full_name AS approver_name
        FROM cashier_shifts s
        JOIN users u ON u.id = s.cashier_id
        LEFT JOIN users a ON a.id = s.approved_by
        WHERE s.outlet_id = $1
        ORDER BY s.opened_at DESC
        LIMIT 100
        "#,
    )
    .bind(auth.outlet_id)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(
        rows.into_iter()
            .map(|r| {
                json!({
                    "id": r.get::<Uuid, _>("id"),
                    "shift_number": r.get::<String, _>("shift_number"),
                    "cashier_id": r.get::<Uuid, _>("cashier_id"),
                    "cashier_name": r.get::<String, _>("cashier_name"),
                    "status": r.get::<String, _>("status"),
                    "opening_float": r.get::<Decimal, _>("opening_float").to_string(),
                    "expected_cash": r.get::<Option<Decimal>, _>("expected_cash").map(|d| d.to_string()),
                    "counted_cash": r.get::<Option<Decimal>, _>("counted_cash").map(|d| d.to_string()),
                    "variance": r.get::<Option<Decimal>, _>("variance").map(|d| d.to_string()),
                    "variance_reason": r.get::<Option<String>, _>("variance_reason"),
                    "approver_name": r.get::<Option<String>, _>("approver_name"),
                    "opened_at": r.get::<DateTime<Utc>, _>("opened_at").to_rfc3339(),
                    "closed_at": r.get::<Option<DateTime<Utc>>, _>("closed_at").map(|d| d.to_rfc3339()),
                })
            })
            .collect(),
    ))
}

async fn current_shift(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<Value>> {
    auth.require_permission("shift.view")?;
    let row = sqlx::query(
        "SELECT * FROM cashier_shifts WHERE cashier_id = $1 AND outlet_id = $2 AND status = 'OPEN' LIMIT 1",
    )
    .bind(auth.user_id)
    .bind(auth.outlet_id)
    .fetch_optional(&state.pool)
    .await?;

    let Some(s) = row else {
        return Ok(Json(json!(null)));
    };
    let sid: Uuid = s.get("id");
    let opening_float: Decimal = s.get("opening_float");
    let (cash_sales, cash_in, cash_out, cash_refunds) = fetch_cash_totals(&state.pool, sid).await?;
    let expected = calculate_expected_cash(opening_float, cash_sales, cash_in, cash_out, cash_refunds);

    let movs = sqlx::query(
        "SELECT id, movement_type, amount, reason, created_at FROM cash_drawer_movements WHERE shift_id = $1 ORDER BY created_at DESC",
    )
    .bind(sid)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(json!({
        "id": sid,
        "shift_number": s.get::<String, _>("shift_number"),
        "status": s.get::<String, _>("status"),
        "opening_float": opening_float.to_string(),
        "cash_sales": cash_sales.to_string(),
        "cash_in": cash_in.to_string(),
        "cash_out": cash_out.to_string(),
        "cash_refunds": cash_refunds.to_string(),
        "expected_cash": expected.to_string(),
        "opened_at": s.get::<DateTime<Utc>, _>("opened_at").to_rfc3339(),
        "movements": movs.into_iter().map(|m| json!({
            "id": m.get::<Uuid, _>("id"),
            "movement_type": m.get::<String, _>("movement_type"),
            "amount": m.get::<Decimal, _>("amount").to_string(),
            "reason": m.get::<String, _>("reason"),
            "created_at": m.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
        })).collect::<Vec<_>>(),
    })))
}

async fn fetch_cash_totals<'e, E>(
    executor: E,
    shift_id: Uuid,
) -> AppResult<(Decimal, Decimal, Decimal, Decimal)>
where
    E: sqlx::Executor<'e, Database = sqlx::Postgres>,
{
    let rows = sqlx::query(
        "SELECT movement_type, COALESCE(SUM(amount), 0) AS total FROM cash_drawer_movements WHERE shift_id = $1 GROUP BY movement_type",
    )
    .bind(shift_id)
    .fetch_all(executor)
    .await?;
    let mut sales = dec!(0);
    let mut cin = dec!(0);
    let mut cout = dec!(0);
    let mut refund = dec!(0);
    for r in rows {
        let t: String = r.get("movement_type");
        let v: Decimal = r.get("total");
        match t.as_str() {
            "CASH_SALE" => sales = v,
            "CASH_IN" => cin = v,
            "CASH_OUT" => cout = v,
            "CASH_REFUND" => refund = v,
            _ => {}
        }
    }
    Ok((sales, cin, cout, refund))
}

#[derive(Deserialize)]
pub struct OpenShiftReq {
    pub opening_float: Decimal,
    pub notes: Option<String>,
}

async fn open_shift(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<OpenShiftReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("shift.manage")?;
    if req.opening_float < Decimal::ZERO {
        return Err(AppError::bad_request("Modal awal tidak boleh negatif"));
    }
    let shift_number = format!(
        "SHF-{}-{}",
        Utc::now().format("%Y%m%d%H%M"),
        &Uuid::new_v4().to_string()[..4].to_uppercase()
    );
    let sid: Uuid = sqlx::query_scalar(
        "INSERT INTO cashier_shifts (outlet_id, shift_number, cashier_id, opening_float, notes) VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(auth.outlet_id)
    .bind(&shift_number)
    .bind(auth.user_id)
    .bind(req.opening_float)
    .bind(req.notes.as_deref())
    .fetch_one(&state.pool)
    .await
    .map_err(|_| AppError::conflict("Anda masih memiliki shift aktif yang belum ditutup"))?;

    write_audit(
        &state.pool,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "shift.open",
        "SHIFT",
        Some(&sid.to_string()),
        "SUCCESS",
        None,
        Some(json!({ "shift_number": shift_number, "opening_float": req.opening_float.to_string() })),
    )
    .await?;

    Ok(Json(json!({ "id": sid, "shift_number": shift_number })))
}

#[derive(Deserialize)]
pub struct CashMovementReq {
    pub movement_type: String, // CASH_IN | CASH_OUT
    pub amount: Decimal,
    pub reason: String,
}

async fn record_cash_movement(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<CashMovementReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("shift.manage")?;
    let mtype = req.movement_type.to_uppercase();
    if !matches!(mtype.as_str(), "CASH_IN" | "CASH_OUT") || req.amount <= Decimal::ZERO || req.reason.trim().is_empty() {
        return Err(AppError::bad_request("Tipe (CASH_IN/CASH_OUT), nominal positif, dan alasan wajib diisi"));
    }
    let status: String = sqlx::query_scalar(
        "SELECT status FROM cashier_shifts WHERE id = $1 AND outlet_id = $2",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::not_found("Shift tidak ditemukan"))?;
    if status != "OPEN" {
        return Err(AppError::conflict("Shift sudah ditutup dan tidak dapat diubah"));
    }
    sqlx::query(
        "INSERT INTO cash_drawer_movements (outlet_id, shift_id, movement_type, amount, reason, created_by) VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(auth.outlet_id)
    .bind(id)
    .bind(&mtype)
    .bind(req.amount)
    .bind(req.reason.trim())
    .bind(auth.user_id)
    .execute(&state.pool)
    .await?;

    write_audit(
        &state.pool,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "shift.cash_movement",
        "SHIFT",
        Some(&id.to_string()),
        "SUCCESS",
        Some(req.reason.trim()),
        Some(json!({ "type": mtype, "amount": req.amount.to_string() })),
    )
    .await?;

    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct CloseShiftReq {
    pub counted_cash: Decimal,
    pub variance_reason: Option<String>,
}

async fn close_shift(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<CloseShiftReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("shift.manage")?;
    if req.counted_cash < Decimal::ZERO {
        return Err(AppError::bad_request("Nominal kas fisik tidak boleh negatif"));
    }
    let mut tx = state.pool.begin().await?;
    let s = sqlx::query(
        "SELECT status, opening_float FROM cashier_shifts WHERE id = $1 AND outlet_id = $2 FOR UPDATE",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("Shift tidak ditemukan"))?;
    if s.get::<String, _>("status") != "OPEN" {
        return Err(AppError::conflict("Shift sudah ditutup"));
    }
    let (cash_sales, cash_in, cash_out, cash_refunds) = fetch_cash_totals(&mut *tx, id).await?;
    let opening_float: Decimal = s.get("opening_float");
    let expected = calculate_expected_cash(opening_float, cash_sales, cash_in, cash_out, cash_refunds);
    let variance = (req.counted_cash - expected).round_dp(2);

    let settings = load_outlet_settings_tx(&mut tx, auth.outlet_id).await?;
    let needs_approval = variance.abs() >= settings.shift_variance_approval_threshold;
    let final_status = if needs_approval { "PENDING_APPROVAL" } else { "CLOSED" };

    if variance != dec!(0) && req.variance_reason.as_deref().unwrap_or("").trim().is_empty() {
        return Err(AppError::bad_request(
            "Terdapat selisih kas; alasan selisih wajib diisi",
        ));
    }

    sqlx::query(
        r#"
        UPDATE cashier_shifts
        SET status = $2, expected_cash = $3, counted_cash = $4, variance = $5,
            variance_reason = $6, closed_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(id)
    .bind(final_status)
    .bind(expected)
    .bind(req.counted_cash)
    .bind(variance)
    .bind(req.variance_reason.as_deref())
    .execute(&mut *tx)
    .await?;

    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "shift.close",
        "SHIFT",
        Some(&id.to_string()),
        "SUCCESS",
        req.variance_reason.as_deref(),
        Some(json!({
            "expected_cash": expected.to_string(),
            "counted_cash": req.counted_cash.to_string(),
            "variance": variance.to_string(),
            "status": final_status,
        })),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(json!({
        "ok": true,
        "status": final_status,
        "expected_cash": expected.to_string(),
        "counted_cash": req.counted_cash.to_string(),
        "variance": variance.to_string(),
    })))
}

async fn approve_shift(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    auth.require_permission("shift.approve")?;
    let mut tx = state.pool.begin().await?;
    let s = sqlx::query(
        "SELECT cashier_id, status FROM cashier_shifts WHERE id = $1 AND outlet_id = $2 FOR UPDATE",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("Shift tidak ditemukan"))?;
    let cashier_id: Uuid = s.get("cashier_id");
    let status: String = s.get("status");
    if status != "PENDING_APPROVAL" {
        return Err(AppError::conflict("Shift tidak memerlukan persetujuan"));
    }
    // Separation of duties (PRD §3.1)
    if cashier_id == auth.user_id && !auth.roles.iter().any(|r| r == "SUPER_ADMIN" || r == "OWNER") {
        return Err(AppError::forbidden(
            "Tidak dapat menyetujui selisih kas pada shift milik sendiri",
        ));
    }
    sqlx::query("UPDATE cashier_shifts SET status = 'CLOSED', approved_by = $2, approved_at = NOW() WHERE id = $1")
        .bind(id)
        .bind(auth.user_id)
        .execute(&mut *tx)
        .await?;
    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "shift.approve_variance",
        "SHIFT",
        Some(&id.to_string()),
        "SUCCESS",
        None,
        None,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true, "status": "CLOSED" })))
}
