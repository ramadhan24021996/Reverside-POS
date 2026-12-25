use crate::auth::AuthUser;
use crate::error::AppResult;
use crate::AppState;
use axum::{
    extract::{Query, State},
    routing::get,
    Json, Router,
};
use chrono::{DateTime, FixedOffset, NaiveDate, TimeZone, Utc};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/reports/dashboard", get(dashboard_summary))
        .route("/reports/sales", get(sales_report))
        .route("/reports/products", get(product_sales_report))
        .route("/reports/payments", get(payment_method_report))
        .route("/reports/voids-refunds", get(voids_refunds_report))
}

#[derive(Deserialize)]
pub struct DateFilter {
    pub from: Option<String>,
    pub to: Option<String>,
}

fn parse_range(f: &DateFilter) -> (DateTime<Utc>, DateTime<Utc>) {
    // Gunakan Asia/Jakarta (+07:00) agar laporan harian sesuai operasional toko Indonesia
    let wib = FixedOffset::east_opt(7 * 3600).expect("valid WIB offset");
    let from = f
        .from
        .as_deref()
        .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
        .and_then(|d| d.and_hms_opt(0, 0, 0))
        .and_then(|dt| wib.from_local_datetime(&dt).single())
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|| Utc::now() - chrono::Duration::days(30));

    let to = f
        .to
        .as_deref()
        .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
        .and_then(|d| d.and_hms_opt(23, 59, 59))
        .and_then(|dt| wib.from_local_datetime(&dt).single())
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|| Utc::now() + chrono::Duration::days(1));
    (from, to)
}

async fn dashboard_summary(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Value>> {
    auth.require_permission("dashboard.view")?;

    let today_sales: Decimal = sqlx::query_scalar(
        r#"
        SELECT COALESCE(SUM(p.amount - p.refunded_amount), 0)
        FROM payments p
        WHERE p.outlet_id = $1
          AND p.status IN ('SUCCEEDED', 'PARTIALLY_REFUNDED', 'REFUNDED')
          AND (p.created_at AT TIME ZONE 'Asia/Jakarta')::date = (NOW() AT TIME ZONE 'Asia/Jakarta')::date
        "#,
    )
    .bind(auth.outlet_id)
    .fetch_one(&state.pool)
    .await?;

    let today_tx: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM payments p
        WHERE p.outlet_id = $1
          AND p.status IN ('SUCCEEDED', 'PARTIALLY_REFUNDED')
          AND (p.created_at AT TIME ZONE 'Asia/Jakarta')::date = (NOW() AT TIME ZONE 'Asia/Jakarta')::date
        "#,
    )
    .bind(auth.outlet_id)
    .fetch_one(&state.pool)
    .await?;

    let active_orders: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM orders WHERE outlet_id = $1 AND status IN ('DRAFT','SUBMITTED','CONFIRMED','IN_PREPARATION','READY')",
    )
    .bind(auth.outlet_id)
    .fetch_one(&state.pool)
    .await?;

    let occupied_tables: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM dining_tables WHERE outlet_id = $1 AND status = 'OCCUPIED'",
    )
    .bind(auth.outlet_id)
    .fetch_one(&state.pool)
    .await?;

    let total_tables: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM dining_tables WHERE outlet_id = $1 AND is_active = TRUE",
    )
    .bind(auth.outlet_id)
    .fetch_one(&state.pool)
    .await?;

    let low_stock_count: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM ingredients i
        LEFT JOIN stock_balances sb ON sb.ingredient_id = i.id
        WHERE i.outlet_id = $1 AND i.is_active = TRUE AND COALESCE(sb.quantity, 0) <= i.min_stock
        "#,
    )
    .bind(auth.outlet_id)
    .fetch_one(&state.pool)
    .await?;

    let kitchen_queue: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM preparation_items pi
        JOIN preparation_tickets pt ON pt.id = pi.ticket_id
        WHERE pt.outlet_id = $1
          AND pi.station_code = 'KITCHEN'
          AND pi.status IN ('QUEUED','ACCEPTED','PREPARING')
        "#,
    )
    .bind(auth.outlet_id)
    .fetch_one(&state.pool)
    .await?;

    let bar_queue: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM preparation_items pi
        JOIN preparation_tickets pt ON pt.id = pi.ticket_id
        WHERE pt.outlet_id = $1
          AND pi.station_code = 'BAR'
          AND pi.status IN ('QUEUED','ACCEPTED','PREPARING')
        "#,
    )
    .bind(auth.outlet_id)
    .fetch_one(&state.pool)
    .await?;

    let pay_breakdown = sqlx::query(
        r#"
        SELECT method, COUNT(*)::BIGINT AS tx_count, COALESCE(SUM(amount - refunded_amount), 0) AS total
        FROM payments
        WHERE outlet_id = $1
          AND status IN ('SUCCEEDED', 'PARTIALLY_REFUNDED', 'REFUNDED')
        GROUP BY method
        ORDER BY total DESC
        "#,
    )
    .bind(auth.outlet_id)
    .fetch_all(&state.pool)
    .await?;

    let top_products = sqlx::query(
        r#"
        SELECT oi.product_name_snapshot AS name, SUM(oi.quantity)::BIGINT AS qty, SUM(oi.line_total) AS revenue
        FROM order_items oi
        JOIN orders o ON o.id = oi.order_id
        WHERE o.outlet_id = $1 AND o.payment_status IN ('PAID', 'PARTIALLY_REFUNDED') AND oi.status <> 'CANCELLED'
        GROUP BY oi.product_name_snapshot
        ORDER BY qty DESC
        LIMIT 5
        "#,
    )
    .bind(auth.outlet_id)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(json!({
        "today_sales": today_sales.to_string(),
        "today_transactions": today_tx,
        "active_orders": active_orders,
        "occupied_tables": occupied_tables,
        "total_tables": total_tables,
        "low_stock_count": low_stock_count,
        "kitchen_queue": kitchen_queue,
        "bar_queue": bar_queue,
        "payment_breakdown": pay_breakdown.into_iter().map(|r| json!({
            "method": r.get::<String, _>("method"),
            "tx_count": r.get::<i64, _>("tx_count"),
            "total": r.get::<Decimal, _>("total").to_string(),
        })).collect::<Vec<_>>(),
        "top_products": top_products.into_iter().map(|r| json!({
            "name": r.get::<String, _>("name"),
            "qty": r.get::<i64, _>("qty"),
            "revenue": r.get::<Decimal, _>("revenue").to_string(),
        })).collect::<Vec<_>>(),
    })))
}

async fn sales_report(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(filter): Query<DateFilter>,
) -> AppResult<Json<Value>> {
    auth.require_permission("report.view")?;
    let (from, to) = parse_range(&filter);

    let summary = sqlx::query(
        r#"
        SELECT
            COUNT(*) FILTER (WHERE o.payment_status IN ('PAID', 'PARTIALLY_REFUNDED', 'REFUNDED'))::BIGINT AS order_count,
            COALESCE(SUM(o.subtotal) FILTER (WHERE o.payment_status IN ('PAID', 'PARTIALLY_REFUNDED', 'REFUNDED')), 0) AS gross_sales,
            COALESCE(SUM(o.discount_amount + o.loyalty_discount_amount) FILTER (WHERE o.payment_status IN ('PAID', 'PARTIALLY_REFUNDED', 'REFUNDED')), 0) AS total_discounts,
            COALESCE(SUM(o.service_charge_amount) FILTER (WHERE o.payment_status IN ('PAID', 'PARTIALLY_REFUNDED', 'REFUNDED')), 0) AS total_service,
            COALESCE(SUM(o.tax_amount) FILTER (WHERE o.payment_status IN ('PAID', 'PARTIALLY_REFUNDED', 'REFUNDED')), 0) AS total_tax,
            COALESCE(SUM(o.total_amount) FILTER (WHERE o.payment_status IN ('PAID', 'PARTIALLY_REFUNDED', 'REFUNDED')), 0) AS total_billed,
            COUNT(*) FILTER (WHERE o.status = 'CANCELLED')::BIGINT AS void_count
        FROM orders o
        WHERE o.outlet_id = $1 AND o.created_at BETWEEN $2 AND $3
        "#,
    )
    .bind(auth.outlet_id)
    .bind(from)
    .bind(to)
    .fetch_one(&state.pool)
    .await?;

    let total_refunds: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount), 0) FROM refunds WHERE outlet_id = $1 AND created_at BETWEEN $2 AND $3",
    )
    .bind(auth.outlet_id)
    .bind(from)
    .bind(to)
    .fetch_one(&state.pool)
    .await?;

    let settled_payments: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount), 0) FROM payments WHERE outlet_id = $1 AND status IN ('SUCCEEDED','PARTIALLY_REFUNDED','REFUNDED') AND created_at BETWEEN $2 AND $3",
    )
    .bind(auth.outlet_id)
    .bind(from)
    .bind(to)
    .fetch_one(&state.pool)
    .await?;

    let gross: Decimal = summary.get("gross_sales");
    let discounts: Decimal = summary.get("total_discounts");
    let net_sales = (settled_payments - total_refunds).round_dp(2);

    let daily = sqlx::query(
        r#"
        SELECT (p.created_at AT TIME ZONE 'Asia/Jakarta')::date::text AS day,
               COUNT(*)::BIGINT AS tx_count,
               COALESCE(SUM(p.amount - p.refunded_amount), 0) AS net_amount
        FROM payments p
        WHERE p.outlet_id = $1
          AND p.status IN ('SUCCEEDED', 'PARTIALLY_REFUNDED', 'REFUNDED')
          AND p.created_at BETWEEN $2 AND $3
        GROUP BY day
        ORDER BY day DESC
        "#,
    )
    .bind(auth.outlet_id)
    .bind(from)
    .bind(to)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(json!({
        "order_count": summary.get::<i64, _>("order_count"),
        "gross_sales": gross.to_string(),
        "total_discounts": discounts.to_string(),
        "total_service": summary.get::<Decimal, _>("total_service").to_string(),
        "total_tax": summary.get::<Decimal, _>("total_tax").to_string(),
        "total_billed": summary.get::<Decimal, _>("total_billed").to_string(),
        "settled_payments": settled_payments.to_string(),
        "total_refunds": total_refunds.to_string(),
        "net_sales": net_sales.to_string(),
        "void_count": summary.get::<i64, _>("void_count"),
        "reconciled": summary.get::<Decimal, _>("total_billed") == settled_payments,
        "daily": daily.into_iter().map(|r| json!({
            "day": r.get::<String, _>("day"),
            "tx_count": r.get::<i64, _>("tx_count"),
            "net_amount": r.get::<Decimal, _>("net_amount").to_string(),
        })).collect::<Vec<_>>(),
    })))
}

async fn product_sales_report(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(filter): Query<DateFilter>,
) -> AppResult<Json<Vec<Value>>> {
    auth.require_permission("report.view")?;
    let (from, to) = parse_range(&filter);
    let rows = sqlx::query(
        r#"
        SELECT oi.sku_snapshot, oi.product_name_snapshot, oi.station_code,
               SUM(oi.quantity)::BIGINT AS qty_sold,
               SUM(oi.line_total) AS revenue
        FROM order_items oi
        JOIN orders o ON o.id = oi.order_id
        WHERE o.outlet_id = $1
          AND o.payment_status IN ('PAID', 'PARTIALLY_REFUNDED')
          AND oi.status <> 'CANCELLED'
          AND o.created_at BETWEEN $2 AND $3
        GROUP BY oi.sku_snapshot, oi.product_name_snapshot, oi.station_code
        ORDER BY revenue DESC
        "#,
    )
    .bind(auth.outlet_id)
    .bind(from)
    .bind(to)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| json!({
                "sku": r.get::<String, _>("sku_snapshot"),
                "product_name": r.get::<String, _>("product_name_snapshot"),
                "station_code": r.get::<String, _>("station_code"),
                "qty_sold": r.get::<i64, _>("qty_sold"),
                "revenue": r.get::<Decimal, _>("revenue").to_string(),
            }))
            .collect(),
    ))
}

async fn payment_method_report(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(filter): Query<DateFilter>,
) -> AppResult<Json<Vec<Value>>> {
    auth.require_permission("report.view")?;
    let (from, to) = parse_range(&filter);
    let rows = sqlx::query(
        r#"
        SELECT method, status, COUNT(*)::BIGINT AS tx_count,
               COALESCE(SUM(amount), 0) AS total_amount,
               COALESCE(SUM(refunded_amount), 0) AS total_refunded
        FROM payments
        WHERE outlet_id = $1 AND created_at BETWEEN $2 AND $3
        GROUP BY method, status
        ORDER BY method, status
        "#,
    )
    .bind(auth.outlet_id)
    .bind(from)
    .bind(to)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| json!({
                "method": r.get::<String, _>("method"),
                "status": r.get::<String, _>("status"),
                "tx_count": r.get::<i64, _>("tx_count"),
                "total_amount": r.get::<Decimal, _>("total_amount").to_string(),
                "total_refunded": r.get::<Decimal, _>("total_refunded").to_string(),
            }))
            .collect(),
    ))
}

async fn voids_refunds_report(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(filter): Query<DateFilter>,
) -> AppResult<Json<Value>> {
    auth.require_permission("report.view")?;
    let (from, to) = parse_range(&filter);

    let voids = sqlx::query(
        r#"
        SELECT order_number, total_amount, cancel_reason, cancelled_at
        FROM orders
        WHERE outlet_id = $1 AND status = 'CANCELLED' AND created_at BETWEEN $2 AND $3
        ORDER BY cancelled_at DESC
        "#,
    )
    .bind(auth.outlet_id)
    .bind(from)
    .bind(to)
    .fetch_all(&state.pool)
    .await?;

    let refunds = sqlx::query(
        r#"
        SELECT r.amount, r.reason, r.created_at, o.order_number, p.method, u.full_name AS actor_name
        FROM refunds r
        JOIN orders o ON o.id = r.order_id
        JOIN payments p ON p.id = r.payment_id
        JOIN users u ON u.id = r.created_by
        WHERE r.outlet_id = $1 AND r.created_at BETWEEN $2 AND $3
        ORDER BY r.created_at DESC
        "#,
    )
    .bind(auth.outlet_id)
    .bind(from)
    .bind(to)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(json!({
        "voids": voids.into_iter().map(|r| json!({
            "order_number": r.get::<String, _>("order_number"),
            "total_amount": r.get::<Decimal, _>("total_amount").to_string(),
            "reason": r.get::<Option<String>, _>("cancel_reason"),
            "cancelled_at": r.get::<Option<DateTime<Utc>>, _>("cancelled_at").map(|d| d.to_rfc3339()),
        })).collect::<Vec<_>>(),
        "refunds": refunds.into_iter().map(|r| json!({
            "order_number": r.get::<String, _>("order_number"),
            "method": r.get::<String, _>("method"),
            "amount": r.get::<Decimal, _>("amount").to_string(),
            "reason": r.get::<String, _>("reason"),
            "actor_name": r.get::<String, _>("actor_name"),
            "created_at": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
        })).collect::<Vec<_>>(),
    })))
}
