use crate::error::AppResult;
use crate::models::domain::{calculate_order_totals, TotalsBreakdown};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::{Postgres, Row, Transaction};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct OutletRates {
    pub tax_enabled: bool,
    pub tax_rate: Decimal,
    pub service_charge_enabled: bool,
    pub service_charge_rate: Decimal,
    pub stock_deduction_trigger: String,
    pub negative_stock_policy: String,
    pub loyalty_earn_amount_per_point: Decimal,
    pub loyalty_redeem_value_per_point: Decimal,
    pub shift_variance_approval_threshold: Decimal,
    pub payment_provider_mode: String,
}

pub async fn load_outlet_settings_tx(
    tx: &mut Transaction<'_, Postgres>,
    outlet_id: Uuid,
) -> AppResult<OutletRates> {
    let row = sqlx::query(
        r#"
        SELECT tax_enabled, tax_rate, service_charge_enabled, service_charge_rate,
               stock_deduction_trigger, negative_stock_policy,
               loyalty_earn_amount_per_point, loyalty_redeem_value_per_point,
               shift_variance_approval_threshold, payment_provider_mode
        FROM outlet_settings
        WHERE outlet_id = $1
        "#,
    )
    .bind(outlet_id)
    .fetch_one(&mut **tx)
    .await?;

    Ok(OutletRates {
        tax_enabled: row.get("tax_enabled"),
        tax_rate: row.get("tax_rate"),
        service_charge_enabled: row.get("service_charge_enabled"),
        service_charge_rate: row.get("service_charge_rate"),
        stock_deduction_trigger: row.get("stock_deduction_trigger"),
        negative_stock_policy: row.get("negative_stock_policy"),
        loyalty_earn_amount_per_point: row.get("loyalty_earn_amount_per_point"),
        loyalty_redeem_value_per_point: row.get("loyalty_redeem_value_per_point"),
        shift_variance_approval_threshold: row.get("shift_variance_approval_threshold"),
        payment_provider_mode: row.get("payment_provider_mode"),
    })
}

/// Recompute and persist authoritative order totals from active (non-cancelled) order items.
pub async fn recalculate_order_totals_tx(
    tx: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
) -> AppResult<TotalsBreakdown> {
    let ord = sqlx::query(
        "SELECT outlet_id, discount_amount, loyalty_discount_amount FROM orders WHERE id = $1 FOR UPDATE",
    )
    .bind(order_id)
    .fetch_one(&mut **tx)
    .await?;

    let outlet_id: Uuid = ord.get("outlet_id");
    let discount_amount: Decimal = ord.get("discount_amount");
    let loyalty_discount_amount: Decimal = ord.get("loyalty_discount_amount");
    let settings = load_outlet_settings_tx(tx, outlet_id).await?;

    let subtotal: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(line_total), 0) FROM order_items WHERE order_id = $1 AND status <> 'CANCELLED'",
    )
    .bind(order_id)
    .fetch_one(&mut **tx)
    .await?;

    let svc_rate = if settings.service_charge_enabled {
        settings.service_charge_rate
    } else {
        dec!(0)
    };
    let tax_rate = if settings.tax_enabled {
        settings.tax_rate
    } else {
        dec!(0)
    };

    let totals = calculate_order_totals(subtotal, discount_amount, loyalty_discount_amount, svc_rate, tax_rate);

    sqlx::query(
        r#"
        UPDATE orders
        SET subtotal = $2,
            tax_rate = $3,
            tax_amount = $4,
            service_charge_rate = $5,
            service_charge_amount = $6,
            total_amount = $7,
            updated_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(order_id)
    .bind(totals.subtotal)
    .bind(tax_rate)
    .bind(totals.tax_amount)
    .bind(svc_rate)
    .bind(totals.service_charge_amount)
    .bind(totals.total_amount)
    .execute(&mut **tx)
    .await?;

    Ok(totals)
}
