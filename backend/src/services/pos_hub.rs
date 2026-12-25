use crate::error::{AppError, AppResult};
use crate::models::domain::can_transition_order;
use crate::realtime::RealtimeHub;
use crate::services::{
    audit::{write_audit, write_outbox},
    gowa::{configured_max_attempts, enqueue_notification_tx},
    inventory::consume_recipes_for_order_tx,
    loyalty::earn_points_for_order_tx,
    pricing::{load_outlet_settings_tx, recalculate_order_totals_tx},
    printing::enqueue_print_job_tx,
};
use chrono::Utc;
use rust_decimal::Decimal;
use serde_json::{json, Value};
use sqlx::{Postgres, Row, Transaction};
use std::collections::BTreeMap;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct SubmitResult {
    pub order_number: String,
    pub tickets_created: Vec<(String, String)>, // (station_code, ticket_number)
    pub inventory_warnings: Vec<String>,
}

/// POS Hub: submit a draft order (or newly added pending items on an active order)
/// and split/route items by station (`KITCHEN`, `BAR`) inside one atomic transaction.
pub async fn submit_order_and_route_tx(
    tx: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
    actor_id: Uuid,
    actor_username: &str,
) -> AppResult<SubmitResult> {
    let ord = sqlx::query(
        r#"
        SELECT id, outlet_id, order_number, order_type, order_channel, external_order_ref, table_id, created_by, status
        FROM orders
        WHERE id = $1
        FOR UPDATE
        "#,
    )
    .bind(order_id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(|| AppError::not_found("Order tidak ditemukan"))?;

    let outlet_id: Uuid = ord.get("outlet_id");
    let order_number: String = ord.get("order_number");
    let order_type: String = ord.get("order_type");
    let order_channel: Option<String> = ord.get("order_channel");
    let external_order_ref: Option<String> = ord.get("external_order_ref");
    let table_id: Option<Uuid> = ord.get("table_id");
    let created_by: Option<Uuid> = ord.get("created_by");
    let current_status: String = ord.get("status");

    let actor_display_name: String = if let Some(uid) = created_by {
        sqlx::query_scalar::<_, String>("SELECT full_name FROM users WHERE id = $1")
            .bind(uid)
            .fetch_optional(&mut **tx)
            .await?
            .unwrap_or_else(|| actor_username.to_string())
    } else {
        actor_username.to_string()
    };
    let wib_offset = chrono::FixedOffset::east_opt(7 * 3600).expect("valid WIB offset");
    let ordered_at_wib = Utc::now().with_timezone(&wib_offset).format("%H:%M WIB").to_string();

    if matches!(current_status.as_str(), "CANCELLED" | "REJECTED" | "COMPLETED") {
        return Err(AppError::conflict(format!(
            "Order berstatus {current_status} tidak dapat dikirim ulang"
        )));
    }

    let pending_items = sqlx::query(
        r#"
        SELECT oi.id, oi.product_name_snapshot, oi.station_code, oi.quantity, oi.notes
        FROM order_items oi
        WHERE oi.order_id = $1 AND oi.status = 'PENDING'
        ORDER BY oi.created_at
        "#,
    )
    .bind(order_id)
    .fetch_all(&mut **tx)
    .await?;

    if pending_items.is_empty() {
        return Err(AppError::bad_request(
            "Tidak ada item baru untuk dikirim ke dapur/bar",
        ));
    }

    // Group pending items by station_code
    let mut grouped: BTreeMap<String, Vec<(Uuid, String, i32, Option<String>)>> = BTreeMap::new();
    for item in pending_items {
        let item_id: Uuid = item.get("id");
        let name: String = item.get("product_name_snapshot");
        let station: String = item.get("station_code");
        let qty: i32 = item.get("quantity");
        let notes: Option<String> = item.get("notes");
        grouped
            .entry(station)
            .or_default()
            .push((item_id, name, qty, notes));
    }

    let table_code: Option<String> = if let Some(tid) = table_id {
        sqlx::query_scalar("SELECT table_code FROM dining_tables WHERE id = $1")
            .bind(tid)
            .fetch_optional(&mut **tx)
            .await?
    } else {
        None
    };

    let mut tickets_created = Vec::new();
    for (station_code, items) in grouped {
        let ticket_number = format!(
            "TKT-{}-{}-{}",
            station_code,
            Utc::now().format("%H%M%S"),
            &Uuid::new_v4().to_string()[..4].to_uppercase()
        );
        let ticket_id: Uuid = sqlx::query_scalar(
            r#"
            INSERT INTO preparation_tickets (outlet_id, order_id, station_code, ticket_number, status)
            VALUES ($1, $2, $3, $4, 'QUEUED')
            RETURNING id
            "#,
        )
        .bind(outlet_id)
        .bind(order_id)
        .bind(&station_code)
        .bind(&ticket_number)
        .fetch_one(&mut **tx)
        .await?;

        let mut ticket_items_json = Vec::new();
        for (item_id, name, qty, notes) in items {
            let mod_names: Vec<String> = sqlx::query_scalar(
                "SELECT option_name_snapshot FROM order_item_modifiers WHERE order_item_id = $1 ORDER BY id",
            )
            .bind(item_id)
            .fetch_all(&mut **tx)
            .await?;
            let modifiers_text = if mod_names.is_empty() {
                None
            } else {
                Some(mod_names.join(", "))
            };

            let prep_item_id: Uuid = sqlx::query_scalar(
                r#"
                INSERT INTO preparation_items
                    (ticket_id, order_id, order_item_id, station_code, product_name, quantity, modifiers_text, notes, status)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'QUEUED')
                RETURNING id
                "#,
            )
            .bind(ticket_id)
            .bind(order_id)
            .bind(item_id)
            .bind(&station_code)
            .bind(&name)
            .bind(qty)
            .bind(&modifiers_text)
            .bind(&notes)
            .fetch_one(&mut **tx)
            .await?;

            ticket_items_json.push(json!({
                "name": name,
                "quantity": qty,
                "modifiers": modifiers_text,
                "notes": notes,
            }));

            sqlx::query(
                "INSERT INTO preparation_status_history (preparation_item_id, from_status, to_status, changed_by) VALUES ($1, NULL, 'QUEUED', $2)",
            )
            .bind(prep_item_id)
            .bind(actor_id)
            .execute(&mut **tx)
            .await?;

            sqlx::query("UPDATE order_items SET status = 'QUEUED', updated_at = NOW() WHERE id = $1")
                .bind(item_id)
                .execute(&mut **tx)
                .await?;
        }

        let _ = enqueue_print_job_tx(
            tx,
            outlet_id,
            &station_code,
            "TICKET",
            json!({
                "station_code": station_code,
                "ticket_number": ticket_number,
                "order_number": order_number,
                "order_type": order_type,
                "order_channel": order_channel,
                "external_order_ref": external_order_ref,
                "table_code": table_code,
                "actor_name": actor_display_name,
                "ordered_at_wib": ordered_at_wib,
                "items": ticket_items_json,
            }),
        )
        .await?;

        tickets_created.push((station_code, ticket_number));
    }

    // Recalculate totals authoritatively
    let totals = recalculate_order_totals_tx(tx, order_id).await?;

    // Enqueue ORDER_CREATED notification (only if customer phone exists & gateway enabled)
    let cust_phone: Option<String> = sqlx::query_scalar(
        "SELECT c.phone FROM orders o JOIN customers c ON c.id = o.customer_id WHERE o.id = $1",
    )
    .bind(order_id)
    .fetch_optional(&mut **tx)
    .await?
    .flatten();
    if let Some(ref phone) = cust_phone {
        let outlet_name: String = sqlx::query_scalar("SELECT name FROM outlets WHERE id = $1")
            .bind(outlet_id)
            .fetch_one(&mut **tx)
            .await?;
        let event_id = format!("ORDER_CREATED:{order_id}");
        let _ = enqueue_notification_tx(
            tx,
            outlet_id,
            &event_id,
            "ORDER_CREATED",
            phone,
            json!({
                "outlet_name": outlet_name,
                "order_id": order_id,
                "order_number": order_number,
                "total_amount": totals.total_amount.to_string(),
            }),
            configured_max_attempts(),
        )
        .await?;
    }

    // Move order from DRAFT -> SUBMITTED (or keep active status if adding items)
    if current_status == "DRAFT" {
        sqlx::query(
            "UPDATE orders SET status = 'SUBMITTED', submitted_at = NOW(), updated_at = NOW() WHERE id = $1",
        )
        .bind(order_id)
        .execute(&mut **tx)
        .await?;
        sqlx::query(
            "INSERT INTO order_status_history (order_id, from_status, to_status, changed_by, reason) VALUES ($1, 'DRAFT', 'SUBMITTED', $2, 'Dikirim ke POS Hub')",
        )
        .bind(order_id)
        .bind(actor_id)
        .execute(&mut **tx)
        .await?;
    } else if current_status == "READY" || current_status == "SERVED" {
        sqlx::query("UPDATE orders SET status = 'IN_PREPARATION', updated_at = NOW() WHERE id = $1")
            .bind(order_id)
            .execute(&mut **tx)
            .await?;
        sqlx::query(
            "INSERT INTO order_status_history (order_id, from_status, to_status, changed_by, reason) VALUES ($1, $2, 'IN_PREPARATION', $3, 'Penambahan item baru')",
        )
        .bind(order_id)
        .bind(&current_status)
        .bind(actor_id)
        .execute(&mut **tx)
        .await?;
    }

    // Occupy dining table for dine-in orders
    if order_type == "DINE_IN" {
        if let Some(tid) = table_id {
            sqlx::query(
                "UPDATE dining_tables SET status = 'OCCUPIED', active_order_id = $2, updated_at = NOW() WHERE id = $1",
            )
            .bind(tid)
            .bind(order_id)
            .execute(&mut **tx)
            .await?;
        }
    }

    // Optional recipe consumption on ORDER_SUBMITTED trigger
    let settings = load_outlet_settings_tx(tx, outlet_id).await?;
    let mut inventory_warnings = Vec::new();
    if settings.stock_deduction_trigger == "ORDER_SUBMITTED" {
        let res = consume_recipes_for_order_tx(
            tx,
            order_id,
            outlet_id,
            "ORDER_SUBMITTED",
            &settings.negative_stock_policy,
            Some(actor_id),
        )
        .await?;
        inventory_warnings = res.warnings;
    }

    let ticket_payload: Vec<Value> = tickets_created
        .iter()
        .map(|(st, num)| json!({ "station": st, "ticket_number": num }))
        .collect();

    write_outbox(
        &mut **tx,
        outlet_id,
        "ORDER_SUBMITTED",
        "ORDER",
        order_id,
        json!({ "order_number": order_number, "tickets": ticket_payload }),
    )
    .await?;

    write_audit(
        &mut **tx,
        Some(outlet_id),
        Some(actor_id),
        Some(actor_username),
        "order.submit",
        "ORDER",
        Some(&order_id.to_string()),
        "SUCCESS",
        None,
        Some(json!({ "order_number": order_number, "tickets": ticket_payload })),
    )
    .await?;

    Ok(SubmitResult {
        order_number,
        tickets_created,
        inventory_warnings,
    })
}

/// Derive order-level preparation status from its active preparation items (PRD §7.9).
pub async fn sync_order_prep_status_tx(
    tx: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
    actor_id: Uuid,
) -> AppResult<String> {
    let current_status: String = sqlx::query_scalar("SELECT status FROM orders WHERE id = $1")
        .bind(order_id)
        .fetch_one(&mut **tx)
        .await?;

    if matches!(current_status.as_str(), "CANCELLED" | "REJECTED" | "COMPLETED") {
        return Ok(current_status);
    }

    let statuses: Vec<String> = sqlx::query_scalar(
        "SELECT status FROM preparation_items WHERE order_id = $1 AND status <> 'CANCELLED'",
    )
    .bind(order_id)
    .fetch_all(&mut **tx)
    .await?;

    if statuses.is_empty() {
        return Ok(current_status);
    }

    let next_status = if statuses.iter().all(|s| s == "SERVED") {
        "SERVED"
    } else if statuses.iter().all(|s| s == "READY" || s == "SERVED") {
        "READY"
    } else if statuses
        .iter()
        .any(|s| s == "ACCEPTED" || s == "PREPARING" || s == "READY" || s == "SERVED")
    {
        "IN_PREPARATION"
    } else {
        "SUBMITTED"
    };

    if next_status != current_status && can_transition_order(&current_status, next_status) {
        sqlx::query("UPDATE orders SET status = $2, updated_at = NOW() WHERE id = $1")
            .bind(order_id)
            .bind(next_status)
            .execute(&mut **tx)
            .await?;
        sqlx::query(
            "INSERT INTO order_status_history (order_id, from_status, to_status, changed_by, reason) VALUES ($1, $2, $3, $4, 'Sinkronisasi status stasiun')",
        )
        .bind(order_id)
        .bind(&current_status)
        .bind(next_status)
        .bind(actor_id)
        .execute(&mut **tx)
        .await?;

        // Enqueue ORDER_READY notification when all active items are ready
        if next_status == "READY" {
            let info = sqlx::query(
                r#"
                SELECT o.outlet_id, o.order_number, o.total_amount, c.phone, out.name AS outlet_name
                FROM orders o
                JOIN outlets out ON out.id = o.outlet_id
                LEFT JOIN customers c ON c.id = o.customer_id
                WHERE o.id = $1
                "#,
            )
            .bind(order_id)
            .fetch_optional(&mut **tx)
            .await?;
            if let Some(r) = info {
                if let Some(phone) = r.get::<Option<String>, _>("phone") {
                    let event_id = format!("ORDER_READY:{order_id}");
                    let _ = enqueue_notification_tx(
                        tx,
                        r.get("outlet_id"),
                        &event_id,
                        "ORDER_READY",
                        &phone,
                        json!({
                            "outlet_name": r.get::<String, _>("outlet_name"),
                            "order_id": order_id,
                            "order_number": r.get::<String, _>("order_number"),
                            "total_amount": r.get::<Decimal, _>("total_amount").to_string(),
                        }),
                        configured_max_attempts(),
                    )
                    .await?;
                }
            }
        }
    }

    Ok(next_status.to_string())
}

#[derive(Debug, Clone)]
pub struct SettlementOutcome {
    pub receipt_id: Uuid,
    pub receipt_number: String,
    pub inventory_warnings: Vec<String>,
    pub points_earned: i32,
}

/// Complete downstream effects after a verified payment succeeds (idempotent):
/// 1. Mark order payment_status = PAID (and release table if Dine-In)
/// 2. Issue unique receipt with immutable JSON snapshot
/// 3. Post recipe-based inventory consumption (if trigger == PAYMENT_SUCCEEDED)
/// 4. Post loyalty points earned (if member attached)
/// 5. Write outbox & audit log
pub async fn finalize_verified_payment_tx(
    tx: &mut Transaction<'_, Postgres>,
    payment_id: Uuid,
    actor_id: Option<Uuid>,
    actor_username: Option<&str>,
) -> AppResult<SettlementOutcome> {
    let prow = sqlx::query(
        r#"
        SELECT p.id, p.outlet_id, p.order_id, p.payment_ref, p.method, p.provider, p.provider_mode,
               p.amount, p.tendered_amount, p.change_amount, p.verified_at,
               o.order_number, o.order_type, o.order_channel, o.external_order_ref, o.table_id, o.member_id, o.customer_id,
               o.subtotal, o.discount_amount, o.loyalty_discount_amount,
               o.service_charge_rate, o.service_charge_amount, o.tax_rate, o.tax_amount, o.total_amount,
               o.status AS order_status
        FROM payments p
        JOIN orders o ON o.id = p.order_id
        WHERE p.id = $1
        FOR UPDATE OF o
        "#,
    )
    .bind(payment_id)
    .fetch_one(&mut **tx)
    .await?;

    let outlet_id: Uuid = prow.get("outlet_id");
    let order_id: Uuid = prow.get("order_id");
    let order_number: String = prow.get("order_number");
    let order_type: String = prow.get("order_type");
    let order_channel: Option<String> = prow.get("order_channel");
    let external_order_ref: Option<String> = prow.get("external_order_ref");
    let table_id: Option<Uuid> = prow.get("table_id");
    let member_id: Option<Uuid> = prow.get("member_id");
    let subtotal: Decimal = prow.get("subtotal");
    let discount_amount: Decimal = prow.get("discount_amount");
    let loyalty_discount_amount: Decimal = prow.get("loyalty_discount_amount");
    let service_charge_amount: Decimal = prow.get("service_charge_amount");
    let tax_amount: Decimal = prow.get("tax_amount");
    let total_amount: Decimal = prow.get("total_amount");
    let method: String = prow.get("method");
    let provider_mode: String = prow.get("provider_mode");
    let tendered: Option<Decimal> = prow.get("tendered_amount");
    let change: Option<Decimal> = prow.get("change_amount");
    let payment_ref: String = prow.get("payment_ref");
    let order_status: String = prow.get("order_status");

    // Mark order paid
    sqlx::query("UPDATE orders SET payment_status = 'PAID', updated_at = NOW() WHERE id = $1")
        .bind(order_id)
        .execute(&mut **tx)
        .await?;

    // If order already served/ready, mark completed; otherwise keep prep status independent!
    if matches!(order_status.as_str(), "SERVED") {
        sqlx::query(
            "UPDATE orders SET status = 'COMPLETED', completed_at = NOW(), updated_at = NOW() WHERE id = $1",
        )
        .bind(order_id)
        .execute(&mut **tx)
        .await?;
    }

    // Release dining table if active_order_id matches
    if let Some(tid) = table_id {
        sqlx::query(
            r#"
            UPDATE dining_tables
            SET status = 'CLEANING', active_order_id = NULL, updated_at = NOW()
            WHERE id = $1 AND active_order_id = $2
            "#,
        )
        .bind(tid)
        .bind(order_id)
        .execute(&mut **tx)
        .await?;
    }

    // Check existing receipt for idempotency
    let existing_receipt = sqlx::query(
        "SELECT id, receipt_number FROM receipts WHERE payment_id = $1",
    )
    .bind(payment_id)
    .fetch_optional(&mut **tx)
    .await?;

    let (receipt_id, receipt_number) = if let Some(r) = existing_receipt {
        (r.get::<Uuid, _>("id"), r.get::<String, _>("receipt_number"))
    } else {
        let outlet = sqlx::query(
            "SELECT o.name, o.address, o.phone, s.receipt_footer FROM outlets o JOIN outlet_settings s ON s.outlet_id = o.id WHERE o.id = $1",
        )
        .bind(outlet_id)
        .fetch_one(&mut **tx)
        .await?;

        let items = sqlx::query(
            "SELECT id, product_name_snapshot, quantity, unit_price, modifier_total, line_total, notes FROM order_items WHERE order_id = $1 AND status <> 'CANCELLED' ORDER BY created_at",
        )
        .bind(order_id)
        .fetch_all(&mut **tx)
        .await?;

        let mut items_json = Vec::new();
        for it in items {
            let iid: Uuid = it.get("id");
            let mods: Vec<String> = sqlx::query_scalar(
                "SELECT option_name_snapshot FROM order_item_modifiers WHERE order_item_id = $1",
            )
            .bind(iid)
            .fetch_all(&mut **tx)
            .await?;
            items_json.push(json!({
                "name": it.get::<String, _>("product_name_snapshot"),
                "quantity": it.get::<i32, _>("quantity"),
                "unit_price": it.get::<Decimal, _>("unit_price").to_string(),
                "modifier_total": it.get::<Decimal, _>("modifier_total").to_string(),
                "line_total": it.get::<Decimal, _>("line_total").to_string(),
                "modifiers": mods,
                "notes": it.get::<Option<String>, _>("notes"),
            }));
        }

        let cashier_name: Option<String> = if let Some(aid) = actor_id {
            sqlx::query_scalar::<_, String>("SELECT full_name FROM users WHERE id = $1")
                .bind(aid)
                .fetch_optional(&mut **tx)
                .await?
                .or_else(|| actor_username.map(str::to_string))
        } else {
            actor_username.map(str::to_string)
        };

        let receipt_number = format!(
            "RCP-{}-{}",
            Utc::now().format("%Y%m%d"),
            &Uuid::new_v4().to_string()[..6].to_uppercase()
        );
        let snapshot = json!({
            "receipt_number": receipt_number,
            "order_number": order_number,
            "order_type": order_type,
            "order_channel": order_channel,
            "external_order_ref": external_order_ref,
            "cashier_name": cashier_name,
            "payment_ref": payment_ref,
            "outlet_name": outlet.get::<String, _>("name"),
            "outlet_address": outlet.get::<Option<String>, _>("address"),
            "outlet_phone": outlet.get::<Option<String>, _>("phone"),
            "footer": outlet.get::<Option<String>, _>("receipt_footer"),
            "issued_at": Utc::now().to_rfc3339(),
            "payment_method": method,
            "provider_mode": provider_mode,
            "items": items_json,
            "subtotal": subtotal.to_string(),
            "discount_amount": discount_amount.to_string(),
            "loyalty_discount_amount": loyalty_discount_amount.to_string(),
            "service_charge_amount": service_charge_amount.to_string(),
            "tax_amount": tax_amount.to_string(),
            "total_amount": total_amount.to_string(),
            "tendered_amount": tendered.map(|d| d.to_string()),
            "change_amount": change.map(|d| d.to_string()),
        });

        let rid: Uuid = sqlx::query_scalar(
            r#"
            INSERT INTO receipts (outlet_id, order_id, payment_id, receipt_number, snapshot)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id
            "#,
        )
        .bind(outlet_id)
        .bind(order_id)
        .bind(payment_id)
        .bind(&receipt_number)
        .bind(&snapshot)
        .fetch_one(&mut **tx)
        .await?;

        sqlx::query(
            "INSERT INTO receipt_delivery_logs (receipt_id, action, channel, actor_id) VALUES ($1, 'ISSUE', 'DIGITAL', $2)",
        )
        .bind(rid)
        .bind(actor_id)
        .execute(&mut **tx)
        .await?;

        let _ = enqueue_print_job_tx(
            tx,
            outlet_id,
            "CASHIER",
            "RECEIPT",
            json!({
                "receipt_id": rid,
                "receipt_number": receipt_number,
                "order_number": order_number,
                "snapshot": snapshot,
            }),
        )
        .await?;

        (rid, receipt_number)
    };

    // Recipe stock consumption (idempotent)
    let settings = load_outlet_settings_tx(tx, outlet_id).await?;
    let mut inventory_warnings = Vec::new();
    if settings.stock_deduction_trigger == "PAYMENT_SUCCEEDED" {
        let res = consume_recipes_for_order_tx(
            tx,
            order_id,
            outlet_id,
            "PAYMENT_SUCCEEDED",
            &settings.negative_stock_policy,
            actor_id,
        )
        .await?;
        inventory_warnings = res.warnings;
    }

    // Loyalty points earning (idempotent)
    let mut points_earned = 0;
    if let Some(mid) = member_id {
        let net = (subtotal - discount_amount - loyalty_discount_amount).max(Decimal::ZERO);
        points_earned = earn_points_for_order_tx(
            tx,
            outlet_id,
            mid,
            order_id,
            net,
            settings.loyalty_earn_amount_per_point,
            actor_id,
        )
        .await?;
    }

    // Enqueue PAYMENT_SUCCESS & RECEIPT_ISSUED notifications (strictly inside committed tx)
    let cust_notif = sqlx::query(
        r#"
        SELECT c.phone, out.name AS outlet_name
        FROM orders o
        JOIN outlets out ON out.id = o.outlet_id
        LEFT JOIN customers c ON c.id = o.customer_id
        WHERE o.id = $1
        "#,
    )
    .bind(order_id)
    .fetch_optional(&mut **tx)
    .await?;
    if let Some(r) = cust_notif {
        if let Some(phone) = r.get::<Option<String>, _>("phone") {
            let outlet_name: String = r.get("outlet_name");
            let pay_ev_id = format!("PAYMENT_SUCCESS:{payment_id}");
            let _ = enqueue_notification_tx(
                tx,
                outlet_id,
                &pay_ev_id,
                "PAYMENT_SUCCESS",
                &phone,
                json!({
                    "outlet_name": outlet_name,
                    "order_id": order_id,
                    "order_number": order_number,
                    "total_amount": total_amount.to_string(),
                }),
                configured_max_attempts(),
            )
            .await?;

            let rec_ev_id = format!("RECEIPT_ISSUED:{receipt_id}");
            let _ = enqueue_notification_tx(
                tx,
                outlet_id,
                &rec_ev_id,
                "RECEIPT_ISSUED",
                &phone,
                json!({
                    "outlet_name": outlet_name,
                    "order_id": order_id,
                    "order_number": order_number,
                    "receipt_number": receipt_number,
                    "total_amount": total_amount.to_string(),
                }),
                configured_max_attempts(),
            )
            .await?;
        }
    }

    write_outbox(
        &mut **tx,
        outlet_id,
        "PAYMENT_SUCCEEDED",
        "PAYMENT",
        payment_id,
        json!({
            "order_id": order_id,
            "order_number": order_number,
            "receipt_number": receipt_number,
            "amount": total_amount.to_string(),
            "method": method,
            "points_earned": points_earned,
        }),
    )
    .await?;

    write_audit(
        &mut **tx,
        Some(outlet_id),
        actor_id,
        actor_username,
        "payment.verify",
        "PAYMENT",
        Some(&payment_id.to_string()),
        "SUCCESS",
        None,
        Some(json!({
            "order_number": order_number,
            "receipt_number": receipt_number,
            "method": method,
            "provider_mode": provider_mode,
        })),
    )
    .await?;

    Ok(SettlementOutcome {
        receipt_id,
        receipt_number,
        inventory_warnings,
        points_earned,
    })
}

pub fn notify_realtime(hub: &RealtimeHub, event_type: &str, permission: Option<&str>, payload: Value) {
    hub.publish(event_type, permission, payload);
}

pub fn notify_realtime_for_outlet(
    hub: &RealtimeHub,
    outlet_id: Uuid,
    event_type: &str,
    permission: Option<&str>,
    payload: Value,
) {
    hub.publish_for_outlet(outlet_id, event_type, permission, payload);
}
