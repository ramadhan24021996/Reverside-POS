use crate::error::AppResult;
use serde_json::Value;
use sqlx::{Executor, Postgres};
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
        INSERT INTO outbox_events (outlet_id, event_type, aggregate_type, aggregate_id, payload, status, published_at)
        VALUES ($1, $2, $3, $4, $5, 'PUBLISHED', NOW())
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
