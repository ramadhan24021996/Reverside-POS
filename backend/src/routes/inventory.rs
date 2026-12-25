use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::models::domain::convert_unit_quantity;
use crate::services::{
    audit::write_audit, inventory::apply_movement_tx, pricing::load_outlet_settings_tx,
};
use crate::AppState;
use axum::{
    extract::{Path, State},
    routing::get,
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
        .route("/inventory/units", get(list_units))
        .route("/inventory/ingredients", get(list_ingredients).post(create_ingredient))
        .route(
            "/inventory/ingredients/:id",
            axum::routing::patch(update_ingredient).delete(delete_ingredient),
        )
        .route("/inventory/movements", get(list_movements).post(create_manual_movement))
        .route("/inventory/opname", get(list_opnames).post(create_opname))
        .route("/recipes", get(list_recipes).post(save_recipe_version))
        .route("/suppliers", get(list_suppliers).post(create_supplier))
        .route(
            "/suppliers/:id",
            axum::routing::patch(update_supplier).delete(delete_supplier),
        )
        .route("/purchase-receipts", get(list_purchase_receipts).post(create_purchase_receipt))
        .route("/inventory/low-stock", get(list_low_stock))
}

async fn list_units(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<Vec<Value>>> {
    auth.require_any_permission(&["inventory.view", "catalog.view"])?;
    let rows = sqlx::query("SELECT code, name, dimension, to_base_factor FROM units ORDER BY dimension, to_base_factor")
        .fetch_all(&state.pool)
        .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| json!({
                "code": r.get::<String, _>("code"),
                "name": r.get::<String, _>("name"),
                "dimension": r.get::<String, _>("dimension"),
                "to_base_factor": r.get::<Decimal, _>("to_base_factor").to_string(),
            }))
            .collect(),
    ))
}

async fn list_ingredients(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<Value>>> {
    auth.require_permission("inventory.view")?;
    let rows = sqlx::query(
        r#"
        SELECT i.id, i.sku, i.name, i.unit_code, i.min_stock, i.cost_per_unit, i.is_active,
               COALESCE(sb.quantity, 0) AS quantity
        FROM ingredients i
        LEFT JOIN stock_balances sb ON sb.ingredient_id = i.id
        WHERE i.outlet_id = $1 AND i.is_active = TRUE
        ORDER BY i.name
        "#,
    )
    .bind(auth.outlet_id)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(
        rows.into_iter()
            .map(|r| {
                let qty: Decimal = r.get("quantity");
                let min: Decimal = r.get("min_stock");
                let cost: Decimal = r.get("cost_per_unit");
                json!({
                    "id": r.get::<Uuid, _>("id"),
                    "sku": r.get::<String, _>("sku"),
                    "name": r.get::<String, _>("name"),
                    "unit_code": r.get::<String, _>("unit_code"),
                    "quantity": qty.to_string(),
                    "min_stock": min.to_string(),
                    "cost_per_unit": cost.to_string(),
                    "valuation": (qty * cost).round_dp(2).to_string(),
                    "is_low": qty <= min,
                })
            })
            .collect(),
    ))
}

async fn list_low_stock(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<Value>>> {
    auth.require_any_permission(&["inventory.view", "dashboard.view"])?;
    let rows = sqlx::query(
        r#"
        SELECT i.id, i.sku, i.name, i.unit_code, i.min_stock, COALESCE(sb.quantity, 0) AS quantity
        FROM ingredients i
        LEFT JOIN stock_balances sb ON sb.ingredient_id = i.id
        WHERE i.outlet_id = $1 AND i.is_active = TRUE AND COALESCE(sb.quantity, 0) <= i.min_stock
        ORDER BY COALESCE(sb.quantity, 0) - i.min_stock ASC
        "#,
    )
    .bind(auth.outlet_id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| json!({
                "id": r.get::<Uuid, _>("id"),
                "sku": r.get::<String, _>("sku"),
                "name": r.get::<String, _>("name"),
                "unit_code": r.get::<String, _>("unit_code"),
                "quantity": r.get::<Decimal, _>("quantity").to_string(),
                "min_stock": r.get::<Decimal, _>("min_stock").to_string(),
            }))
            .collect(),
    ))
}

#[derive(Deserialize)]
pub struct CreateIngredientReq {
    pub sku: String,
    pub name: String,
    pub unit_code: String,
    pub min_stock: Decimal,
    pub cost_per_unit: Decimal,
    pub opening_quantity: Option<Decimal>,
}

async fn create_ingredient(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateIngredientReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("inventory.manage")?;
    if req.sku.trim().is_empty() || req.name.trim().is_empty() {
        return Err(AppError::bad_request("SKU dan nama bahan wajib diisi"));
    }
    let mut tx = state.pool.begin().await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO ingredients (outlet_id, sku, name, unit_code, min_stock, cost_per_unit) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
    )
    .bind(auth.outlet_id)
    .bind(req.sku.trim().to_uppercase())
    .bind(req.name.trim())
    .bind(req.unit_code.trim())
    .bind(req.min_stock)
    .bind(req.cost_per_unit)
    .fetch_one(&mut *tx)
    .await
    .map_err(|_| AppError::conflict("SKU bahan sudah terdaftar atau satuan tidak valid"))?;

    sqlx::query("INSERT INTO stock_balances (ingredient_id, outlet_id, quantity) VALUES ($1, $2, 0)")
        .bind(id)
        .bind(auth.outlet_id)
        .execute(&mut *tx)
        .await?;

    if let Some(open_qty) = req.opening_quantity {
        if open_qty > dec!(0) {
            let source_ref = format!("OPENING:{id}");
            apply_movement_tx(
                &mut tx,
                auth.outlet_id,
                id,
                "ADJUSTMENT_IN",
                open_qty,
                &source_ref,
                Some("OPENING"),
                Some(id),
                Some("Stok awal bahan"),
                Some(auth.user_id),
                "ALLOW",
            )
            .await?;
        }
    }

    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "ingredient.create",
        "INGREDIENT",
        Some(&id.to_string()),
        "SUCCESS",
        None,
        Some(json!({ "sku": req.sku, "name": req.name })),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(json!({ "id": id })))
}

#[derive(Deserialize)]
pub struct UpdateIngredientReq {
    pub name: Option<String>,
    pub min_stock: Option<Decimal>,
    pub cost_per_unit: Option<Decimal>,
}

async fn update_ingredient(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateIngredientReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("inventory.manage")?;
    if let Some(ref n) = req.name {
        if n.trim().is_empty() {
            return Err(AppError::bad_request("Nama bahan tidak boleh kosong"));
        }
    }
    if let Some(ms) = req.min_stock {
        if ms < dec!(0) {
            return Err(AppError::bad_request("Stok minimum tidak boleh negatif"));
        }
    }
    if let Some(cpu) = req.cost_per_unit {
        if cpu < dec!(0) {
            return Err(AppError::bad_request("Harga beli satuan tidak boleh negatif"));
        }
    }
    let res = sqlx::query(
        r#"
        UPDATE ingredients
        SET name = COALESCE($3, name),
            min_stock = COALESCE($4, min_stock),
            cost_per_unit = COALESCE($5, cost_per_unit),
            updated_at = NOW()
        WHERE id = $1 AND outlet_id = $2 AND is_active = TRUE
        "#,
    )
    .bind(id)
    .bind(auth.outlet_id)
    .bind(req.name.as_deref().map(str::trim))
    .bind(req.min_stock)
    .bind(req.cost_per_unit)
    .execute(&state.pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Bahan baku tidak ditemukan"));
    }
    write_audit(
        &state.pool,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "ingredient.update",
        "INGREDIENT",
        Some(&id.to_string()),
        "SUCCESS",
        None,
        None,
    )
    .await?;
    Ok(Json(json!({ "ok": true })))
}

async fn delete_ingredient(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    auth.require_permission("inventory.manage")?;
    let res = sqlx::query(
        "UPDATE ingredients SET is_active = FALSE, updated_at = NOW() WHERE id = $1 AND outlet_id = $2",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .execute(&state.pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Bahan baku tidak ditemukan"));
    }
    write_audit(
        &state.pool,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "ingredient.delete",
        "INGREDIENT",
        Some(&id.to_string()),
        "SUCCESS",
        Some("Soft delete bahan baku"),
        None,
    )
    .await?;
    Ok(Json(json!({ "ok": true })))
}

async fn list_movements(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<Value>>> {
    auth.require_permission("inventory.view")?;
    let rows = sqlx::query(
        r#"
        SELECT m.id, m.ingredient_id, i.name AS ingredient_name, i.unit_code,
               m.movement_type, m.quantity_delta, m.balance_after, m.source_ref,
               m.reason, m.created_at, u.full_name AS actor_name
        FROM inventory_movements m
        JOIN ingredients i ON i.id = m.ingredient_id
        LEFT JOIN users u ON u.id = m.created_by
        WHERE m.outlet_id = $1
        ORDER BY m.created_at DESC
        LIMIT 200
        "#,
    )
    .bind(auth.outlet_id)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(
        rows.into_iter()
            .map(|r| json!({
                "id": r.get::<Uuid, _>("id"),
                "ingredient_id": r.get::<Uuid, _>("ingredient_id"),
                "ingredient_name": r.get::<String, _>("ingredient_name"),
                "unit_code": r.get::<String, _>("unit_code"),
                "movement_type": r.get::<String, _>("movement_type"),
                "quantity_delta": r.get::<Decimal, _>("quantity_delta").to_string(),
                "balance_after": r.get::<Decimal, _>("balance_after").to_string(),
                "source_ref": r.get::<String, _>("source_ref"),
                "reason": r.get::<Option<String>, _>("reason"),
                "actor_name": r.get::<Option<String>, _>("actor_name"),
                "created_at": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
            }))
            .collect(),
    ))
}

#[derive(Deserialize)]
pub struct ManualMovementReq {
    pub ingredient_id: Uuid,
    pub movement_type: String, // PURCHASE_IN | WASTE | ADJUSTMENT_IN | ADJUSTMENT_OUT | RETURN | TRANSFER_IN | TRANSFER_OUT
    pub quantity: Decimal,
    pub reason: String,
}

async fn create_manual_movement(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<ManualMovementReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("inventory.manage")?;
    let mtype = req.movement_type.to_uppercase();
    if req.quantity <= dec!(0) || req.reason.trim().is_empty() {
        return Err(AppError::bad_request("Jumlah positif dan alasan wajib diisi"));
    }
    let delta = match mtype.as_str() {
        "PURCHASE_IN" | "ADJUSTMENT_IN" | "TRANSFER_IN" | "RETURN" => req.quantity,
        "WASTE" | "ADJUSTMENT_OUT" | "TRANSFER_OUT" => -req.quantity,
        _ => return Err(AppError::bad_request("Tipe mutasi stok tidak valid")),
    };

    let mut tx = state.pool.begin().await?;
    let ing_exists: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM ingredients WHERE id = $1 AND outlet_id = $2 AND is_active = TRUE",
    )
    .bind(req.ingredient_id)
    .bind(auth.outlet_id)
    .fetch_optional(&mut *tx)
    .await?;
    if ing_exists.is_none() {
        return Err(AppError::not_found("Bahan baku tidak ditemukan pada outlet ini"));
    }
    let settings = load_outlet_settings_tx(&mut tx, auth.outlet_id).await?;
    let source_ref = format!("MANUAL:{}:{}", req.ingredient_id, Uuid::new_v4());
    let (bal, warning) = apply_movement_tx(
        &mut tx,
        auth.outlet_id,
        req.ingredient_id,
        &mtype,
        delta,
        &source_ref,
        Some("MANUAL"),
        None,
        Some(req.reason.trim()),
        Some(auth.user_id),
        &settings.negative_stock_policy,
    )
    .await?;

    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "inventory.manual_movement",
        "INGREDIENT",
        Some(&req.ingredient_id.to_string()),
        "SUCCESS",
        Some(req.reason.trim()),
        Some(json!({ "type": mtype, "delta": delta.to_string() })),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(json!({ "ok": true, "balance_after": bal.map(|d| d.to_string()), "warning": warning })))
}

async fn list_opnames(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<Vec<Value>>> {
    auth.require_permission("inventory.view")?;
    let rows = sqlx::query(
        r#"
        SELECT sc.id, sc.count_number, sc.status, sc.notes, sc.created_at, u.full_name AS actor_name,
               (SELECT COUNT(*) FROM stock_count_items sci WHERE sci.stock_count_id = sc.id)::INT AS item_count
        FROM stock_counts sc
        JOIN users u ON u.id = sc.created_by
        WHERE sc.outlet_id = $1
        ORDER BY sc.created_at DESC
        LIMIT 50
        "#,
    )
    .bind(auth.outlet_id)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(
        rows.into_iter()
            .map(|r| json!({
                "id": r.get::<Uuid, _>("id"),
                "count_number": r.get::<String, _>("count_number"),
                "status": r.get::<String, _>("status"),
                "notes": r.get::<Option<String>, _>("notes"),
                "actor_name": r.get::<String, _>("actor_name"),
                "item_count": r.get::<i32, _>("item_count"),
                "created_at": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
            }))
            .collect(),
    ))
}

#[derive(Deserialize)]
pub struct OpnameItemReq {
    pub ingredient_id: Uuid,
    pub counted_quantity: Decimal,
    pub reason: Option<String>,
}

#[derive(Deserialize)]
pub struct CreateOpnameReq {
    pub notes: Option<String>,
    pub items: Vec<OpnameItemReq>,
}

async fn create_opname(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateOpnameReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("inventory.manage")?;
    if req.items.is_empty() {
        return Err(AppError::bad_request("Minimal satu bahan wajib diisi untuk stock opname"));
    }
    let mut tx = state.pool.begin().await?;
    let count_number = format!(
        "OPN-{}-{}",
        Utc::now().format("%Y%m%d"),
        &Uuid::new_v4().to_string()[..5].to_uppercase()
    );
    let sc_id: Uuid = sqlx::query_scalar(
        "INSERT INTO stock_counts (outlet_id, count_number, notes, created_by) VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(auth.outlet_id)
    .bind(&count_number)
    .bind(req.notes.as_deref())
    .bind(auth.user_id)
    .fetch_one(&mut *tx)
    .await?;

    for it in req.items {
        if it.counted_quantity < dec!(0) {
            return Err(AppError::bad_request("Jumlah hasil opname tidak boleh negatif"));
        }
        let sys_qty: Decimal = sqlx::query_scalar(
            r#"
            SELECT sb.quantity
            FROM stock_balances sb
            JOIN ingredients i ON i.id = sb.ingredient_id
            WHERE sb.ingredient_id = $1 AND i.outlet_id = $2 AND i.is_active = TRUE
            FOR UPDATE OF sb
            "#,
        )
        .bind(it.ingredient_id)
        .bind(auth.outlet_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::not_found("Bahan baku tidak ditemukan pada outlet ini"))?;
        let variance = (it.counted_quantity - sys_qty).round_dp(4);
        sqlx::query(
            "INSERT INTO stock_count_items (stock_count_id, ingredient_id, system_quantity, counted_quantity, variance, reason) VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(sc_id)
        .bind(it.ingredient_id)
        .bind(sys_qty)
        .bind(it.counted_quantity)
        .bind(variance)
        .bind(it.reason.as_deref())
        .execute(&mut *tx)
        .await?;

        if variance != dec!(0) {
            let mtype = if variance > dec!(0) { "ADJUSTMENT_IN" } else { "ADJUSTMENT_OUT" };
            let source_ref = format!("OPNAME:{sc_id}:{}", it.ingredient_id);
            let reason = it.reason.unwrap_or_else(|| format!("Stock opname {count_number}"));
            apply_movement_tx(
                &mut tx,
                auth.outlet_id,
                it.ingredient_id,
                mtype,
                variance,
                &source_ref,
                Some("OPNAME"),
                Some(sc_id),
                Some(&reason),
                Some(auth.user_id),
                "ALLOW",
            )
            .await?;
        }
    }

    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "inventory.opname",
        "STOCK_COUNT",
        Some(&sc_id.to_string()),
        "SUCCESS",
        req.notes.as_deref(),
        Some(json!({ "count_number": count_number })),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(json!({ "id": sc_id, "count_number": count_number })))
}

async fn list_recipes(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<Vec<Value>>> {
    auth.require_permission("inventory.view")?;
    let rows = sqlx::query(
        r#"
        SELECT r.id, r.product_id, p.name AS product_name, p.sku, p.price, r.current_version,
               rv.id AS version_id, rv.notes, rv.effective_from
        FROM recipes r
        JOIN products p ON p.id = r.product_id
        JOIN recipe_versions rv ON rv.recipe_id = r.id AND rv.version_number = r.current_version
        WHERE r.outlet_id = $1
        ORDER BY p.name
        "#,
    )
    .bind(auth.outlet_id)
    .fetch_all(&state.pool)
    .await?;

    let mut out = Vec::new();
    for r in rows {
        let vid: Uuid = r.get("version_id");
        let items = sqlx::query(
            r#"
            SELECT ri.ingredient_id, i.name AS ingredient_name, ri.quantity, ri.unit_code,
                   i.cost_per_unit, u_from.dimension AS fd, u_from.to_base_factor AS ff,
                   u_to.dimension AS td, u_to.to_base_factor AS tf
            FROM recipe_items ri
            JOIN ingredients i ON i.id = ri.ingredient_id
            JOIN units u_from ON u_from.code = ri.unit_code
            JOIN units u_to ON u_to.code = i.unit_code
            WHERE ri.recipe_version_id = $1
            "#,
        )
        .bind(vid)
        .fetch_all(&state.pool)
        .await?;

        let mut est_cost = dec!(0);
        let mut item_json = Vec::new();
        for it in items {
            let qty: Decimal = it.get("quantity");
            let cpu: Decimal = it.get("cost_per_unit");
            let converted = convert_unit_quantity(
                qty,
                &it.get::<String, _>("fd"),
                it.get("ff"),
                &it.get::<String, _>("td"),
                it.get("tf"),
            )
            .unwrap_or(qty);
            let line_cost = (converted * cpu).round_dp(2);
            est_cost += line_cost;
            item_json.push(json!({
                "ingredient_id": it.get::<Uuid, _>("ingredient_id"),
                "ingredient_name": it.get::<String, _>("ingredient_name"),
                "quantity": qty.to_string(),
                "unit_code": it.get::<String, _>("unit_code"),
                "estimated_cost": line_cost.to_string(),
            }));
        }

        out.push(json!({
            "id": r.get::<Uuid, _>("id"),
            "product_id": r.get::<Uuid, _>("product_id"),
            "product_name": r.get::<String, _>("product_name"),
            "sku": r.get::<String, _>("sku"),
            "price": r.get::<Decimal, _>("price").to_string(),
            "current_version": r.get::<i32, _>("current_version"),
            "notes": r.get::<Option<String>, _>("notes"),
            "estimated_cost": est_cost.round_dp(2).to_string(),
            "effective_from": r.get::<DateTime<Utc>, _>("effective_from").to_rfc3339(),
            "items": item_json,
        }));
    }
    Ok(Json(out))
}

#[derive(Deserialize)]
pub struct RecipeItemReq {
    pub ingredient_id: Uuid,
    pub quantity: Decimal,
    pub unit_code: String,
}

#[derive(Deserialize)]
pub struct SaveRecipeReq {
    pub product_id: Uuid,
    pub notes: Option<String>,
    pub items: Vec<RecipeItemReq>,
}

async fn save_recipe_version(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<SaveRecipeReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("inventory.manage")?;
    if req.items.is_empty() {
        return Err(AppError::bad_request("Resep minimal harus memiliki 1 bahan"));
    }

    let mut tx = state.pool.begin().await?;
    let prod_exists: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM products WHERE id = $1 AND outlet_id = $2",
    )
    .bind(req.product_id)
    .bind(auth.outlet_id)
    .fetch_optional(&mut *tx)
    .await?;
    if prod_exists.is_none() {
        return Err(AppError::not_found("Produk tidak ditemukan pada outlet ini"));
    }
    // Validate unit compatibility & outlet ownership before creating version
    for it in &req.items {
        if it.quantity <= dec!(0) {
            return Err(AppError::bad_request("Takaran bahan resep harus lebih dari 0"));
        }
        let compat = sqlx::query(
            r#"
            SELECT u1.dimension AS d1, u2.dimension AS d2
            FROM ingredients i
            JOIN units u1 ON u1.code = $2
            JOIN units u2 ON u2.code = i.unit_code
            WHERE i.id = $1 AND i.outlet_id = $3 AND i.is_active = TRUE
            "#,
        )
        .bind(it.ingredient_id)
        .bind(&it.unit_code)
        .bind(auth.outlet_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::bad_request("Bahan atau satuan tidak ditemukan pada outlet ini"))?;
        if compat.get::<String, _>("d1") != compat.get::<String, _>("d2") {
            return Err(AppError::bad_request(
                "Satuan resep tidak kompatibel dengan satuan dasar bahan",
            ));
        }
    }

    let existing = sqlx::query(
        "SELECT id, current_version FROM recipes WHERE product_id = $1 AND outlet_id = $2 FOR UPDATE",
    )
    .bind(req.product_id)
    .bind(auth.outlet_id)
    .fetch_optional(&mut *tx)
    .await?;

    let (recipe_id, next_version) = if let Some(row) = existing {
        let rid: Uuid = row.get("id");
        let next = row.get::<i32, _>("current_version") + 1;
        sqlx::query("UPDATE recipes SET current_version = $2, updated_at = NOW() WHERE id = $1")
            .bind(rid)
            .bind(next)
            .execute(&mut *tx)
            .await?;
        (rid, next)
    } else {
        let rid: Uuid = sqlx::query_scalar(
            "INSERT INTO recipes (outlet_id, product_id, current_version) VALUES ($1, $2, 1) RETURNING id",
        )
        .bind(auth.outlet_id)
        .bind(req.product_id)
        .fetch_one(&mut *tx)
        .await?;
        (rid, 1)
    };

    let vid: Uuid = sqlx::query_scalar(
        "INSERT INTO recipe_versions (recipe_id, version_number, notes, created_by) VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(recipe_id)
    .bind(next_version)
    .bind(req.notes.as_deref())
    .bind(auth.user_id)
    .fetch_one(&mut *tx)
    .await?;

    for it in req.items {
        sqlx::query(
            "INSERT INTO recipe_items (recipe_version_id, ingredient_id, quantity, unit_code) VALUES ($1, $2, $3, $4)",
        )
        .bind(vid)
        .bind(it.ingredient_id)
        .bind(it.quantity)
        .bind(it.unit_code)
        .execute(&mut *tx)
        .await?;
    }

    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "recipe.save_version",
        "RECIPE",
        Some(&recipe_id.to_string()),
        "SUCCESS",
        req.notes.as_deref(),
        Some(json!({ "version": next_version })),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(json!({ "id": recipe_id, "version": next_version })))
}

async fn list_suppliers(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<Value>>> {
    auth.require_permission("inventory.view")?;
    let rows = sqlx::query(
        "SELECT id, name, contact_name, phone, email, address, is_active FROM suppliers WHERE outlet_id = $1 AND is_active = TRUE ORDER BY name",
    )
    .bind(auth.outlet_id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| json!({
                "id": r.get::<Uuid, _>("id"),
                "name": r.get::<String, _>("name"),
                "contact_name": r.get::<Option<String>, _>("contact_name"),
                "phone": r.get::<Option<String>, _>("phone"),
                "email": r.get::<Option<String>, _>("email"),
                "address": r.get::<Option<String>, _>("address"),
                "is_active": r.get::<bool, _>("is_active"),
            }))
            .collect(),
    ))
}

#[derive(Deserialize)]
pub struct CreateSupplierReq {
    pub name: String,
    pub contact_name: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
}

async fn create_supplier(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateSupplierReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("inventory.manage")?;
    if req.name.trim().is_empty() {
        return Err(AppError::bad_request("Nama supplier wajib diisi"));
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO suppliers (outlet_id, name, contact_name, phone, email, address) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
    )
    .bind(auth.outlet_id)
    .bind(req.name.trim())
    .bind(req.contact_name.as_deref())
    .bind(req.phone.as_deref())
    .bind(req.email.as_deref())
    .bind(req.address.as_deref())
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(json!({ "id": id })))
}

#[derive(Deserialize)]
pub struct UpdateSupplierReq {
    pub name: Option<String>,
    pub contact_name: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
}

async fn update_supplier(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateSupplierReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("inventory.manage")?;
    if let Some(ref n) = req.name {
        if n.trim().is_empty() {
            return Err(AppError::bad_request("Nama supplier tidak boleh kosong"));
        }
    }
    let res = sqlx::query(
        r#"
        UPDATE suppliers
        SET name = COALESCE($3, name),
            contact_name = COALESCE($4, contact_name),
            phone = COALESCE($5, phone),
            email = COALESCE($6, email),
            address = COALESCE($7, address)
        WHERE id = $1 AND outlet_id = $2 AND is_active = TRUE
        "#,
    )
    .bind(id)
    .bind(auth.outlet_id)
    .bind(req.name.as_deref().map(str::trim))
    .bind(req.contact_name.as_deref())
    .bind(req.phone.as_deref())
    .bind(req.email.as_deref())
    .bind(req.address.as_deref())
    .execute(&state.pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Supplier tidak ditemukan"));
    }
    Ok(Json(json!({ "ok": true })))
}

async fn delete_supplier(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    auth.require_permission("inventory.manage")?;
    let res = sqlx::query(
        "UPDATE suppliers SET is_active = FALSE WHERE id = $1 AND outlet_id = $2",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .execute(&state.pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Supplier tidak ditemukan"));
    }
    Ok(Json(json!({ "ok": true })))
}

async fn list_purchase_receipts(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<Value>>> {
    auth.require_permission("inventory.view")?;
    let rows = sqlx::query(
        r#"
        SELECT pr.id, pr.reference_number, s.name AS supplier_name, pr.notes,
               pr.received_at, u.full_name AS received_by_name,
               (SELECT COUNT(*) FROM purchase_receipt_items pri WHERE pri.purchase_receipt_id = pr.id)::INT AS item_count
        FROM purchase_receipts pr
        JOIN suppliers s ON s.id = pr.supplier_id
        JOIN users u ON u.id = pr.received_by
        WHERE pr.outlet_id = $1
        ORDER BY pr.received_at DESC
        LIMIT 100
        "#,
    )
    .bind(auth.outlet_id)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| json!({
                "id": r.get::<Uuid, _>("id"),
                "reference_number": r.get::<String, _>("reference_number"),
                "supplier_name": r.get::<String, _>("supplier_name"),
                "notes": r.get::<Option<String>, _>("notes"),
                "received_by_name": r.get::<String, _>("received_by_name"),
                "item_count": r.get::<i32, _>("item_count"),
                "received_at": r.get::<DateTime<Utc>, _>("received_at").to_rfc3339(),
            }))
            .collect(),
    ))
}

#[derive(Deserialize)]
pub struct PurchaseItemReq {
    pub ingredient_id: Uuid,
    pub quantity: Decimal,
    pub unit_code: String,
    pub unit_cost: Decimal,
}

#[derive(Deserialize)]
pub struct CreatePurchaseReceiptReq {
    pub supplier_id: Uuid,
    pub reference_number: Option<String>,
    pub notes: Option<String>,
    pub items: Vec<PurchaseItemReq>,
}

async fn create_purchase_receipt(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreatePurchaseReceiptReq>,
) -> AppResult<Json<Value>> {
    auth.require_permission("inventory.manage")?;
    if req.items.is_empty() {
        return Err(AppError::bad_request("Minimal satu bahan diterima"));
    }
    let ref_no = req
        .reference_number
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("PO-{}-{}", Utc::now().format("%Y%m%d"), &Uuid::new_v4().to_string()[..5].to_uppercase()));

    let mut tx = state.pool.begin().await?;
    let sup_exists: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM suppliers WHERE id = $1 AND outlet_id = $2 AND is_active = TRUE",
    )
    .bind(req.supplier_id)
    .bind(auth.outlet_id)
    .fetch_optional(&mut *tx)
    .await?;
    if sup_exists.is_none() {
        return Err(AppError::not_found("Supplier tidak ditemukan pada outlet ini"));
    }
    let pr_id: Uuid = sqlx::query_scalar(
        "INSERT INTO purchase_receipts (outlet_id, supplier_id, reference_number, notes, received_by) VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(auth.outlet_id)
    .bind(req.supplier_id)
    .bind(&ref_no)
    .bind(req.notes.as_deref())
    .bind(auth.user_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|_| AppError::conflict("Nomor referensi penerimaan sudah terdaftar"))?;

    for it in req.items {
        if it.quantity <= dec!(0) {
            return Err(AppError::bad_request("Jumlah barang diterima harus lebih dari 0"));
        }
        if it.unit_cost < dec!(0) {
            return Err(AppError::bad_request("Harga beli satuan tidak boleh negatif"));
        }
        let urow = sqlx::query(
            r#"
            SELECT u_from.dimension AS fd, u_from.to_base_factor AS ff,
                   u_to.dimension AS td, u_to.to_base_factor AS tf
            FROM ingredients i
            JOIN units u_from ON u_from.code = $2
            JOIN units u_to ON u_to.code = i.unit_code
            WHERE i.id = $1 AND i.outlet_id = $3 AND i.is_active = TRUE
            "#,
        )
        .bind(it.ingredient_id)
        .bind(&it.unit_code)
        .bind(auth.outlet_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::bad_request("Bahan atau satuan tidak valid pada outlet ini"))?;

        let converted = convert_unit_quantity(
            it.quantity,
            &urow.get::<String, _>("fd"),
            urow.get("ff"),
            &urow.get::<String, _>("td"),
            urow.get("tf"),
        )
        .ok_or_else(|| AppError::bad_request("Satuan penerimaan tidak kompatibel dengan bahan"))?;

        let pr_item_id: Uuid = sqlx::query_scalar(
            "INSERT INTO purchase_receipt_items (purchase_receipt_id, ingredient_id, quantity, unit_code, unit_cost) VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(pr_id)
        .bind(it.ingredient_id)
        .bind(it.quantity)
        .bind(&it.unit_code)
        .bind(it.unit_cost)
        .fetch_one(&mut *tx)
        .await?;

        if it.unit_cost > dec!(0) && converted > dec!(0) {
            let cost_per_ing_unit = (it.quantity * it.unit_cost / converted).round_dp(2);
            sqlx::query("UPDATE ingredients SET cost_per_unit = $2, updated_at = NOW() WHERE id = $1 AND outlet_id = $3")
                .bind(it.ingredient_id)
                .bind(cost_per_ing_unit)
                .bind(auth.outlet_id)
                .execute(&mut *tx)
                .await?;
        }

        // Sertakan pr_item_id agar bahan yang sama di 2 baris PO tetap menambah stok keduanya
        let source_ref = format!("PURCHASE:{pr_id}:{pr_item_id}");
        let reason = format!("Penerimaan barang supplier ({ref_no})");
        apply_movement_tx(
            &mut tx,
            auth.outlet_id,
            it.ingredient_id,
            "PURCHASE_IN",
            converted,
            &source_ref,
            Some("PURCHASE_RECEIPT"),
            Some(pr_id),
            Some(&reason),
            Some(auth.user_id),
            "ALLOW",
        )
        .await?;
    }

    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "inventory.purchase_receipt",
        "PURCHASE_RECEIPT",
        Some(&pr_id.to_string()),
        "SUCCESS",
        req.notes.as_deref(),
        Some(json!({ "reference_number": ref_no })),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(json!({ "id": pr_id, "reference_number": ref_no })))
}
