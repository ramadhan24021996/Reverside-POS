use crate::error::{AppError, AppResult};
use crate::models::domain::convert_unit_quantity;
use crate::services::gowa::{configured_max_attempts, enqueue_notification_tx};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::json;
use sqlx::{Postgres, Row, Transaction};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct StockPostingResult {
    pub warnings: Vec<String>,
    pub posted_count: usize,
}

/// Apply an idempotent inventory movement inside an active DB transaction.
/// Returns `Ok(Some(balance_after))` when inserted, or `Ok(None)` when `source_ref` already existed.
pub async fn apply_movement_tx(
    tx: &mut Transaction<'_, Postgres>,
    outlet_id: Uuid,
    ingredient_id: Uuid,
    movement_type: &str,
    quantity_delta: Decimal,
    source_ref: &str,
    source_type: Option<&str>,
    source_id: Option<Uuid>,
    reason: Option<&str>,
    actor_id: Option<Uuid>,
    negative_stock_policy: &str,
) -> AppResult<(Option<Decimal>, Option<String>)> {
    // Check idempotency first
    let existing: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM inventory_movements WHERE source_ref = $1")
            .bind(source_ref)
            .fetch_optional(&mut **tx)
            .await?;
    if existing.is_some() {
        return Ok((None, None));
    }

    // Lock current balance row
    let bal_row = sqlx::query(
        r#"
        SELECT sb.quantity, i.name, i.unit_code, i.min_stock
        FROM stock_balances sb
        JOIN ingredients i ON i.id = sb.ingredient_id
        WHERE sb.ingredient_id = $1
        FOR UPDATE OF sb
        "#,
    )
    .bind(ingredient_id)
    .fetch_one(&mut **tx)
    .await?;

    let current_qty: Decimal = bal_row.get("quantity");
    let ing_name: String = bal_row.get("name");
    let unit_code: String = bal_row.get("unit_code");
    let min_stock: Decimal = bal_row.get("min_stock");

    let new_qty = (current_qty + quantity_delta).round_dp(4);
    let mut warning: Option<String> = None;

    if new_qty < dec!(0) {
        match negative_stock_policy {
            "BLOCK" => {
                return Err(AppError::bad_request(format!(
                    "Stok bahan '{ing_name}' tidak mencukupi (tersedia {current_qty} {unit_code}, dibutuhkan {} {unit_code})",
                    quantity_delta.abs()
                )));
            }
            "WARN" => {
                warning = Some(format!(
                    "Peringatan stok negatif: '{ing_name}' menjadi {new_qty} {unit_code}"
                ));
            }
            _ => {}
        }
    } else if new_qty <= min_stock && quantity_delta < dec!(0) {
        warning = Some(format!(
            "Stok rendah: '{ing_name}' tersisa {new_qty} {unit_code} (minimum {min_stock} {unit_code})"
        ));
    }

    sqlx::query(
        "UPDATE stock_balances SET quantity = $2, updated_at = NOW() WHERE ingredient_id = $1",
    )
    .bind(ingredient_id)
    .bind(new_qty)
    .execute(&mut **tx)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO inventory_movements
            (outlet_id, ingredient_id, movement_type, quantity_delta, balance_after, source_ref, source_type, source_id, reason, created_by)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        "#,
    )
    .bind(outlet_id)
    .bind(ingredient_id)
    .bind(movement_type)
    .bind(quantity_delta)
    .bind(new_qty)
    .bind(source_ref)
    .bind(source_type)
    .bind(source_id)
    .bind(reason)
    .bind(actor_id)
    .execute(&mut **tx)
    .await?;

    if let Some(ref w) = warning {
        if quantity_delta < dec!(0) && new_qty <= min_stock {
            let low_rec: Option<String> = sqlx::query_scalar(
                "SELECT low_stock_recipient FROM whatsapp_device_configs WHERE outlet_id = $1 AND enabled = TRUE",
            )
            .bind(outlet_id)
            .fetch_optional(&mut **tx)
            .await?
            .flatten();
            if let Some(phone) = low_rec {
                let outlet_name: String = sqlx::query_scalar("SELECT name FROM outlets WHERE id = $1")
                    .bind(outlet_id)
                    .fetch_one(&mut **tx)
                    .await?;
                let day = chrono::Utc::now().format("%Y%m%d");
                let ev_id = format!("LOW_STOCK:{ingredient_id}:{day}");
                let _ = enqueue_notification_tx(
                    tx,
                    outlet_id,
                    &ev_id,
                    "LOW_STOCK",
                    &phone,
                    json!({
                        "outlet_name": outlet_name,
                        "ingredient_name": ing_name,
                        "balance": new_qty.to_string(),
                        "unit": unit_code,
                        "min_stock": min_stock.to_string(),
                        "warning": w,
                    }),
                    configured_max_attempts(),
                )
                .await?;
            }
        }
    }

    Ok((Some(new_qty), warning))
}

/// Post recipe-based consumption for all active items of an order.
/// Uses unique `source_ref = CONSUME:{order_item_id}:{ingredient_id}:v{version}` to prevent duplicate deductions
/// even if `stock_deduction_trigger` is changed between ORDER_SUBMITTED and PAYMENT_SUCCEEDED.
pub async fn consume_recipes_for_order_tx(
    tx: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
    outlet_id: Uuid,
    trigger: &str,
    negative_stock_policy: &str,
    actor_id: Option<Uuid>,
) -> AppResult<StockPostingResult> {
    let items = sqlx::query(
        r#"
        SELECT oi.id AS order_item_id, oi.product_id, oi.product_name_snapshot, oi.quantity
        FROM order_items oi
        WHERE oi.order_id = $1 AND oi.status <> 'CANCELLED'
        "#,
    )
    .bind(order_id)
    .fetch_all(&mut **tx)
    .await?;

    let mut warnings = Vec::new();
    let mut posted_count = 0usize;

    for item in items {
        let order_item_id: Uuid = item.get("order_item_id");
        let product_id: Uuid = item.get("product_id");
        let product_name: String = item.get("product_name_snapshot");
        let order_qty: i32 = item.get("quantity");

        let recipe_row = sqlx::query(
            r#"
            SELECT rv.id AS version_id, rv.version_number
            FROM recipes r
            JOIN recipe_versions rv ON rv.recipe_id = r.id AND rv.version_number = r.current_version
            WHERE r.product_id = $1
            "#,
        )
        .bind(product_id)
        .fetch_optional(&mut **tx)
        .await?;

        let Some(rrow) = recipe_row else { continue };
        let version_id: Uuid = rrow.get("version_id");
        let version_number: i32 = rrow.get("version_number");

        let recipe_items = sqlx::query(
            r#"
            SELECT ri.ingredient_id, ri.quantity,
                   u_from.dimension AS from_dim, u_from.to_base_factor AS from_factor,
                   u_to.dimension AS to_dim, u_to.to_base_factor AS to_factor
            FROM recipe_items ri
            JOIN ingredients i ON i.id = ri.ingredient_id
            JOIN units u_from ON u_from.code = ri.unit_code
            JOIN units u_to ON u_to.code = i.unit_code
            WHERE ri.recipe_version_id = $1
            "#,
        )
        .bind(version_id)
        .fetch_all(&mut **tx)
        .await?;

        for ri in recipe_items {
            let ingredient_id: Uuid = ri.get("ingredient_id");
            let qty: Decimal = ri.get("quantity");
            let from_dim: String = ri.get("from_dim");
            let from_factor: Decimal = ri.get("from_factor");
            let to_dim: String = ri.get("to_dim");
            let to_factor: Decimal = ri.get("to_factor");

            let per_item = convert_unit_quantity(qty, &from_dim, from_factor, &to_dim, to_factor)
                .ok_or_else(|| {
                    AppError::bad_request(format!(
                        "Satuan resep tidak kompatibel untuk produk '{product_name}'"
                    ))
                })?;

            let total_consume = (per_item * Decimal::from(order_qty)).round_dp(4);
            let source_ref = format!("CONSUME:{order_item_id}:{ingredient_id}:v{version_number}");
            let reason = format!("Konsumsi resep ({product_name} x{order_qty}, trigger {trigger})");

            let (posted, warning) = apply_movement_tx(
                tx,
                outlet_id,
                ingredient_id,
                "SALE_CONSUMPTION",
                -total_consume,
                &source_ref,
                Some("ORDER"),
                Some(order_id),
                Some(&reason),
                actor_id,
                negative_stock_policy,
            )
            .await?;

            if posted.is_some() {
                posted_count += 1;
            }
            if let Some(w) = warning {
                warnings.push(w);
            }
        }
    }

    Ok(StockPostingResult {
        warnings,
        posted_count,
    })
}

/// Reverse previously posted `SALE_CONSUMPTION` movements for an order (used on cancellation/refund).
pub async fn reverse_order_consumption_tx(
    tx: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
    outlet_id: Uuid,
    reason: &str,
    actor_id: Option<Uuid>,
) -> AppResult<usize> {
    let consumed = sqlx::query(
        r#"
        SELECT id, ingredient_id, quantity_delta
        FROM inventory_movements
        WHERE source_type = 'ORDER' AND source_id = $1 AND movement_type = 'SALE_CONSUMPTION'
        "#,
    )
    .bind(order_id)
    .fetch_all(&mut **tx)
    .await?;

    let mut reversed = 0usize;
    for row in consumed {
        let mov_id: Uuid = row.get("id");
        let ingredient_id: Uuid = row.get("ingredient_id");
        let qty_delta: Decimal = row.get("quantity_delta");
        let source_ref = format!("REVERSE:{mov_id}");
        let (posted, _) = apply_movement_tx(
            tx,
            outlet_id,
            ingredient_id,
            "RETURN",
            -qty_delta,
            &source_ref,
            Some("ORDER_REVERSAL"),
            Some(order_id),
            Some(reason),
            actor_id,
            "ALLOW",
        )
        .await?;
        if posted.is_some() {
            reversed += 1;
        }
    }
    Ok(reversed)
}
