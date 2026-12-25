use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::models::domain::can_transition_prep_item;
use crate::services::pos_hub::{notify_realtime_for_outlet, sync_order_prep_status_tx};
use crate::AppState;
use axum::{
    extract::{Path, State},
    routing::{get, patch, post},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/preparation/:station", get(get_station_queue))
        .route("/preparation/items/:id/status", patch(update_item_status))
        .route("/preparation/items/:id/issue", post(flag_item_issue))
}

fn check_station_permission(auth: &AuthUser, station: &str, update: bool) -> AppResult<()> {
    match (station, update) {
        ("KITCHEN", false) => auth.require_permission("kitchen.view"),
        ("KITCHEN", true) => auth.require_permission("kitchen.update"),
        ("BAR", false) => auth.require_permission("bar.view"),
        ("BAR", true) => auth.require_permission("bar.update"),
        _ => Err(AppError::bad_request("Stasiun tidak valid (KITCHEN / BAR)")),
    }
}

async fn get_station_queue(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(station): Path<String>,
) -> AppResult<Json<Vec<Value>>> {
    let st = station.to_uppercase();
    check_station_permission(&auth, &st, false)?;

    let rows = sqlx::query(
        r#"
        SELECT pi.id, pi.ticket_id, pi.order_id, pi.order_item_id, pi.station_code,
               pi.product_name, pi.quantity, pi.modifiers_text, pi.notes, pi.status,
               pi.issue_flag, pi.started_at, pi.ready_at, pi.created_at,
               o.order_number, o.order_type, o.order_channel, o.external_order_ref,
               t.table_code, pt.ticket_number, u.full_name AS created_by_name
        FROM preparation_items pi
        JOIN orders o ON o.id = pi.order_id
        JOIN preparation_tickets pt ON pt.id = pi.ticket_id
        LEFT JOIN dining_tables t ON t.id = o.table_id
        LEFT JOIN users u ON u.id = o.created_by
        WHERE pt.outlet_id = $1
          AND pi.station_code = $2
          AND pi.created_at >= NOW() - INTERVAL '24 hours'
        ORDER BY
          CASE pi.status
            WHEN 'QUEUED' THEN 1
            WHEN 'ACCEPTED' THEN 2
            WHEN 'PREPARING' THEN 3
            WHEN 'READY' THEN 4
            WHEN 'CANCELLED' THEN 5
            ELSE 6
          END,
          pi.created_at ASC
        "#,
    )
    .bind(auth.outlet_id)
    .bind(&st)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(
        rows.into_iter()
            .map(|r| {
                json!({
                    "id": r.get::<Uuid, _>("id"),
                    "ticket_id": r.get::<Uuid, _>("ticket_id"),
                    "ticket_number": r.get::<String, _>("ticket_number"),
                    "order_id": r.get::<Uuid, _>("order_id"),
                    "order_number": r.get::<String, _>("order_number"),
                    "order_type": r.get::<String, _>("order_type"),
                    "order_channel": r.get::<Option<String>, _>("order_channel"),
                    "external_order_ref": r.get::<Option<String>, _>("external_order_ref"),
                    "table_code": r.get::<Option<String>, _>("table_code"),
                    "created_by_name": r.get::<Option<String>, _>("created_by_name"),
                    "station_code": r.get::<String, _>("station_code"),
                    "product_name": r.get::<String, _>("product_name"),
                    "quantity": r.get::<i32, _>("quantity"),
                    "modifiers_text": r.get::<Option<String>, _>("modifiers_text"),
                    "notes": r.get::<Option<String>, _>("notes"),
                    "status": r.get::<String, _>("status"),
                    "issue_flag": r.get::<Option<String>, _>("issue_flag"),
                    "started_at": r.get::<Option<DateTime<Utc>>, _>("started_at").map(|d| d.to_rfc3339()),
                    "ready_at": r.get::<Option<DateTime<Utc>>, _>("ready_at").map(|d| d.to_rfc3339()),
                    "created_at": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
                })
            })
            .collect(),
    ))
}

#[derive(Deserialize)]
pub struct UpdatePrepStatusReq {
    pub status: String,
    pub note: Option<String>,
}

async fn update_item_status(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdatePrepStatusReq>,
) -> AppResult<Json<Value>> {
    let target = req.status.to_uppercase();
    let mut tx = state.pool.begin().await?;
    let row = sqlx::query(
        "SELECT station_code, status, order_id, order_item_id FROM preparation_items WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("Item persiapan tidak ditemukan"))?;

    let station: String = row.get("station_code");
    let current: String = row.get("status");
    let order_id: Uuid = row.get("order_id");
    let order_item_id: Uuid = row.get("order_item_id");

    check_station_permission(&auth, &station, true)?;

    if current == target {
        return Ok(Json(json!({ "ok": true, "status": target })));
    }
    if !can_transition_prep_item(&current, &target) {
        return Err(AppError::conflict(format!(
            "Transisi status dari {current} ke {target} tidak diizinkan"
        )));
    }

    sqlx::query(
        r#"
        UPDATE preparation_items
        SET status = $2,
            started_at = CASE WHEN $2 IN ('ACCEPTED','PREPARING') AND started_at IS NULL THEN NOW() ELSE started_at END,
            ready_at = CASE WHEN $2 = 'READY' THEN NOW() ELSE ready_at END,
            updated_by = $3,
            updated_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(id)
    .bind(&target)
    .bind(auth.user_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query("UPDATE order_items SET status = $2, updated_at = NOW() WHERE id = $1")
        .bind(order_item_id)
        .bind(&target)
        .execute(&mut *tx)
        .await?;

    sqlx::query(
        "INSERT INTO preparation_status_history (preparation_item_id, from_status, to_status, changed_by, note) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(&current)
    .bind(&target)
    .bind(auth.user_id)
    .bind(req.note.as_deref())
    .execute(&mut *tx)
    .await?;

    let order_status = sync_order_prep_status_tx(&mut tx, order_id, auth.user_id).await?;
    tx.commit().await?;

    notify_realtime_for_outlet(
        &state.realtime,
        auth.outlet_id,
        "PREPARATION_UPDATED",
        None,
        json!({ "station": station, "item_id": id, "status": target, "order_id": order_id, "order_status": order_status }),
    );

    Ok(Json(json!({ "ok": true, "status": target, "order_status": order_status })))
}

#[derive(Deserialize)]
pub struct FlagIssueReq {
    pub issue: String,
}

async fn flag_item_issue(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<FlagIssueReq>,
) -> AppResult<Json<Value>> {
    let station: String = sqlx::query_scalar(
        r#"
        SELECT pi.station_code
        FROM preparation_items pi
        JOIN preparation_tickets pt ON pt.id = pi.ticket_id
        WHERE pi.id = $1 AND pt.outlet_id = $2
        "#,
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::not_found("Item persiapan tidak ditemukan"))?;
    check_station_permission(&auth, &station, true)?;

    sqlx::query("UPDATE preparation_items SET issue_flag = $2, updated_by = $3, updated_at = NOW() WHERE id = $1")
        .bind(id)
        .bind(req.issue.trim())
        .bind(auth.user_id)
        .execute(&state.pool)
        .await?;

    notify_realtime_for_outlet(
        &state.realtime,
        auth.outlet_id,
        "PREPARATION_ISSUE",
        None,
        json!({ "station": station, "item_id": id, "issue": req.issue.trim() }),
    );
    Ok(Json(json!({ "ok": true })))
}
