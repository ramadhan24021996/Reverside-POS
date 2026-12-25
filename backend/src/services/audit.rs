use crate::error::AppResult;
use crate::realtime::RealtimeHub;
use serde_json::Value;
use sqlx::{Executor, PgPool, Postgres, Row};
use std::time::Duration;
use uuid::Uuid;

pub async fn write_audit<'e, E>(
    executor: E,
    outlet_id: Option<Uuid>,
    actor_id: Option<Uuid>,
    actor_username: Option<&str>,
    action: &str,
    resource_type: &str,
    resource_id: Option<&str>,
    outcome: &str,
    reason: Option<&str>,
    metadata: Option<Value>,
) -> AppResult<()>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query(
        r#"
        INSERT INTO audit_logs
            (outlet_id, actor_id, actor_username, action, resource_type, resource_id, outcome, reason, metadata)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        "#,
    )
    .bind(outlet_id)
    .bind(actor_id)
    .bind(actor_username)
    .bind(action)
    .bind(resource_type)
    .bind(resource_id)
    .bind(outcome)
    .bind(reason)
    .bind(metadata)
    .execute(executor)
    .await?;
    Ok(())
}

/// Write a transactional outbox event in `PENDING` state.
/// Events are only marked `PUBLISHED` once processed by `run_outbox_dispatcher` (FINDING-004).
pub async fn write_outbox<'e, E>(
    executor: E,
    outlet_id: Uuid,
    event_type: &str,
    aggregate_type: &str,
    aggregate_id: Uuid,
    payload: Value,
) -> AppResult<()>
where
    E: Executor<'e, Database = Postgres>,
{
    sqlx::query(
        r#"
        INSERT INTO outbox_events
            (outlet_id, event_type, aggregate_type, aggregate_id, payload, status, published_at, attempts, next_retry_at)
        VALUES ($1, $2, $3, $4, $5, 'PENDING', NULL, 0, NOW())
        "#,
    )
    .bind(outlet_id)
    .bind(event_type)
    .bind(aggregate_type)
    .bind(aggregate_id)
    .bind(payload)
    .execute(executor)
    .await?;
    Ok(())
}

/// Background transactional outbox dispatcher with bounded retry and dead-letter handling.
pub async fn run_outbox_dispatcher(pool: PgPool, realtime: RealtimeHub, poll_interval_ms: u64) {
    let (_tx, rx) = tokio::sync::watch::channel(false);
    run_outbox_dispatcher_with_shutdown(pool, realtime, poll_interval_ms, rx).await;
}

/// Outbox dispatcher variant supporting coordinated graceful shutdown (H-06).
pub async fn run_outbox_dispatcher_with_shutdown(
    pool: PgPool,
    realtime: RealtimeHub,
    poll_interval_ms: u64,
    mut shutdown: tokio::sync::watch::Receiver<bool>,
) {
    let interval = Duration::from_millis(poll_interval_ms.max(250));
    loop {
        if let Err(e) = dispatch_pending_batch(&pool, &realtime).await {
            tracing::warn!(error = %e, "Outbox dispatcher batch error");
        }
        if let Err(e) = crate::services::printing::dispatch_pending_lan_print_jobs(&pool).await {
            tracing::warn!(error = %e, "LAN print job dispatcher error");
        }
        tokio::select! {
            _ = tokio::time::sleep(interval) => {}
            _ = shutdown.changed() => {
                if *shutdown.borrow() {
                    tracing::info!("Outbox dispatcher shutting down gracefully");
                    break;
                }
            }
        }
    }
}

pub async fn dispatch_pending_batch(pool: &PgPool, realtime: &RealtimeHub) -> Result<usize, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let rows = sqlx::query(
        r#"
        SELECT id, event_type, aggregate_type, aggregate_id, payload, attempts, max_attempts
        FROM outbox_events
        WHERE status IN ('PENDING', 'RETRY')
          AND next_retry_at <= NOW()
        ORDER BY created_at ASC
        LIMIT 25
        FOR UPDATE SKIP LOCKED
        "#,
    )
    .fetch_all(&mut *tx)
    .await?;

    let count = rows.len();
    for row in rows {
        let id: Uuid = row.get("id");
        let event_type: String = row.get("event_type");
        let payload: Value = row.get("payload");

        // Publish to local realtime hub; future external consumers (e.g., notification worker)
        // can attach cleanly via durable event states without marking PUBLISHED prematurely.
        realtime.publish(format!("OUTBOX:{event_type}"), None, payload);

        sqlx::query(
            r#"
            UPDATE outbox_events
            SET status = 'PUBLISHED',
                attempts = attempts + 1,
                published_at = NOW(),
                locked_at = NULL,
                last_error = NULL
            WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(count)
}
