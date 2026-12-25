use crate::auth::AuthUser;
use crate::error::{AppError, AppResult};
use crate::services::audit::write_audit;
use crate::AppState;
use axum::{
    extract::{Path, State},
    routing::{get, patch, put},
    Json, Router,
};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::json;
use sqlx::Row;
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/stations", get(list_stations))
        .route("/categories", get(list_categories).post(create_category))
        .route(
            "/categories/:id",
            patch(update_category).delete(delete_category),
        )
        .route("/products", get(list_products).post(create_product))
        .route(
            "/products/:id",
            patch(update_product).delete(delete_product),
        )
        .route("/products/:id/modifiers", put(assign_product_modifiers))
        .route("/modifiers", get(list_modifier_groups).post(create_modifier_group))
        .route(
            "/modifiers/:id",
            axum::routing::delete(delete_modifier_group),
        )
}

async fn list_stations(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<serde_json::Value>>> {
    auth.require_permission("catalog.view")?;
    let rows = sqlx::query("SELECT id, code, name FROM stations WHERE outlet_id = $1 AND is_active = TRUE ORDER BY code")
        .bind(auth.outlet_id)
        .fetch_all(&state.pool)
        .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| json!({ "id": r.get::<Uuid, _>("id"), "code": r.get::<String, _>("code"), "name": r.get::<String, _>("name") }))
            .collect(),
    ))
}

async fn list_categories(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<serde_json::Value>>> {
    auth.require_permission("catalog.view")?;
    let rows = sqlx::query(
        "SELECT id, name, description, sort_order, is_active FROM categories WHERE outlet_id = $1 ORDER BY sort_order, name",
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
                    "description": r.get::<Option<String>, _>("description"),
                    "sort_order": r.get::<i32, _>("sort_order"),
                    "is_active": r.get::<bool, _>("is_active"),
                })
            })
            .collect(),
    ))
}

#[derive(Deserialize)]
pub struct CreateCategoryReq {
    pub name: String,
    pub description: Option<String>,
    pub sort_order: Option<i32>,
}

async fn create_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateCategoryReq>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("catalog.manage")?;
    if req.name.trim().is_empty() {
        return Err(AppError::bad_request("Nama kategori wajib diisi"));
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO categories (outlet_id, name, description, sort_order) VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(auth.outlet_id)
    .bind(req.name.trim())
    .bind(req.description.as_deref())
    .bind(req.sort_order.unwrap_or(0))
    .fetch_one(&state.pool)
    .await?;
    Ok(Json(json!({ "id": id })))
}

#[derive(Deserialize)]
pub struct UpdateCategoryReq {
    pub name: Option<String>,
    pub description: Option<String>,
    pub sort_order: Option<i32>,
    pub is_active: Option<bool>,
}

async fn update_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateCategoryReq>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("catalog.manage")?;
    if let Some(ref n) = req.name {
        if n.trim().is_empty() {
            return Err(AppError::bad_request("Nama kategori tidak boleh kosong"));
        }
    }
    let res = sqlx::query(
        r#"
        UPDATE categories
        SET name = COALESCE($3, name),
            description = COALESCE($4, description),
            sort_order = COALESCE($5, sort_order),
            is_active = COALESCE($6, is_active),
            updated_at = NOW()
        WHERE id = $1 AND outlet_id = $2
        "#,
    )
    .bind(id)
    .bind(auth.outlet_id)
    .bind(req.name.as_deref().map(str::trim))
    .bind(req.description.as_deref())
    .bind(req.sort_order)
    .bind(req.is_active)
    .execute(&state.pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Kategori tidak ditemukan"));
    }
    write_audit(
        &state.pool,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "category.update",
        "CATEGORY",
        Some(&id.to_string()),
        "SUCCESS",
        None,
        None,
    )
    .await?;
    Ok(Json(json!({ "ok": true })))
}

async fn delete_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("catalog.manage")?;
    let used: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM products WHERE category_id = $1 AND outlet_id = $2",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_one(&state.pool)
    .await?;
    if used > 0 {
        return Err(AppError::conflict(
            "Kategori masih digunakan oleh produk menu. Pindahkan/hapus produk terlebih dahulu.",
        ));
    }
    let res = sqlx::query("DELETE FROM categories WHERE id = $1 AND outlet_id = $2")
        .bind(id)
        .bind(auth.outlet_id)
        .execute(&state.pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Kategori tidak ditemukan"));
    }
    write_audit(
        &state.pool,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "category.delete",
        "CATEGORY",
        Some(&id.to_string()),
        "SUCCESS",
        None,
        None,
    )
    .await?;
    Ok(Json(json!({ "ok": true })))
}

async fn list_products(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<serde_json::Value>>> {
    auth.require_permission("catalog.view")?;
    let rows = sqlx::query(
        r#"
        SELECT p.id, p.category_id, c.name AS category_name, p.station_code, p.sku,
               p.name, p.description, p.price, p.image_url, p.is_available, p.is_active
        FROM products p
        JOIN categories c ON c.id = p.category_id
        WHERE p.outlet_id = $1 AND p.is_active = TRUE
        ORDER BY c.sort_order, p.name
        "#,
    )
    .bind(auth.outlet_id)
    .fetch_all(&state.pool)
    .await?;

    let mut result = Vec::with_capacity(rows.len());
    for r in rows {
        let pid: Uuid = r.get("id");
        let g_rows = sqlx::query(
            r#"
            SELECT mg.id, mg.name, mg.min_select, mg.max_select, mg.is_required
            FROM product_modifier_groups pmg
            JOIN modifier_groups mg ON mg.id = pmg.group_id
            WHERE pmg.product_id = $1 AND mg.is_active = TRUE
            ORDER BY mg.name
            "#,
        )
        .bind(pid)
        .fetch_all(&state.pool)
        .await?;

        let mut modifier_groups = Vec::new();
        for g in g_rows {
            let gid: Uuid = g.get("id");
            let opts = sqlx::query(
                "SELECT id, name, price_delta, is_available FROM modifier_options WHERE group_id = $1 ORDER BY sort_order, name",
            )
            .bind(gid)
            .fetch_all(&state.pool)
            .await?;
            let opt_json: Vec<serde_json::Value> = opts
                .into_iter()
                .map(|o| {
                    json!({
                        "id": o.get::<Uuid, _>("id"),
                        "name": o.get::<String, _>("name"),
                        "price_delta": o.get::<Decimal, _>("price_delta").to_string(),
                        "is_available": o.get::<bool, _>("is_available"),
                    })
                })
                .collect();
            modifier_groups.push(json!({
                "id": gid,
                "name": g.get::<String, _>("name"),
                "min_select": g.get::<i32, _>("min_select"),
                "max_select": g.get::<i32, _>("max_select"),
                "is_required": g.get::<bool, _>("is_required"),
                "options": opt_json,
            }));
        }

        result.push(json!({
            "id": pid,
            "category_id": r.get::<Uuid, _>("category_id"),
            "category_name": r.get::<String, _>("category_name"),
            "station_code": r.get::<String, _>("station_code"),
            "sku": r.get::<String, _>("sku"),
            "name": r.get::<String, _>("name"),
            "description": r.get::<Option<String>, _>("description"),
            "price": r.get::<Decimal, _>("price").to_string(),
            "image_url": r.get::<Option<String>, _>("image_url"),
            "is_available": r.get::<bool, _>("is_available"),
            "is_active": r.get::<bool, _>("is_active"),
            "modifier_groups": modifier_groups,
        }));
    }

    Ok(Json(result))
}

#[derive(Deserialize)]
pub struct CreateProductReq {
    pub category_id: Uuid,
    pub station_code: String,
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    pub price: Decimal,
    pub modifier_group_ids: Option<Vec<Uuid>>,
}

async fn create_product(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateProductReq>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("catalog.manage")?;
    if req.name.trim().is_empty() || req.sku.trim().is_empty() || req.price < Decimal::ZERO {
        return Err(AppError::bad_request("SKU, nama, dan harga valid wajib diisi"));
    }
    let mut tx = state.pool.begin().await?;
    let id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO products (outlet_id, category_id, station_code, sku, name, description, price)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING id
        "#,
    )
    .bind(auth.outlet_id)
    .bind(req.category_id)
    .bind(req.station_code.to_uppercase())
    .bind(req.sku.trim().to_uppercase())
    .bind(req.name.trim())
    .bind(req.description.as_deref())
    .bind(req.price)
    .fetch_one(&mut *tx)
    .await
    .map_err(|_| AppError::conflict("SKU produk sudah terdaftar atau stasiun tidak valid"))?;

    if let Some(gids) = req.modifier_group_ids {
        for gid in gids {
            sqlx::query("INSERT INTO product_modifier_groups (product_id, group_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
                .bind(id)
                .bind(gid)
                .execute(&mut *tx)
                .await?;
        }
    }

    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "product.create",
        "PRODUCT",
        Some(&id.to_string()),
        "SUCCESS",
        None,
        Some(json!({ "sku": req.sku, "name": req.name, "price": req.price.to_string() })),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "id": id })))
}

#[derive(Deserialize)]
pub struct UpdateProductReq {
    pub name: Option<String>,
    pub price: Option<Decimal>,
    pub station_code: Option<String>,
    pub is_available: Option<bool>,
    pub is_active: Option<bool>,
    pub description: Option<String>,
}

async fn update_product(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateProductReq>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("catalog.manage")?;
    if let Some(p) = req.price {
        if p < Decimal::ZERO {
            return Err(AppError::bad_request("Harga tidak boleh negatif"));
        }
    }
    let station_norm = if let Some(ref st) = req.station_code {
        let s = st.trim().to_uppercase();
        if !matches!(s.as_str(), "KITCHEN" | "BAR") {
            return Err(AppError::bad_request("station_code harus KITCHEN atau BAR"));
        }
        Some(s)
    } else {
        None
    };
    let updated = sqlx::query(
        r#"
        UPDATE products
        SET name = COALESCE($2, name),
            price = COALESCE($3, price),
            station_code = COALESCE($4, station_code),
            is_available = COALESCE($5, is_available),
            is_active = COALESCE($6, is_active),
            description = COALESCE($7, description),
            updated_at = NOW()
        WHERE id = $1 AND outlet_id = $8
        "#,
    )
    .bind(id)
    .bind(req.name.as_deref().map(str::trim))
    .bind(req.price)
    .bind(station_norm.as_deref())
    .bind(req.is_available)
    .bind(req.is_active)
    .bind(req.description.as_deref())
    .bind(auth.outlet_id)
    .execute(&state.pool)
    .await?;
    if updated.rows_affected() == 0 {
        return Err(AppError::not_found("Produk tidak ditemukan pada outlet ini"));
    }

    write_audit(
        &state.pool,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "product.update",
        "PRODUCT",
        Some(&id.to_string()),
        "SUCCESS",
        None,
        Some(json!({ "price": req.price.map(|p| p.to_string()), "is_available": req.is_available })),
    )
    .await?;
    Ok(Json(json!({ "ok": true })))
}

async fn delete_product(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("catalog.manage")?;
    let res = sqlx::query(
        "UPDATE products SET is_active = FALSE, is_available = FALSE, updated_at = NOW() WHERE id = $1 AND outlet_id = $2",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .execute(&state.pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Produk tidak ditemukan"));
    }
    write_audit(
        &state.pool,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "product.delete",
        "PRODUCT",
        Some(&id.to_string()),
        "SUCCESS",
        Some("Soft delete produk"),
        None,
    )
    .await?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct AssignModifiersReq {
    pub modifier_group_ids: Vec<Uuid>,
}

async fn assign_product_modifiers(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<AssignModifiersReq>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("catalog.manage")?;
    let mut tx = state.pool.begin().await?;
    let exists: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM products WHERE id = $1 AND outlet_id = $2",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&mut *tx)
    .await?;
    if exists.is_none() {
        return Err(AppError::not_found("Produk tidak ditemukan"));
    }
    sqlx::query("DELETE FROM product_modifier_groups WHERE product_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    for gid in &req.modifier_group_ids {
        let valid_group: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM modifier_groups WHERE id = $1 AND outlet_id = $2 AND is_active = TRUE",
        )
        .bind(gid)
        .bind(auth.outlet_id)
        .fetch_optional(&mut *tx)
        .await?;
        if valid_group.is_some() {
            sqlx::query(
                "INSERT INTO product_modifier_groups (product_id, group_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            )
            .bind(id)
            .bind(gid)
            .execute(&mut *tx)
            .await?;
        }
    }
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

async fn list_modifier_groups(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<serde_json::Value>>> {
    auth.require_permission("catalog.view")?;
    let groups = sqlx::query(
        "SELECT id, name, min_select, max_select, is_required FROM modifier_groups WHERE outlet_id = $1 AND is_active = TRUE ORDER BY name",
    )
    .bind(auth.outlet_id)
    .fetch_all(&state.pool)
    .await?;
    let mut out = Vec::new();
    for g in groups {
        let gid: Uuid = g.get("id");
        let opts = sqlx::query(
            "SELECT id, name, price_delta, is_available FROM modifier_options WHERE group_id = $1 ORDER BY sort_order, name",
        )
        .bind(gid)
        .fetch_all(&state.pool)
        .await?;
        out.push(json!({
            "id": gid,
            "name": g.get::<String, _>("name"),
            "min_select": g.get::<i32, _>("min_select"),
            "max_select": g.get::<i32, _>("max_select"),
            "is_required": g.get::<bool, _>("is_required"),
            "options": opts.into_iter().map(|o| json!({
                "id": o.get::<Uuid, _>("id"),
                "name": o.get::<String, _>("name"),
                "price_delta": o.get::<Decimal, _>("price_delta").to_string(),
                "is_available": o.get::<bool, _>("is_available"),
            })).collect::<Vec<_>>(),
        }));
    }
    Ok(Json(out))
}

#[derive(Deserialize)]
pub struct ModifierOptInput {
    pub name: String,
    pub price_delta: Decimal,
}

#[derive(Deserialize)]
pub struct CreateModifierGroupReq {
    pub name: String,
    pub min_select: Option<i32>,
    pub max_select: Option<i32>,
    pub is_required: Option<bool>,
    pub options: Vec<ModifierOptInput>,
}

async fn create_modifier_group(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateModifierGroupReq>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("catalog.manage")?;
    let mut tx = state.pool.begin().await?;
    let gid: Uuid = sqlx::query_scalar(
        "INSERT INTO modifier_groups (outlet_id, name, min_select, max_select, is_required) VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(auth.outlet_id)
    .bind(req.name.trim())
    .bind(req.min_select.unwrap_or(0))
    .bind(req.max_select.unwrap_or(1))
    .bind(req.is_required.unwrap_or(false))
    .fetch_one(&mut *tx)
    .await?;

    for (idx, opt) in req.options.iter().enumerate() {
        sqlx::query("INSERT INTO modifier_options (group_id, name, price_delta, sort_order) VALUES ($1, $2, $3, $4)")
            .bind(gid)
            .bind(opt.name.trim())
            .bind(opt.price_delta)
            .bind(idx as i32)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(Json(json!({ "id": gid })))
}

async fn delete_modifier_group(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("catalog.manage")?;
    let res = sqlx::query(
        "UPDATE modifier_groups SET is_active = FALSE WHERE id = $1 AND outlet_id = $2",
    )
    .bind(id)
    .bind(auth.outlet_id)
    .execute(&state.pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Grup modifier tidak ditemukan"));
    }
    sqlx::query("DELETE FROM product_modifier_groups WHERE group_id = $1")
        .bind(id)
        .execute(&state.pool)
        .await?;
    Ok(Json(json!({ "ok": true })))
}
