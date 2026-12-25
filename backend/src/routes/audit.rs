use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::services::audit::write_audit;
use crate::AppState;
use axum::{
    extract::{Query, State},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/audit-logs", get(list_audit_logs))
        .route("/settings", get(get_settings).put(update_settings))
        .route("/outbox", get(list_outbox))
}

#[derive(Deserialize)]
pub struct AuditQuery {
    pub action: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

async fn list_audit_logs(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(q): Query<AuditQuery>,
) -> AppResult<axum::response::Response> {
    auth.require_permission("audit.view")?;
    let limit = q.limit.unwrap_or(150).clamp(1, 500);
    let offset = q.offset.unwrap_or(0).max(0);
    let act_f = q.action.as_deref().filter(|s| !s.is_empty()).map(|s| format!("%{s}%"));

    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_logs WHERE outlet_id = $1 AND ($2::TEXT IS NULL OR action ILIKE $2)",
    )
    .bind(auth.outlet_id)
    .bind(act_f.as_deref())
    .fetch_one(&state.pool)
    .await?;

    let rows = sqlx::query(
        r#"
        SELECT id, actor_username, action, resource_type, resource_id, outcome, reason, metadata, created_at
        FROM audit_logs
        WHERE outlet_id = $1 AND ($2::TEXT IS NULL OR action ILIKE $2)
        ORDER BY created_at DESC
        LIMIT $3 OFFSET $4
        "#,
    )
    .bind(auth.outlet_id)
    .bind(act_f.as_deref())
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.pool)
    .await?;

    let data: Vec<Value> = rows
        .into_iter()
        .map(|r| json!({
            "id": r.get::<uuid::Uuid, _>("id"),
            "actor_username": r.get::<Option<String>, _>("actor_username"),
            "action": r.get::<String, _>("action"),
            "resource_type": r.get::<String, _>("resource_type"),
            "resource_id": r.get::<Option<String>, _>("resource_id"),
            "outcome": r.get::<String, _>("outcome"),
            "reason": r.get::<Option<String>, _>("reason"),
            "metadata": r.get::<Option<Value>, _>("metadata"),
            "created_at": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
        }))
        .collect();

    let mut resp = axum::response::IntoResponse::into_response(Json(data));
    if let Ok(v) = axum::http::HeaderValue::from_str(&total.to_string()) {
        resp.headers_mut().insert("x-total-count", v);
    }
    Ok(resp)
}

async fn get_settings(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<Value>> {
    let row = sqlx::query(
        r#"
        SELECT o.name, o.address, o.phone, s.*
        FROM outlets o
        JOIN outlet_settings s ON s.outlet_id = o.id
        WHERE o.id = $1
        "#,
    )
    .bind(auth.outlet_id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(json!({
        "outlet_id": auth.outlet_id,
        "outlet_name": row.get::<String, _>("name"),
        "outlet_address": row.get::<Option<String>, _>("address"),
        "outlet_phone": row.get::<Option<String>, _>("phone"),
        "timezone": row.get::<String, _>("timezone"),
        "currency": row.get::<String, _>("currency"),
        "business_day_cutoff": row.get::<String, _>("business_day_cutoff"),
        "tax_enabled": row.get::<bool, _>("tax_enabled"),
        "tax_rate": row.get::<Decimal, _>("tax_rate").to_string(),
        "service_charge_enabled": row.get::<bool, _>("service_charge_enabled"),
        "service_charge_rate": row.get::<Decimal, _>("service_charge_rate").to_string(),
        "stock_deduction_trigger": row.get::<String, _>("stock_deduction_trigger"),
        "negative_stock_policy": row.get::<String, _>("negative_stock_policy"),
        "loyalty_earn_amount_per_point": row.get::<Decimal, _>("loyalty_earn_amount_per_point").to_string(),
        "loyalty_redeem_value_per_point": row.get::<Decimal, _>("loyalty_redeem_value_per_point").to_string(),
        "receipt_footer": row.get::<Option<String>, _>("receipt_footer"),
        "payment_provider_mode": row.get::<String, _>("payment_provider_mode"),
        "shift_variance_approval_threshold": row.get::<Decimal, _>("shift_variance_approval_threshold").to_string(),
    })))
}

#[derive(Deserialize)]
pub struct UpdateSettingsReq {
    pub outlet_name: Option<String>,
    pub outlet_address: Option<String>,
    pub outlet_phone: Option<String>,
    pub tax_enabled: Option<bool>,
    pub tax_rate: Option<Decimal>,
    pub service_charge_enabled: Option<bool>,
    pub service_charge_rate: Option<Decimal>,
    pub stock_deduction_trigger: Option<String>,
    pub negative_stock_policy: Option<String>,
    pub loyalty_earn_amount_per_point: Option<Decimal>,
    pub loyalty_redeem_value_per_point: Option<Decimal>,
    pub receipt_footer: Option<String>,
    pub shift_variance_approval_threshold: Option<Decimal>,
}

async fn update_settings(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<UpdateSettingsReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("settings.manage")?;
    if let Some(ref trigger) = req.stock_deduction_trigger {
        if !matches!(trigger.as_str(), "PAYMENT_SUCCEEDED" | "ORDER_SUBMITTED") {
            return Err(AppError::bad_request("stock_deduction_trigger tidak valid"));
        }
    }
    if let Some(ref pol) = req.negative_stock_policy {
        if !matches!(pol.as_str(), "WARN" | "BLOCK" | "ALLOW") {
            return Err(AppError::bad_request("negative_stock_policy tidak valid"));
        }
    }

    let mut tx = state.pool.begin().await?;
    sqlx::query(
        r#"
        UPDATE outlets
        SET name = COALESCE($2, name),
            address = COALESCE($3, address),
            phone = COALESCE($4, phone),
            updated_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(auth.outlet_id)
    .bind(req.outlet_name.as_deref())
    .bind(req.outlet_address.as_deref())
    .bind(req.outlet_phone.as_deref())
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        UPDATE outlet_settings
        SET tax_enabled = COALESCE($2, tax_enabled),
            tax_rate = COALESCE($3, tax_rate),
            service_charge_enabled = COALESCE($4, service_charge_enabled),
            service_charge_rate = COALESCE($5, service_charge_rate),
            stock_deduction_trigger = COALESCE($6, stock_deduction_trigger),
            negative_stock_policy = COALESCE($7, negative_stock_policy),
            loyalty_earn_amount_per_point = COALESCE($8, loyalty_earn_amount_per_point),
            loyalty_redeem_value_per_point = COALESCE($9, loyalty_redeem_value_per_point),
            receipt_footer = COALESCE($10, receipt_footer),
            shift_variance_approval_threshold = COALESCE($11, shift_variance_approval_threshold),
            updated_by = $12,
            updated_at = NOW()
        WHERE outlet_id = $1
        "#,
    )
    .bind(auth.outlet_id)
    .bind(req.tax_enabled)
    .bind(req.tax_rate)
    .bind(req.service_charge_enabled)
    .bind(req.service_charge_rate)
    .bind(req.stock_deduction_trigger.as_deref())
    .bind(req.negative_stock_policy.as_deref())
    .bind(req.loyalty_earn_amount_per_point)
    .bind(req.loyalty_redeem_value_per_point)
    .bind(req.receipt_footer.as_deref())
    .bind(req.shift_variance_approval_threshold)
    .bind(auth.user_id)
    .execute(&mut *tx)
    .await?;

    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "settings.update",
        "OUTLET_SETTINGS",
        Some(&auth.outlet_id.to_string()),
        "SUCCESS",
        None,
        Some(json!({
            "stock_deduction_trigger": req.stock_deduction_trigger,
            "negative_stock_policy": req.negative_stock_policy,
        })),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

async fn list_outbox(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<Vec<Value>>> {
    auth.require_permission("audit.view")?;
    let rows = sqlx::query(
        "SELECT id, event_type, aggregate_type, aggregate_id, payload, status, attempts, max_attempts, last_error, created_at, published_at FROM outbox_events WHERE outlet_id = $1 ORDER BY created_at DESC LIMIT 100",
    )
    .bind(auth.outlet_id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| json!({
                "id": r.get::<uuid::Uuid, _>("id"),
                "event_type": r.get::<String, _>("event_type"),
                "aggregate_type": r.get::<String, _>("aggregate_type"),
                "aggregate_id": r.get::<uuid::Uuid, _>("aggregate_id"),
                "payload": r.get::<Value, _>("payload"),
                "status": r.get::<String, _>("status"),
                "attempts": r.get::<i32, _>("attempts"),
                "max_attempts": r.get::<i32, _>("max_attempts"),
                "last_error": r.get::<Option<String>, _>("last_error"),
                "created_at": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
                "published_at": r.get::<Option<DateTime<Utc>>, _>("published_at").map(|d| d.to_rfc3339()),
            }))
            .collect(),
    ))
}
