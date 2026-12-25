use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::services::audit::write_audit;
use crate::AppState;
use axum::{
    extract::{Path, Query, State},
    routing::{get, patch, post},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::json;
use sqlx::Row;
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/customers", get(list_customers).post(create_customer))
        .route("/customers/:id", patch(update_customer))
        .route("/members", get(list_members).post(register_member))
        .route("/members/:id/ledger", get(member_ledger))
        .route("/members/:id/adjust", post(adjust_points))
}

#[derive(Deserialize)]
pub struct SearchQuery {
    pub q: Option<String>,
}

async fn list_customers(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<SearchQuery>,
) -> AppResult<Json<Vec<serde_json::Value>>> {
    auth.require_permission("customer.view")?;
    let pattern = format!("%{}%", query.q.unwrap_or_default().trim());
    let rows = sqlx::query(
        r#"
        SELECT c.id, c.display_name, c.phone, c.email, c.notes, c.is_active, c.created_at,
               m.id AS member_id, m.member_code, m.tier,
               COALESCE((SELECT SUM(pl.points_delta) FROM points_ledger pl WHERE pl.member_id = m.id), 0)::BIGINT AS points_balance
        FROM customers c
        LEFT JOIN members m ON m.customer_id = c.id
        WHERE c.outlet_id = $1
          AND ($2 = '%%' OR c.display_name ILIKE $2 OR c.phone ILIKE $2 OR c.email ILIKE $2 OR m.member_code ILIKE $2)
        ORDER BY c.display_name
        LIMIT 200
        "#,
    )
    .bind(auth.outlet_id)
    .bind(&pattern)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(
        rows.into_iter()
            .map(|r| {
                json!({
                    "id": r.get::<Uuid, _>("id"),
                    "display_name": r.get::<String, _>("display_name"),
                    "phone": r.get::<Option<String>, _>("phone"),
                    "email": r.get::<Option<String>, _>("email"),
                    "notes": r.get::<Option<String>, _>("notes"),
                    "is_active": r.get::<bool, _>("is_active"),
                    "member_id": r.get::<Option<Uuid>, _>("member_id"),
                    "member_code": r.get::<Option<String>, _>("member_code"),
                    "tier": r.get::<Option<String>, _>("tier"),
                    "points_balance": r.get::<i64, _>("points_balance"),
                    "created_at": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
                })
            })
            .collect(),
    ))
}

#[derive(Deserialize)]
pub struct CreateCustomerReq {
    pub display_name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub notes: Option<String>,
    pub register_as_member: Option<bool>,
}

async fn create_customer(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateCustomerReq>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("customer.manage")?;
    if req.display_name.trim().is_empty() {
        return Err(AppError::bad_request("Nama pelanggan wajib diisi"));
    }
    let mut tx = state.pool.begin().await?;
    let cid: Uuid = sqlx::query_scalar(
        "INSERT INTO customers (outlet_id, display_name, phone, email, notes) VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(auth.outlet_id)
    .bind(req.display_name.trim())
    .bind(req.phone.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.email.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.notes.as_deref())
    .fetch_one(&mut *tx)
    .await
    .map_err(|_| AppError::conflict("Nomor telepon pelanggan sudah terdaftar"))?;

    let mut member_code: Option<String> = None;
    if req.register_as_member.unwrap_or(false) {
        let code = format!("MBR-{}", &Uuid::new_v4().to_string()[..6].to_uppercase());
        sqlx::query("INSERT INTO members (outlet_id, customer_id, member_code) VALUES ($1, $2, $3)")
            .bind(auth.outlet_id)
            .bind(cid)
            .bind(&code)
            .execute(&mut *tx)
            .await?;
        member_code = Some(code);
    }

    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "customer.create",
        "CUSTOMER",
        Some(&cid.to_string()),
        "SUCCESS",
        None,
        Some(json!({ "display_name": req.display_name, "member_code": member_code })),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(json!({ "id": cid, "member_code": member_code })))
}

#[derive(Deserialize)]
pub struct UpdateCustomerReq {
    pub display_name: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub notes: Option<String>,
}

async fn update_customer(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateCustomerReq>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("customer.manage")?;
    let updated = sqlx::query(
        r#"
        UPDATE customers
        SET display_name = COALESCE($2, display_name),
            phone = COALESCE($3, phone),
            email = COALESCE($4, email),
            notes = COALESCE($5, notes),
            updated_at = NOW()
        WHERE id = $1 AND outlet_id = $6
        "#,
    )
    .bind(id)
    .bind(req.display_name.as_deref().map(str::trim))
    .bind(req.phone.as_deref().map(str::trim))
    .bind(req.email.as_deref().map(str::trim))
    .bind(req.notes.as_deref())
    .bind(auth.outlet_id)
    .execute(&state.pool)
    .await?;
    if updated.rows_affected() == 0 {
        return Err(AppError::not_found("Pelanggan tidak ditemukan pada outlet ini"));
    }
    Ok(Json(json!({ "ok": true })))
}

async fn list_members(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<serde_json::Value>>> {
    auth.require_permission("customer.view")?;
    let rows = sqlx::query(
        r#"
        SELECT m.id, m.customer_id, m.member_code, m.tier, m.is_active, m.joined_at,
               c.display_name, c.phone, c.email,
               COALESCE((SELECT SUM(pl.points_delta) FROM points_ledger pl WHERE pl.member_id = m.id), 0)::BIGINT AS points_balance
        FROM members m
        JOIN customers c ON c.id = m.customer_id
        WHERE m.outlet_id = $1
        ORDER BY m.joined_at DESC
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
                    "customer_id": r.get::<Uuid, _>("customer_id"),
                    "member_code": r.get::<String, _>("member_code"),
                    "tier": r.get::<String, _>("tier"),
                    "is_active": r.get::<bool, _>("is_active"),
                    "display_name": r.get::<String, _>("display_name"),
                    "phone": r.get::<Option<String>, _>("phone"),
                    "email": r.get::<Option<String>, _>("email"),
                    "points_balance": r.get::<i64, _>("points_balance"),
                    "joined_at": r.get::<DateTime<Utc>, _>("joined_at").to_rfc3339(),
                })
            })
            .collect(),
    ))
}

#[derive(Deserialize)]
pub struct RegisterMemberReq {
    pub customer_id: Uuid,
    pub tier: Option<String>,
}

async fn register_member(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<RegisterMemberReq>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("customer.manage")?;
    let customer_exists: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM customers WHERE id = $1 AND outlet_id = $2",
    )
    .bind(req.customer_id)
    .bind(auth.outlet_id)
    .fetch_optional(&state.pool)
    .await?;
    if customer_exists.is_none() {
        return Err(AppError::not_found("Pelanggan tidak ditemukan pada outlet ini"));
    }
    let code = format!("MBR-{}", &Uuid::new_v4().to_string()[..6].to_uppercase());
    let tier = req.tier.unwrap_or_else(|| "REGULAR".to_string());
    let mid: Uuid = sqlx::query_scalar(
        "INSERT INTO members (outlet_id, customer_id, member_code, tier) VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(auth.outlet_id)
    .bind(req.customer_id)
    .bind(&code)
    .bind(&tier)
    .fetch_one(&state.pool)
    .await
    .map_err(|_| AppError::conflict("Pelanggan sudah terdaftar sebagai member"))?;

    write_audit(
        &state.pool,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "member.register",
        "MEMBER",
        Some(&mid.to_string()),
        "SUCCESS",
        None,
        Some(json!({ "member_code": code, "tier": tier })),
    )
    .await?;

    Ok(Json(json!({ "id": mid, "member_code": code })))
}

async fn member_ledger(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Vec<serde_json::Value>>> {
    auth.require_permission("customer.view")?;
    let rows = sqlx::query(
        r#"
        SELECT id, entry_type, points_delta, order_id, source_ref, reason, created_at
        FROM points_ledger
        WHERE member_id = $1 AND outlet_id = $2
        ORDER BY created_at DESC
        LIMIT 200
        "#,
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| {
                json!({
                    "id": r.get::<Uuid, _>("id"),
                    "entry_type": r.get::<String, _>("entry_type"),
                    "points_delta": r.get::<i32, _>("points_delta"),
                    "order_id": r.get::<Option<Uuid>, _>("order_id"),
                    "source_ref": r.get::<String, _>("source_ref"),
                    "reason": r.get::<Option<String>, _>("reason"),
                    "created_at": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
                })
            })
            .collect(),
    ))
}

#[derive(Deserialize)]
pub struct AdjustPointsReq {
    pub points_delta: i32,
    pub reason: String,
}

async fn adjust_points(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<AdjustPointsReq>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("customer.manage")?;
    if req.points_delta == 0 || req.reason.trim().is_empty() {
        return Err(AppError::bad_request("Jumlah poin dan alasan wajib diisi"));
    }
    let mut tx = state.pool.begin().await?;
    // Kunci baris member dalam outlet yang sama agar 2 penyesuaian poin bersamaan tidak race
    let member_exists: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM members WHERE id = $1 AND outlet_id = $2 FOR UPDATE",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&mut *tx)
    .await?;
    if member_exists.is_none() {
        return Err(AppError::not_found("Member tidak ditemukan pada outlet ini"));
    }
    let bal: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(points_delta), 0)::BIGINT FROM points_ledger WHERE member_id = $1 AND outlet_id = $2",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_one(&mut *tx)
    .await?;
    if bal + (req.points_delta as i64) < 0 {
        return Err(AppError::bad_request("Saldo poin tidak mencukupi"));
    }
    let source_ref = format!("ADJUST:{}:{}", id, Uuid::new_v4());
    sqlx::query(
        r#"
        INSERT INTO points_ledger (outlet_id, member_id, entry_type, points_delta, source_ref, reason, created_by)
        VALUES ($1, $2, 'ADJUST', $3, $4, $5, $6)
        "#,
    )
    .bind(auth.outlet_id)
    .bind(id)
    .bind(req.points_delta)
    .bind(&source_ref)
    .bind(req.reason.trim())
    .bind(auth.user_id)
    .execute(&mut *tx)
    .await?;
    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "member.adjust_points",
        "MEMBER",
        Some(&id.to_string()),
        "SUCCESS",
        Some(req.reason.trim()),
        Some(json!({ "points_delta": req.points_delta })),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true, "new_balance": bal + (req.points_delta as i64) })))
}
