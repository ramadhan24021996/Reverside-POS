use axum::{
    extract::{ConnectInfo, Request},
    http::{header, HeaderValue, Method},
    middleware::Next,
    response::Response,
};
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

    let migrate_only = std::env::args().any(|a| a == "--migrate-only");
    if migrate_only {
        let mig_url = config
            .migration_database_url
            .as_deref()
            .unwrap_or(&config.database_url);
        tracing::info!("Menjalankan migrasi database (--migrate-only)...");
        db::run_migrations(mig_url)
            .await
            .expect("Gagal menjalankan migrasi database");
        tracing::info!("Migrasi database selesai.");
        return;
    }

    tracing::info!(
        app_env = %config.app_env,
        dev_seed = config.enable_dev_seed,
        cookie_secure = config.cookie_secure,
        notif_worker = config.notification_worker_enabled,
        run_migrations = config.run_migrations_on_startup,
        "Menghubungkan ke PostgreSQL..."
    );

    if config.run_migrations_on_startup {
        let mig_url = config
            .migration_database_url
            .as_deref()
            .unwrap_or(&config.database_url);
        db::run_migrations(mig_url)
            .await
            .expect("Gagal menjalankan migrasi PostgreSQL");
    }

    let pool = db::connect_pool(&config.database_url)
        .await
        .expect("Gagal menghubungkan ke PostgreSQL");

    if config.enable_dev_seed {
        db::seed_dev_data(&pool)
            .await
            .expect("Gagal melakukan dev seed demo data");
        db::seed_dev_users(&pool)
            .await
            .expect("Gagal melakukan dev seed users");
    }

    if let Ok(default_outlet) = uuid::Uuid::parse_str(pos_backend::auth::DEFAULT_OUTLET_ID) {
        match pos_backend::services::printing::sync_dconf_to_db(
            &pool,
            &config.printer_dconf_path,
            default_outlet,
        )
        .await
        {
            Ok(n) if n > 0 => tracing::info!(count = n, path = %config.printer_dconf_path, "Sinkronisasi printer dari d.conf selesai"),
            Ok(_) => {}
            Err(e) => tracing::warn!(path = %config.printer_dconf_path, error = %e, "Lewati sinkronisasi d.conf"),
        }
    }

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
    let payment_write_limiter = RateLimiter::new(
        config.payment_write_rate_limit_max,
        config.payment_write_rate_limit_window_secs,
    );
    let payment_read_limiter = RateLimiter::new(
        config.payment_read_rate_limit_max,
        config.payment_read_rate_limit_window_secs,
    );
    let sse_ticket_limiter = RateLimiter::new(
        config.sse_ticket_rate_limit_max,
        config.sse_ticket_rate_limit_window_secs,
    );
    let webhook_limiter = RateLimiter::new(
        config.webhook_rate_limit_max,
        config.webhook_rate_limit_window_secs,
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

    // P9: Separate LAN print dispatcher so offline printers never slow down SSE/outbox events
    let print_pool = pool.clone();
    let print_interval = Duration::from_millis(config.outbox_poll_interval_ms.max(250));
    let mut print_shutdown_rx = shutdown_rx.clone();
    let print_handle = tokio::spawn(async move {
        loop {
            if let Err(e) = pos_backend::services::printing::dispatch_pending_lan_print_jobs(&print_pool).await {
                tracing::warn!(error = %e, "LAN print job dispatcher error");
            }
            tokio::select! {
                _ = tokio::time::sleep(print_interval) => {}
                _ = print_shutdown_rx.changed() => {
                    if *print_shutdown_rx.borrow() {
                        tracing::info!("LAN print dispatcher shutting down gracefully");
                        break;
                    }
                }
            }
        }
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
        payment_write_limiter,
        payment_read_limiter,
        sse_ticket_limiter,
        webhook_limiter,
        integration_metrics,
    };

    let app = routes::build_router(state)
        .layer(axum::middleware::from_fn(set_client_ip))
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let addr: SocketAddr = config.bind_addr.parse().expect("BIND_ADDR valid");
    tracing::info!("POS Backend berjalan di http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind port");
    let shutdown_tx_sig = shutdown_tx.clone();
    axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>())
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
    match tokio::time::timeout(drain_timeout, print_handle).await {
        Ok(Ok(())) => tracing::info!("LAN print dispatcher berhenti dengan bersih"),
        Ok(Err(e)) => tracing::error!(error = %e, "LAN print dispatcher panic saat shutdown"),
        Err(_) => tracing::warn!("Timeout menunggu LAN print dispatcher berhenti"),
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

async fn set_client_ip(
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    mut req: Request,
    next: Next,
) -> Response {
    req.headers_mut().remove("x-forwarded-for");
    if let Ok(ip) = HeaderValue::from_str(&peer.ip().to_string()) {
        req.headers_mut().insert("x-real-ip", ip);
    }
    next.run(req).await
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
