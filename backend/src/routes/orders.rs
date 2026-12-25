use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::models::domain::can_transition_order;
use crate::services::{
    audit::write_audit,
    inventory::reverse_order_consumption_tx,
    loyalty::{get_member_balance_tx, reverse_points_for_order_tx},
    pos_hub::{notify_realtime_for_outlet, submit_order_and_route_tx},
    pricing::{load_outlet_settings_tx, recalculate_order_totals_tx},
};
use crate::AppState;
use axum::{
    extract::{Path, Query, State},
    http::{header::HeaderValue, HeaderMap},
    response::IntoResponse,
    routing::{get, patch, post},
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
        .route("/orders", get(list_orders).post(create_order))
        .route("/orders/:id", get(get_order_detail))
        .route("/orders/:id/items", post(add_item))
        .route("/orders/:id/discount", patch(apply_discount))
        .route("/orders/:id/redeem-points", post(redeem_points))
        .route("/orders/:id/submit", post(submit_order))
        .route("/orders/:id/cancel", post(cancel_order))
        .route("/orders/:id/items/:item_id/cancel", post(cancel_order_item))
        .route("/orders/:id/serve", post(mark_order_served))
}

#[derive(Deserialize)]
pub struct OrderFilter {
    pub status: Option<String>,
    pub payment_status: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

async fn list_orders(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(filter): Query<OrderFilter>,
) -> AppResult<axum::response::Response> {
    auth.require_any_permission(&["order.view", "payment.view", "dashboard.view"])?;
    let limit = filter.limit.unwrap_or(100).clamp(1, 300);
    let offset = filter.offset.unwrap_or(0).max(0);
    let status_f = filter.status.as_deref().filter(|s| !s.is_empty());
    let pay_f = filter.payment_status.as_deref().filter(|s| !s.is_empty());

    let total: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM orders o
        WHERE o.outlet_id = $1
          AND ($2::TEXT IS NULL OR o.status = $2)
          AND ($3::TEXT IS NULL OR o.payment_status = $3)
        "#,
    )
    .bind(auth.outlet_id)
    .bind(status_f)
    .bind(pay_f)
    .fetch_one(&state.pool)
    .await?;

    let rows = sqlx::query(
        r#"
        SELECT o.id, o.order_number, o.order_type, o.order_channel, o.external_order_ref, o.status, o.payment_status,
               o.subtotal, o.discount_amount, o.loyalty_discount_amount, o.service_charge_amount,
               o.tax_amount, o.total_amount, o.notes, o.created_at, o.submitted_at,
               t.table_code, c.display_name AS customer_name, u.full_name AS waiter_name,
               (SELECT COUNT(*) FROM order_items oi WHERE oi.order_id = o.id AND oi.status <> 'CANCELLED')::INT AS item_count
        FROM orders o
        LEFT JOIN dining_tables t ON t.id = o.table_id
        LEFT JOIN customers c ON c.id = o.customer_id
        JOIN users u ON u.id = o.created_by
        WHERE o.outlet_id = $1
          AND ($2::TEXT IS NULL OR o.status = $2)
          AND ($3::TEXT IS NULL OR o.payment_status = $3)
        ORDER BY o.created_at DESC
        LIMIT $4 OFFSET $5
        "#,
    )
    .bind(auth.outlet_id)
    .bind(status_f)
    .bind(pay_f)
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.pool)
    .await?;

    let data: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id"),
                "order_number": r.get::<String, _>("order_number"),
                "order_type": r.get::<String, _>("order_type"),
                "order_channel": r.get::<Option<String>, _>("order_channel"),
                "external_order_ref": r.get::<Option<String>, _>("external_order_ref"),
                "status": r.get::<String, _>("status"),
                "payment_status": r.get::<String, _>("payment_status"),
                "subtotal": r.get::<Decimal, _>("subtotal").to_string(),
                "discount_amount": r.get::<Decimal, _>("discount_amount").to_string(),
                "loyalty_discount_amount": r.get::<Decimal, _>("loyalty_discount_amount").to_string(),
                "service_charge_amount": r.get::<Decimal, _>("service_charge_amount").to_string(),
                "tax_amount": r.get::<Decimal, _>("tax_amount").to_string(),
                "total_amount": r.get::<Decimal, _>("total_amount").to_string(),
                "notes": r.get::<Option<String>, _>("notes"),
                "table_code": r.get::<Option<String>, _>("table_code"),
                "customer_name": r.get::<Option<String>, _>("customer_name"),
                "waiter_name": r.get::<String, _>("waiter_name"),
                "item_count": r.get::<i32, _>("item_count"),
                "created_at": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
                "submitted_at": r.get::<Option<DateTime<Utc>>, _>("submitted_at").map(|d| d.to_rfc3339()),
            })
        })
        .collect();

    let mut resp = Json(data).into_response();
    if let Ok(v) = HeaderValue::from_str(&total.to_string()) {
        resp.headers_mut().insert("x-total-count", v);
    }
    if let Ok(v) = HeaderValue::from_str(&limit.to_string()) {
        resp.headers_mut().insert("x-limit", v);
    }
    if let Ok(v) = HeaderValue::from_str(&offset.to_string()) {
        resp.headers_mut().insert("x-offset", v);
    }
    Ok(resp)
}

async fn get_order_detail(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    auth.require_any_permission(&["order.view", "payment.view"])?;
    let row = sqlx::query(
        r#"
        SELECT o.*, t.table_code, c.display_name AS customer_name, m.member_code, u.full_name AS waiter_name
        FROM orders o
        LEFT JOIN dining_tables t ON t.id = o.table_id
        LEFT JOIN customers c ON c.id = o.customer_id
        LEFT JOIN members m ON m.id = o.member_id
        JOIN users u ON u.id = o.created_by
        WHERE o.id = $1 AND o.outlet_id = $2
        "#,
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::not_found("Order tidak ditemukan"))?;

    let item_rows = sqlx::query(
        r#"
        SELECT id, product_id, product_name_snapshot, sku_snapshot, station_code,
               unit_price, modifier_total, quantity, line_total, notes, status, cancel_reason
        FROM order_items
        WHERE order_id = $1
        ORDER BY created_at
        "#,
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?;

    let mut items = Vec::new();
    for ir in item_rows {
        let iid: Uuid = ir.get("id");
        let mods = sqlx::query(
            "SELECT group_name_snapshot, option_name_snapshot, price_delta FROM order_item_modifiers WHERE order_item_id = $1",
        )
        .bind(iid)
        .fetch_all(&state.pool)
        .await?;
        items.push(json!({
            "id": iid,
            "product_id": ir.get::<Uuid, _>("product_id"),
            "product_name": ir.get::<String, _>("product_name_snapshot"),
            "sku": ir.get::<String, _>("sku_snapshot"),
            "station_code": ir.get::<String, _>("station_code"),
            "unit_price": ir.get::<Decimal, _>("unit_price").to_string(),
            "modifier_total": ir.get::<Decimal, _>("modifier_total").to_string(),
            "quantity": ir.get::<i32, _>("quantity"),
            "line_total": ir.get::<Decimal, _>("line_total").to_string(),
            "notes": ir.get::<Option<String>, _>("notes"),
            "status": ir.get::<String, _>("status"),
            "cancel_reason": ir.get::<Option<String>, _>("cancel_reason"),
            "modifiers": mods.into_iter().map(|m| json!({
                "group": m.get::<String, _>("group_name_snapshot"),
                "option": m.get::<String, _>("option_name_snapshot"),
                "price_delta": m.get::<Decimal, _>("price_delta").to_string(),
            })).collect::<Vec<_>>(),
        }));
    }

    let history = sqlx::query(
        r#"
        SELECT h.from_status, h.to_status, h.reason, h.created_at, u.full_name AS actor_name
        FROM order_status_history h
        LEFT JOIN users u ON u.id = h.changed_by
        WHERE h.order_id = $1
        ORDER BY h.created_at
        "#,
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?;

    let receipt = sqlx::query("SELECT id, receipt_number FROM receipts WHERE order_id = $1 ORDER BY issued_at DESC LIMIT 1")
        .bind(id)
        .fetch_optional(&state.pool)
        .await?;

    Ok(Json(json!({
        "id": row.get::<Uuid, _>("id"),
        "order_number": row.get::<String, _>("order_number"),
        "order_type": row.get::<String, _>("order_type"),
        "order_channel": row.get::<Option<String>, _>("order_channel"),
        "external_order_ref": row.get::<Option<String>, _>("external_order_ref"),
        "table_id": row.get::<Option<Uuid>, _>("table_id"),
        "table_code": row.get::<Option<String>, _>("table_code"),
        "customer_id": row.get::<Option<Uuid>, _>("customer_id"),
        "customer_name": row.get::<Option<String>, _>("customer_name"),
        "member_id": row.get::<Option<Uuid>, _>("member_id"),
        "member_code": row.get::<Option<String>, _>("member_code"),
        "waiter_name": row.get::<String, _>("waiter_name"),
        "status": row.get::<String, _>("status"),
        "payment_status": row.get::<String, _>("payment_status"),
        "subtotal": row.get::<Decimal, _>("subtotal").to_string(),
        "discount_amount": row.get::<Decimal, _>("discount_amount").to_string(),
        "discount_reason": row.get::<Option<String>, _>("discount_reason"),
        "loyalty_discount_amount": row.get::<Decimal, _>("loyalty_discount_amount").to_string(),
        "loyalty_points_redeemed": row.get::<i32, _>("loyalty_points_redeemed"),
        "tax_rate": row.get::<Decimal, _>("tax_rate").to_string(),
        "tax_amount": row.get::<Decimal, _>("tax_amount").to_string(),
        "service_charge_rate": row.get::<Decimal, _>("service_charge_rate").to_string(),
        "service_charge_amount": row.get::<Decimal, _>("service_charge_amount").to_string(),
        "total_amount": row.get::<Decimal, _>("total_amount").to_string(),
        "notes": row.get::<Option<String>, _>("notes"),
        "cancel_reason": row.get::<Option<String>, _>("cancel_reason"),
        "receipt_id": receipt.as_ref().map(|r| r.get::<Uuid, _>("id")),
        "receipt_number": receipt.as_ref().map(|r| r.get::<String, _>("receipt_number")),
        "created_at": row.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
        "items": items,
        "history": history.into_iter().map(|h| json!({
            "from_status": h.get::<Option<String>, _>("from_status"),
            "to_status": h.get::<String, _>("to_status"),
            "reason": h.get::<Option<String>, _>("reason"),
            "actor_name": h.get::<Option<String>, _>("actor_name"),
            "created_at": h.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
        })).collect::<Vec<_>>(),
    })))
}

#[derive(Deserialize)]
pub struct OrderItemInput {
    pub product_id: Uuid,
    pub quantity: i32,
    pub modifier_option_ids: Option<Vec<Uuid>>,
    pub notes: Option<String>,
}

#[derive(Deserialize)]
pub struct CreateOrderReq {
    pub order_type: String,
    pub order_channel: Option<String>,
    pub external_order_ref: Option<String>,
    pub table_id: Option<Uuid>,
    pub customer_id: Option<Uuid>,
    pub member_id: Option<Uuid>,
    pub notes: Option<String>,
    pub items: Vec<OrderItemInput>,
    pub submit_immediately: Option<bool>,
}

async fn insert_order_item_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    outlet_id: Uuid,
    order_id: Uuid,
    input: &OrderItemInput,
) -> AppResult<Uuid> {
    if input.quantity <= 0 || input.quantity > 999 {
        return Err(AppError::bad_request("Jumlah item harus antara 1 dan 999"));
    }

    let prod = sqlx::query(
        "SELECT id, sku, name, price, station_code, is_available, is_active FROM products WHERE id = $1 AND outlet_id = $2",
    )
    .bind(input.product_id)
    .bind(outlet_id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(|| AppError::not_found("Produk tidak ditemukan"))?;

    let is_active: bool = prod.get("is_active");
    let is_available: bool = prod.get("is_available");
    let name: String = prod.get("name");
    if !is_active || !is_available {
        return Err(AppError::bad_request(format!(
            "Produk '{name}' sedang tidak tersedia"
        )));
    }

    let unit_price: Decimal = prod.get("price");
    let sku: String = prod.get("sku");
    let station_code: String = prod.get("station_code");

    let mut modifier_total = dec!(0);
    let mut resolved_mods = Vec::new();
    if let Some(opt_ids) = &input.modifier_option_ids {
        for oid in opt_ids {
            let opt = sqlx::query(
                r#"
                SELECT mo.id, mo.name AS opt_name, mo.price_delta, mo.is_available, mg.name AS grp_name
                FROM modifier_options mo
                JOIN modifier_groups mg ON mg.id = mo.group_id
                WHERE mo.id = $1
                "#,
            )
            .bind(oid)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| AppError::bad_request("Opsi modifier tidak valid"))?;

            if !opt.get::<bool, _>("is_available") {
                return Err(AppError::bad_request("Salah satu modifier tidak tersedia"));
            }
            let delta: Decimal = opt.get("price_delta");
            modifier_total += delta;
            resolved_mods.push((
                *oid,
                opt.get::<String, _>("grp_name"),
                opt.get::<String, _>("opt_name"),
                delta,
            ));
        }
    }

    let line_total = ((unit_price + modifier_total) * Decimal::from(input.quantity)).round_dp(2);

    let item_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO order_items
            (order_id, product_id, product_name_snapshot, sku_snapshot, station_code,
             unit_price, modifier_total, quantity, line_total, notes, status)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 'PENDING')
        RETURNING id
        "#,
    )
    .bind(order_id)
    .bind(input.product_id)
    .bind(&name)
    .bind(&sku)
    .bind(&station_code)
    .bind(unit_price)
    .bind(modifier_total)
    .bind(input.quantity)
    .bind(line_total)
    .bind(input.notes.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .fetch_one(&mut **tx)
    .await?;

    for (oid, gname, oname, delta) in resolved_mods {
        sqlx::query(
            r#"
            INSERT INTO order_item_modifiers
                (order_item_id, modifier_option_id, group_name_snapshot, option_name_snapshot, price_delta)
            VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(item_id)
        .bind(oid)
        .bind(gname)
        .bind(oname)
        .bind(delta)
        .execute(&mut **tx)
        .await?;
    }

    Ok(item_id)
}

async fn create_order(
    State(state): State<AppState>,
    auth: AuthUser,
    headers: HeaderMap,
    Json(req): Json<CreateOrderReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("order.create")?;

    // Check Idempotency-Key header
    let idem_key = headers
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    if let Some(ref key) = idem_key {
        let cached: Option<Value> = sqlx::query_scalar(
            "SELECT response_body FROM idempotency_keys WHERE key = $1 AND scope = 'ORDER_CREATE'",
        )
        .bind(key)
        .fetch_optional(&state.pool)
        .await?;
        if let Some(body) = cached {
            return Ok(Json(body));
        }
    }

    let order_type = req.order_type.to_uppercase();
    if !matches!(order_type.as_str(), "DINE_IN" | "TAKEAWAY" | "ONLINE") {
        return Err(AppError::bad_request("order_type harus DINE_IN, TAKEAWAY, atau ONLINE"));
    }

    let order_channel = req
        .order_channel
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_uppercase());
    if let Some(ref ch) = order_channel {
        if !matches!(
            ch.as_str(),
            "ONLINE_WEB" | "GOFOOD" | "GRABFOOD" | "SHOPEEFOOD" | "WHATSAPP" | "OTHER"
        ) {
            return Err(AppError::bad_request("order_channel tidak valid"));
        }
    }
    let external_order_ref = req
        .external_order_ref
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.chars().take(80).collect::<String>());

    let mut tx = state.pool.begin().await?;

    // Validate table availability for DINE_IN
    if order_type == "DINE_IN" {
        let tid = req
            .table_id
            .ok_or_else(|| AppError::bad_request("Order DINE_IN wajib memilih meja"))?;
        let t = sqlx::query("SELECT status, active_order_id, table_code FROM dining_tables WHERE id = $1 FOR UPDATE")
            .bind(tid)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or_else(|| AppError::not_found("Meja tidak ditemukan"))?;
        let tstatus: String = t.get("status");
        let active_ord: Option<Uuid> = t.get("active_order_id");
        if tstatus == "OUT_OF_SERVICE" {
            return Err(AppError::conflict("Meja sedang tidak dapat digunakan"));
        }
        if active_ord.is_some() {
            return Err(AppError::conflict(
                "Meja sudah memiliki order aktif. Tambahkan item ke order yang ada atau pilih meja lain.",
            ));
        }
    }

    let order_number = format!(
        "ORD-{}-{}",
        Utc::now().format("%Y%m%d"),
        &Uuid::new_v4().to_string()[..6].to_uppercase()
    );

    let order_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO orders (outlet_id, order_number, order_type, order_channel, external_order_ref, table_id, customer_id, member_id, created_by, notes, status, payment_status)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 'DRAFT', 'UNPAID')
        RETURNING id
        "#,
    )
    .bind(auth.outlet_id)
    .bind(&order_number)
    .bind(&order_type)
    .bind(if order_type == "ONLINE" { order_channel.as_deref() } else { None })
    .bind(if order_type == "ONLINE" { external_order_ref.as_deref() } else { None })
    .bind(if order_type == "DINE_IN" { req.table_id } else { None })
    .bind(req.customer_id)
    .bind(req.member_id)
    .bind(auth.user_id)
    .bind(req.notes.as_deref())
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO order_status_history (order_id, from_status, to_status, changed_by, reason) VALUES ($1, NULL, 'DRAFT', $2, 'Order dibuat')",
    )
    .bind(order_id)
    .bind(auth.user_id)
    .execute(&mut *tx)
    .await?;

    for item in &req.items {
        insert_order_item_tx(&mut tx, auth.outlet_id, order_id, item).await?;
    }

    let totals = recalculate_order_totals_tx(&mut tx, order_id).await?;

    let mut tickets_created = Vec::new();
    let mut inventory_warnings = Vec::new();
    let mut status = "DRAFT".to_string();

    if req.submit_immediately.unwrap_or(false) && !req.items.is_empty() {
        let sub = submit_order_and_route_tx(&mut tx, order_id, auth.user_id, &auth.username).await?;
        tickets_created = sub
            .tickets_created
            .into_iter()
            .map(|(st, num)| json!({ "station": st, "ticket_number": num }))
            .collect();
        inventory_warnings = sub.inventory_warnings;
        status = "SUBMITTED".to_string();
    }

    let response = json!({
        "id": order_id,
        "order_number": order_number,
        "status": status,
        "total_amount": totals.total_amount.to_string(),
        "tickets": tickets_created,
        "inventory_warnings": inventory_warnings,
    });

    if let Some(ref key) = idem_key {
        sqlx::query(
            "INSERT INTO idempotency_keys (key, scope, response_status, response_body) VALUES ($1, 'ORDER_CREATE', 200, $2) ON CONFLICT (key) DO NOTHING",
        )
        .bind(key)
        .bind(&response)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    if status == "SUBMITTED" {
        notify_realtime_for_outlet(
            &state.realtime,
            auth.outlet_id,
            "ORDER_SUBMITTED",
            None,
            json!({ "order_id": order_id, "order_number": order_number }),
        );
    }

    Ok(Json(response))
}

async fn add_item(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<OrderItemInput>,
) -> AppResult<Json<Value>> {
    auth.require_permission("order.create")?;
    let mut tx = state.pool.begin().await?;
    let status: String = sqlx::query_scalar("SELECT status FROM orders WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::not_found("Order tidak ditemukan"))?;
    if matches!(status.as_str(), "CANCELLED" | "REJECTED" | "COMPLETED") {
        return Err(AppError::conflict("Tidak dapat menambah item pada order ini"));
    }
    let item_id = insert_order_item_tx(&mut tx, auth.outlet_id, id, &req).await?;
    let totals = recalculate_order_totals_tx(&mut tx, id).await?;
    tx.commit().await?;
    Ok(Json(json!({ "item_id": item_id, "total_amount": totals.total_amount.to_string() })))
}

#[derive(Deserialize)]
pub struct ApplyDiscountReq {
    pub discount_amount: Decimal,
    pub reason: String,
}

async fn apply_discount(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<ApplyDiscountReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("order.discount")?;
    if req.discount_amount < Decimal::ZERO || req.reason.trim().is_empty() {
        return Err(AppError::bad_request("Nominal diskon valid dan alasan wajib diisi"));
    }
    let mut tx = state.pool.begin().await?;
    let ord = sqlx::query(
        "SELECT subtotal, status, payment_status FROM orders WHERE id = $1 AND outlet_id = $2 FOR UPDATE",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("Order tidak ditemukan pada outlet ini"))?;
    let ord_status: String = ord.get("status");
    let pay_status: String = ord.get("payment_status");
    if matches!(ord_status.as_str(), "CANCELLED" | "REJECTED" | "COMPLETED")
        || matches!(pay_status.as_str(), "PAID" | "PARTIALLY_REFUNDED" | "REFUNDED")
    {
        return Err(AppError::conflict(
            "Tidak dapat memberi diskon pada order yang sudah lunas atau dibatalkan",
        ));
    }
    let subtotal: Decimal = ord.get("subtotal");
    if req.discount_amount > subtotal {
        return Err(AppError::bad_request("Diskon tidak boleh melebihi subtotal"));
    }
    sqlx::query(
        "UPDATE orders SET discount_amount = $2, discount_reason = $3, updated_at = NOW() WHERE id = $1 AND outlet_id = $4",
    )
    .bind(id)
    .bind(req.discount_amount)
    .bind(req.reason.trim())
    .bind(auth.outlet_id)
    .execute(&mut *tx)
    .await?;
    let totals = recalculate_order_totals_tx(&mut tx, id).await?;
    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "order.discount",
        "ORDER",
        Some(&id.to_string()),
        "SUCCESS",
        Some(req.reason.trim()),
        Some(json!({ "discount_amount": req.discount_amount.to_string() })),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "total_amount": totals.total_amount.to_string() })))
}

#[derive(Deserialize)]
pub struct RedeemPointsReq {
    pub member_id: Uuid,
    pub points: i32,
}

async fn redeem_points(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<RedeemPointsReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("customer.manage")?;
    if req.points <= 0 {
        return Err(AppError::bad_request("Jumlah poin harus lebih dari 0"));
    }
    let mut tx = state.pool.begin().await?;

    // Kunci & validasi order berada di outlet yang sama dan belum lunas/dibatalkan
    let ord = sqlx::query(
        "SELECT status, payment_status, subtotal, discount_amount, loyalty_discount_amount FROM orders WHERE id = $1 AND outlet_id = $2 FOR UPDATE",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("Order tidak ditemukan pada outlet ini"))?;

    let ord_status: String = ord.get("status");
    let pay_status: String = ord.get("payment_status");
    if matches!(ord_status.as_str(), "CANCELLED" | "REJECTED" | "COMPLETED")
        || matches!(pay_status.as_str(), "PAID" | "PARTIALLY_REFUNDED" | "REFUNDED")
    {
        return Err(AppError::conflict(
            "Tidak dapat menukar poin pada order yang sudah lunas atau dibatalkan",
        ));
    }

    // Kunci baris member dalam outlet yang sama untuk mencegah double-redeem bersamaan
    let member_exists: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM members WHERE id = $1 AND outlet_id = $2 FOR UPDATE",
    )
    .bind(req.member_id)
    .bind(auth.outlet_id)
    .fetch_optional(&mut *tx)
    .await?;
    if member_exists.is_none() {
        return Err(AppError::not_found("Member tidak ditemukan pada outlet ini"));
    }

    let bal = get_member_balance_tx(&mut tx, req.member_id).await?;
    if bal < req.points {
        return Err(AppError::bad_request(format!(
            "Saldo poin tidak mencukupi (tersedia {bal} poin)"
        )));
    }
    let settings = load_outlet_settings_tx(&mut tx, auth.outlet_id).await?;
    let discount_val = (Decimal::from(req.points) * settings.loyalty_redeem_value_per_point).round_dp(2);

    let subtotal: Decimal = ord.get("subtotal");
    let discount_amount: Decimal = ord.get("discount_amount");
    let loyalty_discount_amount: Decimal = ord.get("loyalty_discount_amount");
    let remaining_subtotal = (subtotal - discount_amount - loyalty_discount_amount).max(Decimal::ZERO);
    if discount_val > remaining_subtotal {
        return Err(AppError::bad_request(format!(
            "Nilai tukar poin (Rp {discount_val}) melebihi sisa subtotal order (Rp {remaining_subtotal})"
        )));
    }

    let source_ref = format!("REDEEM:ORDER:{}:{}", id, Uuid::new_v4());
    sqlx::query(
        r#"
        INSERT INTO points_ledger (outlet_id, member_id, entry_type, points_delta, order_id, source_ref, reason, created_by)
        VALUES ($1, $2, 'REDEEM', $3, $4, $5, 'Penukaran poin di POS', $6)
        "#,
    )
    .bind(auth.outlet_id)
    .bind(req.member_id)
    .bind(-req.points)
    .bind(id)
    .bind(&source_ref)
    .bind(auth.user_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        UPDATE orders
        SET member_id = $2,
            loyalty_points_redeemed = loyalty_points_redeemed + $3,
            loyalty_discount_amount = loyalty_discount_amount + $4,
            updated_at = NOW()
        WHERE id = $1 AND outlet_id = $5
        "#,
    )
    .bind(id)
    .bind(req.member_id)
    .bind(req.points)
    .bind(discount_val)
    .bind(auth.outlet_id)
    .execute(&mut *tx)
    .await?;

    let totals = recalculate_order_totals_tx(&mut tx, id).await?;
    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "loyalty.redeem",
        "ORDER",
        Some(&id.to_string()),
        "SUCCESS",
        None,
        Some(json!({ "points": req.points, "discount": discount_val.to_string() })),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "loyalty_discount": discount_val.to_string(), "total_amount": totals.total_amount.to_string() })))
}

async fn submit_order(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    auth.require_permission("order.create")?;
    let mut tx = state.pool.begin().await?;
    let exists: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM orders WHERE id = $1 AND outlet_id = $2")
            .bind(id)
            .bind(auth.outlet_id)
            .fetch_optional(&mut *tx)
            .await?;
    if exists.is_none() {
        return Err(AppError::not_found("Order tidak ditemukan pada outlet ini"));
    }
    let res = submit_order_and_route_tx(&mut tx, id, auth.user_id, &auth.username).await?;
    tx.commit().await?;

    notify_realtime_for_outlet(
        &state.realtime,
        auth.outlet_id,
        "ORDER_SUBMITTED",
        None,
        json!({ "order_id": id, "order_number": res.order_number }),
    );

    Ok(Json(json!({
        "ok": true,
        "order_number": res.order_number,
        "tickets": res.tickets_created.into_iter().map(|(s, n)| json!({ "station": s, "ticket_number": n })).collect::<Vec<_>>(),
        "inventory_warnings": res.inventory_warnings,
    })))
}

#[derive(Deserialize)]
pub struct CancelReq {
    pub reason: String,
}

async fn cancel_order(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<CancelReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("order.cancel")?;
    if req.reason.trim().is_empty() {
        return Err(AppError::bad_request("Alasan pembatalan wajib diisi"));
    }
    let mut tx = state.pool.begin().await?;
    let ord = sqlx::query(
        "SELECT status, payment_status, table_id, member_id FROM orders WHERE id = $1 AND outlet_id = $2 FOR UPDATE",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("Order tidak ditemukan"))?;

    let status: String = ord.get("status");
    let pay_status: String = ord.get("payment_status");
    let table_id: Option<Uuid> = ord.get("table_id");
    let member_id: Option<Uuid> = ord.get("member_id");

    if status == "CANCELLED" {
        return Ok(Json(json!({ "ok": true, "already_cancelled": true })));
    }
    if !can_transition_order(&status, "CANCELLED") {
        return Err(AppError::conflict(format!(
            "Order berstatus {status} tidak dapat dibatalkan"
        )));
    }
    if pay_status == "PAID" {
        return Err(AppError::conflict(
            "Order sudah dibayar; lakukan refund terlebih dahulu melalui menu Pembayaran",
        ));
    }

    sqlx::query("UPDATE order_items SET status = 'CANCELLED', cancel_reason = $2, updated_at = NOW() WHERE order_id = $1")
        .bind(id)
        .bind(req.reason.trim())
        .execute(&mut *tx)
        .await?;
    sqlx::query("UPDATE preparation_items SET status = 'CANCELLED', updated_at = NOW() WHERE order_id = $1 AND status NOT IN ('SERVED')")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE orders SET status = 'CANCELLED', cancel_reason = $2, cancelled_at = NOW(), updated_at = NOW() WHERE id = $1",
    )
    .bind(id)
    .bind(req.reason.trim())
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO order_status_history (order_id, from_status, to_status, changed_by, reason) VALUES ($1, $2, 'CANCELLED', $3, $4)",
    )
    .bind(id)
    .bind(&status)
    .bind(auth.user_id)
    .bind(req.reason.trim())
    .execute(&mut *tx)
    .await?;

    if let Some(tid) = table_id {
        sqlx::query(
            "UPDATE dining_tables SET status = 'CLEANING', active_order_id = NULL, updated_at = NOW() WHERE id = $1 AND active_order_id = $2",
        )
        .bind(tid)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    }

    // Reverse stock consumption if previously posted
    let reversed_stock =
        reverse_order_consumption_tx(&mut tx, id, auth.outlet_id, req.reason.trim(), Some(auth.user_id)).await?;

    // Reverse points if any
    if let Some(mid) = member_id {
        let _ = reverse_points_for_order_tx(&mut tx, auth.outlet_id, mid, id, req.reason.trim(), Some(auth.user_id)).await?;
    }

    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "order.cancel",
        "ORDER",
        Some(&id.to_string()),
        "SUCCESS",
        Some(req.reason.trim()),
        Some(json!({ "from_status": status, "reversed_stock_entries": reversed_stock })),
    )
    .await?;

    tx.commit().await?;
    notify_realtime_for_outlet(&state.realtime, auth.outlet_id, "ORDER_CANCELLED", None, json!({ "order_id": id }));
    Ok(Json(json!({ "ok": true, "reversed_stock_entries": reversed_stock })))
}

async fn cancel_order_item(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((id, item_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<CancelReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("order.cancel")?;
    if req.reason.trim().is_empty() {
        return Err(AppError::bad_request("Alasan pembatalan wajib diisi"));
    }
    let mut tx = state.pool.begin().await?;
    let ord = sqlx::query(
        "SELECT status, payment_status FROM orders WHERE id = $1 AND outlet_id = $2 FOR UPDATE",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("Order tidak ditemukan pada outlet ini"))?;
    let ord_status: String = ord.get("status");
    let pay_status: String = ord.get("payment_status");
    if matches!(ord_status.as_str(), "CANCELLED" | "REJECTED" | "COMPLETED")
        || matches!(pay_status.as_str(), "PAID" | "PARTIALLY_REFUNDED" | "REFUNDED")
    {
        return Err(AppError::conflict(
            "Tidak dapat membatalkan item pada order yang sudah lunas atau dibatalkan",
        ));
    }
    let updated = sqlx::query(
        "UPDATE order_items SET status = 'CANCELLED', cancel_reason = $3, updated_at = NOW() WHERE id = $1 AND order_id = $2",
    )
    .bind(item_id)
    .bind(id)
    .bind(req.reason.trim())
    .execute(&mut *tx)
    .await?;
    if updated.rows_affected() == 0 {
        return Err(AppError::not_found("Item order tidak ditemukan"));
    }
    sqlx::query("UPDATE preparation_items SET status = 'CANCELLED', updated_at = NOW() WHERE order_item_id = $1")
        .bind(item_id)
        .execute(&mut *tx)
        .await?;
    let totals = recalculate_order_totals_tx(&mut tx, id).await?;
    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "order.cancel_item",
        "ORDER_ITEM",
        Some(&item_id.to_string()),
        "SUCCESS",
        Some(req.reason.trim()),
        None,
    )
    .await?;
    tx.commit().await?;
    notify_realtime_for_outlet(&state.realtime, auth.outlet_id, "ORDER_UPDATED", None, json!({ "order_id": id }));
    Ok(Json(json!({ "ok": true, "total_amount": totals.total_amount.to_string() })))
}

async fn mark_order_served(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    auth.require_any_permission(&["order.create", "kitchen.update", "bar.update"])?;
    let mut tx = state.pool.begin().await?;
    let ord = sqlx::query(
        "SELECT status, payment_status FROM orders WHERE id = $1 AND outlet_id = $2 FOR UPDATE",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("Order tidak ditemukan pada outlet ini"))?;
    let cur: String = ord.get("status");
    let pay_status: String = ord.get("payment_status");
    let next = if pay_status == "PAID" { "COMPLETED" } else { "SERVED" };
    if !can_transition_order(&cur, next) {
        return Err(AppError::conflict(format!(
            "Transisi status order dari {cur} ke {next} tidak diizinkan"
        )));
    }

    sqlx::query("UPDATE order_items SET status = 'SERVED', updated_at = NOW() WHERE order_id = $1 AND status IN ('READY','PREPARING','QUEUED','ACCEPTED')")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("UPDATE preparation_items SET status = 'SERVED', updated_at = NOW() WHERE order_id = $1 AND status = 'READY'")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE orders SET status = $2, completed_at = CASE WHEN $2 = 'COMPLETED' THEN NOW() ELSE completed_at END, updated_at = NOW() WHERE id = $1",
    )
    .bind(id)
    .bind(next)
    .execute(&mut *tx)
    .await?;
    sqlx::query("INSERT INTO order_status_history (order_id, from_status, to_status, changed_by, reason) VALUES ($1, $2, $3, $4, 'Disajikan ke pelanggan')")
        .bind(id)
        .bind(&cur)
        .bind(next)
        .bind(auth.user_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    notify_realtime_for_outlet(&state.realtime, auth.outlet_id, "ORDER_UPDATED", None, json!({ "order_id": id, "status": next }));
    Ok(Json(json!({ "ok": true, "status": next })))
}
