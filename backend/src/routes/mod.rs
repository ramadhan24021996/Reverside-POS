pub mod audit;
pub mod auth;
pub mod catalog;
pub mod customers;
pub mod email;
pub mod integrations;
pub mod inventory;
pub mod orders;
pub mod payments;
pub mod preparation;
pub mod printers;
pub mod receipts;
pub mod reports;
pub mod shifts;
pub mod tables;
pub mod users;
pub mod ws;

use crate::AppState;
use axum::{extract::State, http::StatusCode, routing::get, Json, Router};
use serde_json::{json, Value};

pub fn build_router(state: AppState) -> Router {
    let api = Router::new()
        .nest("/auth", auth::router())
        .merge(users::router())
        .merge(customers::router())
        .merge(tables::router())
        .merge(catalog::router())
        .merge(orders::router())
        .merge(preparation::router())
        .merge(payments::router())
        .merge(shifts::router())
        .merge(receipts::router())
        .merge(email::router())
        .merge(inventory::router())
        .merge(reports::router())
        .merge(audit::router())
        .merge(integrations::router())
        .merge(printers::router())
        .merge(ws::router());

    Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
        .nest("/api/v1", api)
        .with_state(state)
}

async fn health() -> Json<Value> {
    let minimum_client_version = std::env::var("MINIMUM_CLIENT_VERSION")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "1.0.0".to_string());
    Json(json!({
        "status": "ok",
        "service": "pos-backend",
        "version": env!("CARGO_PKG_VERSION"),
        "api_version": "v1",
        "minimum_client_version": minimum_client_version,
    }))
}

async fn ready(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    match sqlx::query_scalar::<_, i32>("SELECT 1").fetch_one(&state.pool).await {
        Ok(_) => (StatusCode::OK, Json(json!({ "status": "ready", "database": "connected" }))),
        Err(e) => {
            tracing::error!(error = %e, "Readiness DB check failed");
            (StatusCode::SERVICE_UNAVAILABLE, Json(json!({ "status": "not_ready" })))
        }
    }
}
