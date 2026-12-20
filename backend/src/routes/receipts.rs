use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::services::audit::write_audit;
use crate::AppState;
use axum::{
    extract::{Path, Query, State},
    http::HeaderValue,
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
        .route("/receipts", get(list_receipts))
        .route("/receipts/:id", get(get_receipt))
        .route("/receipts/:id/reprint", post(reprint_receipt))
}

#[derive(Deserialize)]
pub struct PageQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

async fn list_receipts(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(page): Query<PageQuery>,
) -> AppResult<axum::response::Response> {
    auth.require_permission("receipt.view")?;
    let limit = page.limit.unwrap_or(200).clamp(1, 500);
    let offset = page.offset.unwrap_or(0).max(0);
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM receipts WHERE outlet_id = $1")
        .bind(auth.outlet_id)
        .fetch_one(&state.pool)
        .await?;

    let rows = sqlx::query(
        r#"
        SELECT r.id, r.order_id, r.payment_id, r.receipt_number, r.snapshot, r.reprint_count, r.issued_at
        FROM receipts r
        WHERE r.outlet_id = $1
        ORDER BY r.issued_at DESC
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
                "payment_id": r.get::<Uuid, _>("payment_id"),
                "receipt_number": r.get::<String, _>("receipt_number"),
                "snapshot": r.get::<Value, _>("snapshot"),
                "reprint_count": r.get::<i32, _>("reprint_count"),
                "issued_at": r.get::<DateTime<Utc>, _>("issued_at").to_rfc3339(),
            })
        })
        .collect();

    let mut resp = Json(data).into_response();
    if let Ok(v) = HeaderValue::from_str(&total.to_string()) {
        resp.headers_mut().insert("x-total-count", v);
    }
    Ok(resp)
}

async fn get_receipt(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    auth.require_permission("receipt.view")?;
    let r = sqlx::query(
        "SELECT id, order_id, payment_id, receipt_number, snapshot, reprint_count, issued_at FROM receipts WHERE id = $1 AND outlet_id = $2",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::not_found("Struk tidak ditemukan"))?;

    Ok(Json(json!({
        "id": r.get::<Uuid, _>("id"),
        "order_id": r.get::<Uuid, _>("order_id"),
        "payment_id": r.get::<Uuid, _>("payment_id"),
        "receipt_number": r.get::<String, _>("receipt_number"),
        "snapshot": r.get::<Value, _>("snapshot"),
        "reprint_count": r.get::<i32, _>("reprint_count"),
        "issued_at": r.get::<DateTime<Utc>, _>("issued_at").to_rfc3339(),
    })))
}

async fn reprint_receipt(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    auth.require_permission("receipt.reprint")?;
    let mut tx = state.pool.begin().await?;
    let r = sqlx::query(
        "UPDATE receipts SET reprint_count = reprint_count + 1 WHERE id = $1 AND outlet_id = $2 RETURNING receipt_number, reprint_count, snapshot",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("Struk tidak ditemukan"))?;

    let receipt_number: String = r.get("receipt_number");
    let count: i32 = r.get("reprint_count");

    sqlx::query(
        "INSERT INTO receipt_delivery_logs (receipt_id, action, channel, actor_id) VALUES ($1, 'REPRINT', 'PRINT', $2)",
    )
    .bind(id)
    .bind(auth.user_id)
    .execute(&mut *tx)
    .await?;

    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "receipt.reprint",
        "RECEIPT",
        Some(&id.to_string()),
        "SUCCESS",
        None,
        Some(json!({ "receipt_number": receipt_number, "reprint_count": count })),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(json!({
        "ok": true,
        "receipt_number": receipt_number,
        "reprint_count": count,
        "snapshot": r.get::<Value, _>("snapshot"),
    })))
}
