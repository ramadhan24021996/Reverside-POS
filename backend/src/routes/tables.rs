use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::services::audit::write_audit;
use crate::AppState;
use axum::{
    extract::{Path, State},
    routing::{get, patch, post},
    Json, Router,
};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::json;
use sqlx::Row;
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/dining-areas", get(list_areas).post(create_area))
        .route("/dining-areas/:id", patch(update_area).delete(delete_area))
        .route("/tables", get(list_tables).post(create_table))
        .route("/tables/:id", patch(update_table).delete(delete_table))
        .route("/tables/:id/status", patch(update_table_status))
        .route("/tables/transfer", post(transfer_table))
}

async fn list_areas(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<serde_json::Value>>> {
    auth.require_permission("table.view")?;
    let rows = sqlx::query(
        "SELECT id, name, sort_order, is_active FROM dining_areas WHERE outlet_id = $1 ORDER BY sort_order, name",
    )
    .bind(auth.outlet_id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| {
                json!({
                    "id": r.get::<Uuid, _>("id"),
                    "name": r.get::<String, _>("name"),
                    "sort_order": r.get::<i32, _>("sort_order"),
                    "is_active": r.get::<bool, _>("is_active"),
                })
            })
            .collect(),
    ))
}

#[derive(Deserialize)]
pub struct CreateAreaReq {
    pub name: String,
    pub sort_order: Option<i32>,
}

async fn create_area(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateAreaReq>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("table.manage")?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO dining_areas (outlet_id, name, sort_order) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(auth.outlet_id)
    .bind(req.name.trim())
    .bind(req.sort_order.unwrap_or(0))
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(json!({ "id": id })))
}

#[derive(Deserialize)]
pub struct UpdateAreaReq {
    pub name: Option<String>,
    pub sort_order: Option<i32>,
}

async fn update_area(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateAreaReq>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("table.manage")?;
    if let Some(ref n) = req.name {
        if n.trim().is_empty() {
            return Err(AppError::bad_request("Nama area tidak boleh kosong"));
        }
    }
    let res = sqlx::query(
        r#"
        UPDATE dining_areas
        SET name = COALESCE($3, name),
            sort_order = COALESCE($4, sort_order)
        WHERE id = $1 AND outlet_id = $2
        "#,
    )
    .bind(id)
    .bind(auth.outlet_id)
    .bind(req.name.as_deref().map(str::trim))
    .bind(req.sort_order)
    .execute(&state.pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Area meja tidak ditemukan"));
    }
    Ok(Json(json!({ "ok": true })))
}

async fn delete_area(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("table.manage")?;
    let used: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM dining_tables WHERE area_id = $1 AND outlet_id = $2 AND is_active = TRUE",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_one(&state.pool)
    .await?;
    if used > 0 {
        return Err(AppError::conflict(
            "Area masih memiliki meja aktif. Pindahkan atau hapus meja terlebih dahulu.",
        ));
    }
    let res = sqlx::query("DELETE FROM dining_areas WHERE id = $1 AND outlet_id = $2")
        .bind(id)
        .bind(auth.outlet_id)
        .execute(&state.pool)
        .await
        .map_err(|_| AppError::conflict("Area tidak dapat dihapus karena masih dirujuk data lama"))?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Area meja tidak ditemukan"));
    }
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct UpdateTableReq {
    pub area_id: Option<Uuid>,
    pub table_code: Option<String>,
    pub capacity: Option<i32>,
}

async fn update_table(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateTableReq>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("table.manage")?;
    if let Some(c) = req.capacity {
        if c < 1 {
            return Err(AppError::bad_request("Kapasitas meja minimal 1"));
        }
    }
    let res = sqlx::query(
        r#"
        UPDATE dining_tables
        SET area_id = COALESCE($3, area_id),
            table_code = COALESCE($4, table_code),
            capacity = COALESCE($5, capacity),
            updated_at = NOW()
        WHERE id = $1 AND outlet_id = $2 AND is_active = TRUE
        "#,
    )
    .bind(id)
    .bind(auth.outlet_id)
    .bind(req.area_id)
    .bind(req.table_code.as_deref().map(|s| s.trim().to_uppercase()))
    .bind(req.capacity)
    .execute(&state.pool)
    .await
    .map_err(|_| AppError::conflict("Kode meja sudah digunakan atau area tidak valid"))?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Meja tidak ditemukan"));
    }
    Ok(Json(json!({ "ok": true })))
}

async fn delete_table(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("table.manage")?;
    let active_order: Option<Option<Uuid>> = sqlx::query_scalar(
        "SELECT active_order_id FROM dining_tables WHERE id = $1 AND outlet_id = $2 AND is_active = TRUE",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&state.pool)
    .await?;
    let Some(ord_opt) = active_order else {
        return Err(AppError::not_found("Meja tidak ditemukan"));
    };
    if ord_opt.is_some() {
        return Err(AppError::conflict(
            "Meja sedang memiliki order aktif. Pindahkan atau selesaikan order terlebih dahulu.",
        ));
    }
    sqlx::query(
        "UPDATE dining_tables SET is_active = FALSE, updated_at = NOW() WHERE id = $1 AND outlet_id = $2",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .execute(&state.pool)
    .await?;
    Ok(Json(json!({ "ok": true })))
}

async fn list_tables(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<serde_json::Value>>> {
    auth.require_permission("table.view")?;
    let rows = sqlx::query(
        r#"
        SELECT t.id, t.area_id, a.name AS area_name, t.table_code, t.capacity, t.status,
               t.active_order_id, t.assigned_waiter_id,
               o.order_number, o.status AS order_status, o.payment_status, o.total_amount
        FROM dining_tables t
        JOIN dining_areas a ON a.id = t.area_id
        LEFT JOIN orders o ON o.id = t.active_order_id
        WHERE t.outlet_id = $1 AND t.is_active = TRUE
        ORDER BY a.sort_order, t.table_code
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
                    "area_id": r.get::<Uuid, _>("area_id"),
                    "area_name": r.get::<String, _>("area_name"),
                    "table_code": r.get::<String, _>("table_code"),
                    "capacity": r.get::<i32, _>("capacity"),
                    "status": r.get::<String, _>("status"),
                    "active_order_id": r.get::<Option<Uuid>, _>("active_order_id"),
                    "order_number": r.get::<Option<String>, _>("order_number"),
                    "order_status": r.get::<Option<String>, _>("order_status"),
                    "payment_status": r.get::<Option<String>, _>("payment_status"),
                    "order_total": r.get::<Option<Decimal>, _>("total_amount").map(|d| d.to_string()),
                })
            })
            .collect(),
    ))
}

#[derive(Deserialize)]
pub struct CreateTableReq {
    pub area_id: Uuid,
    pub table_code: String,
    pub capacity: i32,
}

async fn create_table(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateTableReq>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("table.manage")?;
    if req.table_code.trim().is_empty() || req.capacity <= 0 {
        return Err(AppError::bad_request("Kode meja dan kapasitas valid wajib diisi"));
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO dining_tables (outlet_id, area_id, table_code, capacity) VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(auth.outlet_id)
    .bind(req.area_id)
    .bind(req.table_code.trim().to_uppercase())
    .bind(req.capacity)
    .fetch_one(&state.pool)
    .await
    .map_err(|_| AppError::conflict("Kode meja sudah ada"))?;
    Ok(Json(json!({ "id": id })))
}

#[derive(Deserialize)]
pub struct UpdateTableStatusReq {
    pub status: String,
}

async fn update_table_status(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateTableStatusReq>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("table.manage")?;
    let status = req.status.to_uppercase();
    if !matches!(
        status.as_str(),
        "AVAILABLE" | "RESERVED" | "CLEANING" | "OUT_OF_SERVICE"
    ) {
        return Err(AppError::bad_request(
            "Status manual hanya boleh AVAILABLE, RESERVED, CLEANING, atau OUT_OF_SERVICE",
        ));
    }

    let active_order: Option<Uuid> = sqlx::query_scalar(
        "SELECT active_order_id FROM dining_tables WHERE id = $1 AND outlet_id = $2 AND is_active = TRUE",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::not_found("Meja tidak ditemukan"))?;

    if active_order.is_some() && matches!(status.as_str(), "AVAILABLE" | "OUT_OF_SERVICE") {
        return Err(AppError::conflict(
            "Meja sedang memiliki order aktif; selesaikan atau pindahkan order terlebih dahulu",
        ));
    }

    sqlx::query("UPDATE dining_tables SET status = $2, updated_at = NOW() WHERE id = $1 AND outlet_id = $3")
        .bind(id)
        .bind(&status)
        .bind(auth.outlet_id)
        .execute(&state.pool)
        .await?;

    state.realtime.publish_for_outlet(auth.outlet_id, "TABLE_UPDATED", Some("table.view"), json!({ "table_id": id, "status": status }));
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct TransferTableReq {
    pub from_table_id: Uuid,
    pub to_table_id: Uuid,
}

async fn transfer_table(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<TransferTableReq>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("table.manage")?;
    if req.from_table_id == req.to_table_id {
        return Err(AppError::bad_request("Meja asal dan tujuan harus berbeda"));
    }
    let mut tx = state.pool.begin().await?;
    // Kunci 2 baris meja secara terurut (UUID) untuk mencegah deadlock saat transfer saling silang
    let (first_id, second_id) = if req.from_table_id < req.to_table_id {
        (req.from_table_id, req.to_table_id)
    } else {
        (req.to_table_id, req.from_table_id)
    };
    let locked_rows = sqlx::query(
        "SELECT id, active_order_id, status, table_code FROM dining_tables WHERE id IN ($1, $2) AND outlet_id = $3 AND is_active = TRUE ORDER BY id FOR UPDATE",
    )
    .bind(first_id)
    .bind(second_id)
    .bind(auth.outlet_id)
    .fetch_all(&mut *tx)
    .await?;

    let from = locked_rows
        .iter()
        .find(|r| r.get::<Uuid, _>("id") == req.from_table_id)
        .ok_or_else(|| AppError::not_found("Meja asal tidak ditemukan"))?;
    let to = locked_rows
        .iter()
        .find(|r| r.get::<Uuid, _>("id") == req.to_table_id)
        .ok_or_else(|| AppError::not_found("Meja tujuan tidak ditemukan"))?;

    let order_id: Option<Uuid> = from.get("active_order_id");
    let Some(oid) = order_id else {
        return Err(AppError::bad_request("Meja asal tidak memiliki order aktif"));
    };
    let to_active: Option<Uuid> = to.get("active_order_id");
    let to_status: String = to.get("status");
    if to_active.is_some() || to_status == "OUT_OF_SERVICE" {
        return Err(AppError::conflict("Meja tujuan tidak tersedia"));
    }

    sqlx::query("UPDATE orders SET table_id = $2, updated_at = NOW() WHERE id = $1 AND outlet_id = $3")
        .bind(oid)
        .bind(req.to_table_id)
        .bind(auth.outlet_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("UPDATE dining_tables SET active_order_id = NULL, status = 'CLEANING', updated_at = NOW() WHERE id = $1 AND outlet_id = $2")
        .bind(req.from_table_id)
        .bind(auth.outlet_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("UPDATE dining_tables SET active_order_id = $2, status = 'OCCUPIED', updated_at = NOW() WHERE id = $1 AND outlet_id = $3")
        .bind(req.to_table_id)
        .bind(oid)
        .bind(auth.outlet_id)
        .execute(&mut *tx)
        .await?;

    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "table.transfer",
        "ORDER",
        Some(&oid.to_string()),
        "SUCCESS",
        None,
        Some(json!({
            "from": from.get::<String, _>("table_code"),
            "to": to.get::<String, _>("table_code"),
        })),
    )
    .await?;

    tx.commit().await?;
    state.realtime.publish_for_outlet(auth.outlet_id, "TABLE_UPDATED", Some("table.view"), json!({ "order_id": oid }));
    Ok(Json(json!({ "ok": true })))
}
