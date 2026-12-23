pub mod auth;
pub mod config;
pub mod db;
pub mod error;
pub mod models;
pub mod rate_limit;
pub mod realtime;
pub mod routes;
pub mod services;

use config::Config;
use rate_limit::RateLimiter;
use realtime::{RealtimeHub, SseTicketStore};
use services::gowa::IntegrationMetrics;
use sqlx::PgPool;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Config,
    pub realtime: RealtimeHub,
    pub sse_tickets: SseTicketStore,
    pub login_limiter: RateLimiter,
    pub admin_limiter: RateLimiter,
    pub payment_write_limiter: RateLimiter,
    pub payment_read_limiter: RateLimiter,
    pub sse_ticket_limiter: RateLimiter,
    pub webhook_limiter: RateLimiter,
    pub integration_metrics: Arc<IntegrationMetrics>,
}
