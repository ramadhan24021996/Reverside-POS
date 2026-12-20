use crate::error::AppResult;
use crate::models::domain::calculate_earned_points;
use rust_decimal::Decimal;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

pub async fn get_member_balance_tx(
    tx: &mut Transaction<'_, Postgres>,
    member_id: Uuid,
) -> AppResult<i32> {
    let bal: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(points_delta), 0)::BIGINT FROM points_ledger WHERE member_id = $1",
    )
    .bind(member_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(bal as i32)
}

/// Idempotently award loyalty points after a settled order.
pub async fn earn_points_for_order_tx(
    tx: &mut Transaction<'_, Postgres>,
    outlet_id: Uuid,
    member_id: Uuid,
    order_id: Uuid,
    net_amount: Decimal,
    amount_per_point: Decimal,
    actor_id: Option<Uuid>,
) -> AppResult<i32> {
    let pts = calculate_earned_points(net_amount, amount_per_point);
    if pts <= 0 {
        return Ok(0);
    }

    let source_ref = format!("EARN:ORDER:{order_id}");
    let inserted = sqlx::query(
        r#"
        INSERT INTO points_ledger (outlet_id, member_id, entry_type, points_delta, order_id, source_ref, reason, created_by)
        VALUES ($1, $2, 'EARN', $3, $4, $5, 'Poin transaksi selesai', $6)
        ON CONFLICT (source_ref) DO NOTHING
        "#,
    )
    .bind(outlet_id)
    .bind(member_id)
    .bind(pts)
    .bind(order_id)
    .bind(&source_ref)
    .bind(actor_id)
    .execute(&mut **tx)
    .await?;

    if inserted.rows_affected() > 0 {
        Ok(pts)
    } else {
        Ok(0)
    }
}

/// Reverse earned points on refund/cancellation (idempotent).
pub async fn reverse_points_for_order_tx(
    tx: &mut Transaction<'_, Postgres>,
    outlet_id: Uuid,
    member_id: Uuid,
    order_id: Uuid,
    reason: &str,
    actor_id: Option<Uuid>,
) -> AppResult<i32> {
    let earned: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(points_delta), 0)::BIGINT FROM points_ledger WHERE order_id = $1 AND entry_type = 'EARN'",
    )
    .bind(order_id)
    .fetch_one(&mut **tx)
    .await?;

    if earned <= 0 {
        return Ok(0);
    }

    let source_ref = format!("REVERSE:ORDER:{order_id}");
    let inserted = sqlx::query(
        r#"
        INSERT INTO points_ledger (outlet_id, member_id, entry_type, points_delta, order_id, source_ref, reason, created_by)
        VALUES ($1, $2, 'REVERSE', $3, $4, $5, $6, $7)
        ON CONFLICT (source_ref) DO NOTHING
        "#,
    )
    .bind(outlet_id)
    .bind(member_id)
    .bind(-(earned as i32))
    .bind(order_id)
    .bind(&source_ref)
    .bind(reason)
    .bind(actor_id)
    .execute(&mut **tx)
    .await?;

    if inserted.rows_affected() > 0 {
        Ok(earned as i32)
    } else {
        Ok(0)
    }
}
