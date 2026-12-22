use axum::http::{header, HeaderValue, Method};
use pos_backend::{
    config::Config,
    db,
    rate_limit::RateLimiter,
    realtime::{RealtimeHub, SseTicketStore},
    routes,
    services::{
        audit::run_outbox_dispatcher_with_shutdown,
        gowa::{configure_max_attempts, run_notification_worker, GowaClient, IntegrationMetrics},
    },
    AppState,
};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,pos_backend=debug,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env();
    // FINDING-003: Fail-closed validation refuses insecure production configs at startup
    config
        .validate()
        .unwrap_or_else(|e| panic!("Konfigurasi tidak valid: {e}"));

    tracing::info!(
        app_env = %config.app_env,
        dev_seed = config.enable_dev_seed,
        cookie_secure = config.cookie_secure,
        notif_worker = config.notification_worker_enabled,
        "Menghubungkan ke PostgreSQL dan menjalankan migrasi..."
    );

    let pool = db::connect_and_migrate(&config.database_url, config.enable_dev_seed)
        .await
        .expect("Gagal menghubungkan ke PostgreSQL atau menjalankan migrasi");

    let origins: Vec<HeaderValue> = config
        .cors_allowed_origins
        .iter()
        .filter_map(|o| o.parse::<HeaderValue>().ok())
        .collect();

    let cors = CorsLayer::new()
        .allow_origin(origins)
        .allow_credentials(true)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            header::HeaderName::from_static("idempotency-key"),
            header::HeaderName::from_static("x-signature"),
        ]);

    let realtime = RealtimeHub::new();
    let sse_tickets = SseTicketStore::new(30);
    let login_limiter = RateLimiter::new(
        config.login_rate_limit_max,
        config.login_rate_limit_window_secs,
    );
    let admin_limiter = RateLimiter::new(
        config.admin_rate_limit_max,
        config.admin_rate_limit_window_secs,
    );

    // H-05: Publish canonical retry limit from Config for all transactional enqueue callers
    configure_max_attempts(config.gowa_max_attempts);

    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    // Core transactional outbox dispatcher (managed JoinHandle for graceful shutdown — H-06)
    let outbox_pool = pool.clone();
    let outbox_realtime = realtime.clone();
    let outbox_poll_ms = config.outbox_poll_interval_ms;
    let outbox_shutdown_rx = shutdown_rx.clone();
    let outbox_handle = tokio::spawn(async move {
        run_outbox_dispatcher_with_shutdown(
            outbox_pool,
            outbox_realtime,
            outbox_poll_ms,
            outbox_shutdown_rx,
        )
        .await;
    });

    let integration_metrics = Arc::new(IntegrationMetrics::default());

    // Isolated GOWA WhatsApp notification + webhook inbox worker (managed JoinHandle — H-06)
    let notif_handle = if config.notification_worker_enabled {
        let notif_pool = pool.clone();
        let gowa_client = GowaClient::from_config(&config);
        let worker_metrics = integration_metrics.clone();
        let poll_ms = config.notification_poll_interval_ms;
        Some(tokio::spawn(async move {
            run_notification_worker(notif_pool, gowa_client, worker_metrics, poll_ms, shutdown_rx)
                .await;
        }))
    } else {
        None
    };

    let state = AppState {
        pool,
        config: config.clone(),
        realtime,
        sse_tickets,
        login_limiter,
        admin_limiter,
        integration_metrics,
    };

    let app = routes::build_router(state)
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let addr: SocketAddr = config.bind_addr.parse().expect("BIND_ADDR valid");
    tracing::info!("POS Backend berjalan di http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind port");
    let shutdown_tx_sig = shutdown_tx.clone();
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            shutdown_signal().await;
            tracing::info!("Menerima sinyal shutdown (SIGINT/SIGTERM), menghentikan server dan worker...");
            let _ = shutdown_tx_sig.send(true);
        })
        .await
        .expect("server error");

    // Ensure workers are signaled even if serve() exited early
    let _ = shutdown_tx.send(true);

    // H-06: Bounded await on all managed worker JoinHandles
    let drain_timeout = Duration::from_secs(10);
    match tokio::time::timeout(drain_timeout, outbox_handle).await {
        Ok(Ok(())) => tracing::info!("Outbox dispatcher berhenti dengan bersih"),
        Ok(Err(e)) => tracing::error!(error = %e, "Outbox dispatcher panic saat shutdown"),
        Err(_) => tracing::warn!("Timeout menunggu outbox dispatcher berhenti"),
    }
    if let Some(handle) = notif_handle {
        match tokio::time::timeout(drain_timeout, handle).await {
            Ok(Ok(())) => tracing::info!("Notification & inbox worker berhenti dengan bersih"),
            Ok(Err(e)) => tracing::error!(error = %e, "Notification & inbox worker panic saat shutdown"),
            Err(_) => tracing::warn!("Timeout menunggu notification & inbox worker berhenti"),
        }
    }
    tracing::info!("POS Backend shutdown selesai");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut sig) => {
                sig.recv().await;
            }
            Err(e) => {
                tracing::warn!(error = %e, "Gagal memasang handler SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => tracing::info!("Sinyal SIGINT diterima"),
        _ = terminate => tracing::info!("Sinyal SIGTERM diterima"),
    }
}
