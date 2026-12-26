use std::env;

pub const DEFAULT_DEV_DB_PASSWORD: &str = "change_me_dev_password_only";
pub const DEFAULT_DEV_WEBHOOK_SECRET: &str = "dev_sandbox_webhook_secret_change_in_prod";
pub const DEFAULT_GOWA_MAX_ATTEMPTS: i32 = 5;
pub const MIN_GOWA_MAX_ATTEMPTS: i32 = 1;
pub const MAX_GOWA_MAX_ATTEMPTS: i32 = 20;

pub fn clamp_gowa_max_attempts(val: i32) -> i32 {
    val.clamp(MIN_GOWA_MAX_ATTEMPTS, MAX_GOWA_MAX_ATTEMPTS)
}

#[derive(Clone, Debug)]
pub struct Config {
    pub app_env: String,
    pub database_url: String,
    pub migration_database_url: Option<String>,
    pub run_migrations_on_startup: bool,
    pub bind_addr: String,
    pub session_ttl_hours: i64,
    pub payment_webhook_secret: String,
    pub cors_allowed_origins: Vec<String>,
    pub enable_dev_seed: bool,
    pub cookie_secure: bool,
    pub allow_legacy_sse_query_token: bool,
    pub login_rate_limit_max: usize,
    pub login_rate_limit_window_secs: u64,
    pub admin_rate_limit_max: usize,
    pub admin_rate_limit_window_secs: u64,
    pub payment_write_rate_limit_max: usize,
    pub payment_write_rate_limit_window_secs: u64,
    pub payment_read_rate_limit_max: usize,
    pub payment_read_rate_limit_window_secs: u64,
    pub sse_ticket_rate_limit_max: usize,
    pub sse_ticket_rate_limit_window_secs: u64,
    pub webhook_rate_limit_max: usize,
    pub webhook_rate_limit_window_secs: u64,
    pub outbox_poll_interval_ms: u64,
    pub gowa_base_url: String,
    pub gowa_basic_auth: String,
    pub gowa_webhook_secret: String,
    pub gowa_webhook_tolerance_secs: i64,
    pub gowa_timeout_secs: u64,
    pub gowa_max_attempts: i32,
    pub notification_poll_interval_ms: u64,
    pub notification_worker_enabled: bool,
    pub payment_provider: String,
    pub payment_env: String,
    pub midtrans_sandbox_server_key: String,
    pub midtrans_sandbox_client_key: String,
    pub midtrans_production_server_key: String,
    pub midtrans_production_client_key: String,
    pub midtrans_api_base_url: Option<String>,
    pub midtrans_http_timeout_secs: u64,
    pub midtrans_payment_expiry_mins: i64,
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_tls_mode: String,
    pub smtp_username: String,
    pub smtp_password: String,
    pub smtp_from_email: String,
    pub smtp_from_name: String,
    pub printer_dconf_path: String,
}

impl Config {
    pub fn is_production(&self) -> bool {
        matches!(self.app_env.to_lowercase().as_str(), "production" | "prod")
    }

    pub fn is_gowa_active(&self) -> bool {
        !self.gowa_base_url.trim().is_empty() || self.notification_worker_enabled
    }

    /// Fail-closed validation: refuses to boot production with dev/weak secrets or dev seed enabled.
    pub fn validate(&self) -> Result<(), String> {
        // Phase 3 Midtrans / PaymentProvider fail-closed validation (applies in BOTH sandbox & production when midtrans is selected)
        let provider = self.payment_provider.trim().to_lowercase();
        if !matches!(provider.as_str(), "sandbox" | "midtrans") {
            return Err(format!(
                "PAYMENT FAIL-CLOSED: PAYMENT_PROVIDER '{}' tidak dikenal (gunakan 'sandbox' atau 'midtrans')",
                self.payment_provider
            ));
        }
        let penv = self.payment_env.trim().to_lowercase();
        if !matches!(penv.as_str(), "sandbox" | "production") {
            return Err(format!(
                "PAYMENT FAIL-CLOSED: PAYMENT_ENV '{}' tidak dikenal (wajib 'sandbox' atau 'production')",
                self.payment_env
            ));
        }
        if provider == "midtrans" {
            if penv == "production" {
                if !self.is_production() {
                    return Err(
                        "PAYMENT FAIL-CLOSED: PAYMENT_ENV=production hanya diizinkan saat APP_ENV=production"
                            .to_string(),
                    );
                }
                let prod_key = self.midtrans_production_server_key.trim();
                if prod_key.len() < 16 || is_weak_secret(prod_key) || prod_key.starts_with("SB-") {
                    return Err(
                        "PRODUCTION FAIL-CLOSED: MIDTRANS_PRODUCTION_SERVER_KEY wajib diisi credential Midtrans Production yang valid (bukan sandbox/placeholder)"
                            .to_string(),
                    );
                }
            } else {
                let sbx_key = self.midtrans_sandbox_server_key.trim();
                if sbx_key.len() < 12 || is_weak_secret(sbx_key) {
                    return Err(
                        "SANDBOX FAIL-CLOSED: MIDTRANS_SANDBOX_SERVER_KEY wajib diisi saat PAYMENT_PROVIDER=midtrans & PAYMENT_ENV=sandbox"
                            .to_string(),
                    );
                }
            }
        }

        if !self.is_production() {
            return Ok(());
        }
        if self.enable_dev_seed {
            return Err(
                "PRODUCTION FAIL-CLOSED: ENABLE_DEV_SEED harus 'false' pada APP_ENV=production"
                    .to_string(),
            );
        }
        if self.database_url.trim().is_empty()
            || self.database_url.contains(DEFAULT_DEV_DB_PASSWORD)
        {
            return Err(
                "PRODUCTION FAIL-CLOSED: DATABASE_URL wajib diisi dan tidak boleh memakai password default development"
                    .to_string(),
            );
        }
        if self.payment_webhook_secret.trim().len() < 24
            || self.payment_webhook_secret == DEFAULT_DEV_WEBHOOK_SECRET
        {
            return Err(
                "PRODUCTION FAIL-CLOSED: PAYMENT_WEBHOOK_SECRET wajib diisi minimal 24 karakter dan bukan secret default development"
                    .to_string(),
            );
        }
        if self.allow_legacy_sse_query_token {
            return Err(
                "PRODUCTION FAIL-CLOSED: ALLOW_LEGACY_SSE_QUERY_TOKEN harus 'false' pada production"
                    .to_string(),
            );
        }
        // M-01 / H-05: When GOWA integration is active in production, fail closed on missing/weak config & secrets.
        if self.is_gowa_active() {
            if !(MIN_GOWA_MAX_ATTEMPTS..=MAX_GOWA_MAX_ATTEMPTS).contains(&self.gowa_max_attempts) {
                return Err(format!(
                    "PRODUCTION FAIL-CLOSED: GOWA_MAX_ATTEMPTS harus di antara {MIN_GOWA_MAX_ATTEMPTS} dan {MAX_GOWA_MAX_ATTEMPTS}"
                ));
            }
            if self.gowa_base_url.trim().is_empty() {
                return Err(
                    "PRODUCTION FAIL-CLOSED: GOWA_BASE_URL wajib diisi saat integrasi GOWA aktif di production"
                        .to_string(),
                );
            }
            let wh_secret = self.gowa_webhook_secret.trim();
            if wh_secret.len() < 24 || is_weak_secret(wh_secret) {
                return Err(
                    "PRODUCTION FAIL-CLOSED: GOWA_WEBHOOK_SECRET wajib diisi minimal 24 karakter kuat saat integrasi GOWA aktif di production"
                        .to_string(),
                );
            }
            let basic = self.gowa_basic_auth.trim();
            let Some((user, pass)) = basic.split_once(':') else {
                return Err(
                    "PRODUCTION FAIL-CLOSED: GOWA_BASIC_AUTH wajib berformat 'user:password' saat integrasi GOWA aktif di production"
                        .to_string(),
                );
            };
            if user.trim().is_empty() || pass.trim().len() < 12 || is_weak_secret(pass.trim()) {
                return Err(
                    "PRODUCTION FAIL-CLOSED: GOWA_BASIC_AUTH memiliki username kosong atau password lemah (<12 karakter/placeholder)"
                        .to_string(),
                );
            }
        }
        Ok(())
    }

    pub fn from_env() -> Self {
        let _ = dotenvy::dotenv();
        let app_env = env::var("APP_ENV").unwrap_or_else(|_| "development".to_string());
        let is_prod = matches!(app_env.to_lowercase().as_str(), "production" | "prod");

        let database_url = env::var("DATABASE_URL").unwrap_or_else(|_| {
            if is_prod {
                String::new()
            } else {
                format!("postgres://pos_user:{DEFAULT_DEV_DB_PASSWORD}@localhost:5432/pos_cafe_resto")
            }
        });
        let migration_database_url = env::var("MIGRATION_DATABASE_URL")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let run_migrations_on_startup = env::var("RUN_MIGRATIONS_ON_STARTUP")
            .map(|v| matches!(v.to_lowercase().as_str(), "true" | "1" | "yes"))
            .unwrap_or(true);
        let bind_addr = env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string());
        let session_ttl_hours = env::var("SESSION_TTL_HOURS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(12);
        let payment_webhook_secret = env::var("PAYMENT_WEBHOOK_SECRET").unwrap_or_else(|_| {
            if is_prod {
                String::new()
            } else {
                DEFAULT_DEV_WEBHOOK_SECRET.to_string()
            }
        });
        let cors_allowed_origins = env::var("CORS_ALLOWED_ORIGINS")
            .unwrap_or_else(|_| "http://localhost:3000,http://127.0.0.1:3000".to_string())
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let enable_dev_seed = env::var("ENABLE_DEV_SEED")
            .map(|v| matches!(v.to_lowercase().as_str(), "true" | "1" | "yes"))
            .unwrap_or(!is_prod);
        let cookie_secure = env::var("COOKIE_SECURE")
            .map(|v| matches!(v.to_lowercase().as_str(), "true" | "1" | "yes"))
            .unwrap_or(is_prod);
        let allow_legacy_sse_query_token = env::var("ALLOW_LEGACY_SSE_QUERY_TOKEN")
            .map(|v| matches!(v.to_lowercase().as_str(), "true" | "1" | "yes"))
            .unwrap_or(false);
        let login_rate_limit_max = env::var("LOGIN_RATE_LIMIT_MAX")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(10);
        let login_rate_limit_window_secs = env::var("LOGIN_RATE_LIMIT_WINDOW_SECS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(60);
        let admin_rate_limit_max = env::var("ADMIN_RATE_LIMIT_MAX")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(30);
        let admin_rate_limit_window_secs = env::var("ADMIN_RATE_LIMIT_WINDOW_SECS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(60);
        let payment_write_rate_limit_max = env::var("PAYMENT_WRITE_RATE_LIMIT_MAX")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(30);
        let payment_write_rate_limit_window_secs = env::var("PAYMENT_WRITE_RATE_LIMIT_WINDOW_SECS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(60);
        let payment_read_rate_limit_max = env::var("PAYMENT_READ_RATE_LIMIT_MAX")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(120);
        let payment_read_rate_limit_window_secs = env::var("PAYMENT_READ_RATE_LIMIT_WINDOW_SECS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(60);
        let sse_ticket_rate_limit_max = env::var("SSE_TICKET_RATE_LIMIT_MAX")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(20);
        let sse_ticket_rate_limit_window_secs = env::var("SSE_TICKET_RATE_LIMIT_WINDOW_SECS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(60);
        let webhook_rate_limit_max = env::var("WEBHOOK_RATE_LIMIT_MAX")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(120);
        let webhook_rate_limit_window_secs = env::var("WEBHOOK_RATE_LIMIT_WINDOW_SECS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(60);
        let outbox_poll_interval_ms = env::var("OUTBOX_POLL_INTERVAL_MS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1000);
        let gowa_base_url = env::var("GOWA_BASE_URL").unwrap_or_default().trim_end_matches('/').to_string();
        let gowa_basic_auth = env::var("GOWA_BASIC_AUTH").unwrap_or_default();
        let gowa_webhook_secret = env::var("GOWA_WEBHOOK_SECRET").unwrap_or_default();
        let gowa_webhook_tolerance_secs = env::var("GOWA_WEBHOOK_TOLERANCE_SECS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(300);
        let gowa_timeout_secs = env::var("GOWA_TIMEOUT_SECS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(10);
        let gowa_max_attempts = env::var("GOWA_MAX_ATTEMPTS")
            .ok()
            .and_then(|v| v.parse::<i32>().ok())
            .map(clamp_gowa_max_attempts)
            .unwrap_or(DEFAULT_GOWA_MAX_ATTEMPTS);
        let notification_poll_interval_ms = env::var("NOTIFICATION_POLL_INTERVAL_MS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(2000);
        let notification_worker_enabled = env::var("NOTIFICATION_WORKER_ENABLED")
            .map(|v| matches!(v.to_lowercase().as_str(), "true" | "1" | "yes"))
            .unwrap_or(true);
        let payment_provider = env::var("PAYMENT_PROVIDER")
            .unwrap_or_else(|_| "sandbox".to_string())
            .trim()
            .to_lowercase();
        let payment_env = env::var("PAYMENT_ENV")
            .unwrap_or_else(|_| "sandbox".to_string())
            .trim()
            .to_lowercase();
        let midtrans_sandbox_server_key =
            env::var("MIDTRANS_SANDBOX_SERVER_KEY").unwrap_or_default();
        let midtrans_sandbox_client_key =
            env::var("MIDTRANS_SANDBOX_CLIENT_KEY").unwrap_or_default();
        let midtrans_production_server_key =
            env::var("MIDTRANS_PRODUCTION_SERVER_KEY").unwrap_or_default();
        let midtrans_production_client_key =
            env::var("MIDTRANS_PRODUCTION_CLIENT_KEY").unwrap_or_default();
        let midtrans_api_base_url = env::var("MIDTRANS_API_BASE_URL")
            .ok()
            .map(|s| s.trim().trim_end_matches('/').to_string())
            .filter(|s| !s.is_empty());
        let midtrans_http_timeout_secs = env::var("MIDTRANS_HTTP_TIMEOUT_SECONDS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .map(|v| v.clamp(2, 60))
            .unwrap_or(15);
        let midtrans_payment_expiry_mins = env::var("MIDTRANS_PAYMENT_EXPIRY_MINUTES")
            .ok()
            .and_then(|v| v.parse::<i64>().ok())
            .map(|v| v.clamp(1, 1440))
            .unwrap_or(15);
        let smtp_host = env::var("SMTP_HOST").unwrap_or_default().trim().to_string();
        let smtp_port = env::var("SMTP_PORT")
            .ok()
            .and_then(|v| v.parse::<u16>().ok())
            .filter(|&p| p >= 1)
            .unwrap_or(587);
        let smtp_tls_mode = env::var("SMTP_TLS_MODE")
            .unwrap_or_else(|_| "STARTTLS".to_string())
            .trim()
            .to_uppercase();
        let smtp_username = env::var("SMTP_USERNAME").unwrap_or_default().trim().to_string();
        let smtp_password = env::var("SMTP_PASSWORD").unwrap_or_default();
        let smtp_from_email = env::var("SMTP_FROM_EMAIL").unwrap_or_default().trim().to_string();
        let smtp_from_name = env::var("SMTP_FROM_NAME")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Reverside POS".to_string());
        let printer_dconf_path = env::var("PRINTER_DCONF_PATH")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "/app/config/d.conf".to_string());

        Self {
            app_env,
            database_url,
            migration_database_url,
            run_migrations_on_startup,
            bind_addr,
            session_ttl_hours,
            payment_webhook_secret,
            cors_allowed_origins,
            enable_dev_seed,
            cookie_secure,
            allow_legacy_sse_query_token,
            login_rate_limit_max,
            login_rate_limit_window_secs,
            admin_rate_limit_max,
            admin_rate_limit_window_secs,
            payment_write_rate_limit_max,
            payment_write_rate_limit_window_secs,
            payment_read_rate_limit_max,
            payment_read_rate_limit_window_secs,
            sse_ticket_rate_limit_max,
            sse_ticket_rate_limit_window_secs,
            webhook_rate_limit_max,
            webhook_rate_limit_window_secs,
            outbox_poll_interval_ms,
            gowa_base_url,
            gowa_basic_auth,
            gowa_webhook_secret,
            gowa_webhook_tolerance_secs,
            gowa_timeout_secs,
            gowa_max_attempts,
            notification_poll_interval_ms,
            notification_worker_enabled,
            payment_provider,
            payment_env,
            midtrans_sandbox_server_key,
            midtrans_sandbox_client_key,
            midtrans_production_server_key,
            midtrans_production_client_key,
            midtrans_api_base_url,
            midtrans_http_timeout_secs,
            midtrans_payment_expiry_mins,
            smtp_host,
            smtp_port,
            smtp_tls_mode,
            smtp_username,
            smtp_password,
            smtp_from_email,
            smtp_from_name,
            printer_dconf_path,
        }
    }
}

fn is_weak_secret(val: &str) -> bool {
    let lower = val.trim().to_lowercase();
    if lower.is_empty() {
        return true;
    }
    const WEAK_MARKERS: [&str; 9] = [
        "change_me",
        "dev_sandbox",
        "replace_with",
        "your_secret",
        "strong_pass",
        "placeholder",
        "example",
        "password123",
        "changeme",
    ];
    if WEAK_MARKERS.iter().any(|m| lower.contains(m)) {
        return true;
    }
    matches!(lower.as_str(), "secret" | "password" | "admin" | "123456" | "default" | "test")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prod_base() -> Config {
        Config {
            app_env: "production".to_string(),
            database_url: "postgres://pos_user:StrongUniqueProdPass_9988@db:5432/pos".to_string(),
            migration_database_url: None,
            run_migrations_on_startup: false,
            bind_addr: "0.0.0.0:8080".to_string(),
            session_ttl_hours: 8,
            payment_webhook_secret: "a_very_strong_random_secret_at_least_32_chars".to_string(),
            cors_allowed_origins: vec!["https://pos.example.com".to_string()],
            enable_dev_seed: false,
            cookie_secure: true,
            allow_legacy_sse_query_token: false,
            login_rate_limit_max: 10,
            login_rate_limit_window_secs: 60,
            admin_rate_limit_max: 30,
            admin_rate_limit_window_secs: 60,
            payment_write_rate_limit_max: 30,
            payment_write_rate_limit_window_secs: 60,
            payment_read_rate_limit_max: 120,
            payment_read_rate_limit_window_secs: 60,
            sse_ticket_rate_limit_max: 20,
            sse_ticket_rate_limit_window_secs: 60,
            webhook_rate_limit_max: 120,
            webhook_rate_limit_window_secs: 60,
            outbox_poll_interval_ms: 1000,
            gowa_base_url: String::new(),
            gowa_basic_auth: String::new(),
            gowa_webhook_secret: String::new(),
            gowa_webhook_tolerance_secs: 300,
            gowa_timeout_secs: 10,
            gowa_max_attempts: 5,
            notification_poll_interval_ms: 2000,
            notification_worker_enabled: false,
            payment_provider: "sandbox".to_string(),
            payment_env: "sandbox".to_string(),
            midtrans_sandbox_server_key: String::new(),
            midtrans_sandbox_client_key: String::new(),
            midtrans_production_server_key: String::new(),
            midtrans_production_client_key: String::new(),
            midtrans_api_base_url: None,
            midtrans_http_timeout_secs: 15,
            midtrans_payment_expiry_mins: 15,
            smtp_host: String::new(),
            smtp_port: 587,
            smtp_tls_mode: "STARTTLS".to_string(),
            smtp_username: String::new(),
            smtp_password: String::new(),
            smtp_from_email: String::new(),
            smtp_from_name: "Reverside POS".to_string(),
            printer_dconf_path: "/app/config/d.conf".to_string(),
        }
    }

    #[test]
    fn test_prod_valid_config_passes() {
        assert!(prod_base().validate().is_ok());
    }

    #[test]
    fn test_prod_rejects_dev_seed() {
        let mut c = prod_base();
        c.enable_dev_seed = true;
        assert!(c.validate().is_err());
    }

    #[test]
    fn test_prod_rejects_dev_webhook_secret() {
        let mut c = prod_base();
        c.payment_webhook_secret = DEFAULT_DEV_WEBHOOK_SECRET.to_string();
        assert!(c.validate().is_err());
    }

    #[test]
    fn test_prod_rejects_dev_db_password() {
        let mut c = prod_base();
        c.database_url = format!("postgres://pos_user:{DEFAULT_DEV_DB_PASSWORD}@db:5432/pos");
        assert!(c.validate().is_err());
    }

    fn prod_gowa_base() -> Config {
        let mut c = prod_base();
        c.gowa_base_url = "http://pos-gowa-sandbox:3000".to_string();
        c.gowa_basic_auth = "pos_gw_prod:K9x!mP2qR7vL4nW8zT".to_string();
        c.gowa_webhook_secret = "f4a8c1e9b7d26035a1c4e8f29b6d3c7a".to_string();
        c.notification_worker_enabled = true;
        c
    }

    #[test]
    fn test_prod_gowa_valid_passes() {
        assert!(prod_gowa_base().validate().is_ok());
    }

    #[test]
    fn test_prod_gowa_worker_enabled_requires_base_url() {
        let mut c = prod_gowa_base();
        c.gowa_base_url = String::new();
        assert!(c.validate().is_err());
    }

    #[test]
    fn test_prod_gowa_rejects_empty_webhook_secret() {
        let mut c = prod_gowa_base();
        c.gowa_webhook_secret = String::new();
        assert!(c.validate().is_err());
    }

    #[test]
    fn test_prod_gowa_rejects_short_or_weak_webhook_secret() {
        let mut c = prod_gowa_base();
        c.gowa_webhook_secret = "short_secret".to_string();
        assert!(c.validate().is_err());

        c.gowa_webhook_secret = "dev_sandbox_webhook_secret_very_long_123".to_string();
        assert!(c.validate().is_err());
    }

    #[test]
    fn test_prod_gowa_rejects_empty_or_malformed_basic_auth() {
        let mut c = prod_gowa_base();
        c.gowa_basic_auth = String::new();
        assert!(c.validate().is_err());

        c.gowa_basic_auth = "no_colon_here".to_string();
        assert!(c.validate().is_err());

        c.gowa_basic_auth = ":ValidStrongPass123!".to_string();
        assert!(c.validate().is_err());
    }

    #[test]
    fn test_prod_gowa_rejects_weak_basic_auth_password() {
        let mut c = prod_gowa_base();
        c.gowa_basic_auth = "gowa:short".to_string();
        assert!(c.validate().is_err());

        c.gowa_basic_auth = "gowa:change_me_strong_pass_123".to_string();
        assert!(c.validate().is_err());
    }

    #[test]
    fn test_dev_mode_allows_sandbox_gowa_config() {
        let mut c = prod_gowa_base();
        c.app_env = "development".to_string();
        c.gowa_webhook_secret = String::new();
        c.gowa_basic_auth = String::new();
        assert!(c.validate().is_ok());
    }

    #[test]
    fn test_gowa_max_attempts_bounds_and_validation() {
        assert_eq!(DEFAULT_GOWA_MAX_ATTEMPTS, 5);
        assert_eq!(clamp_gowa_max_attempts(0), MIN_GOWA_MAX_ATTEMPTS);
        assert_eq!(clamp_gowa_max_attempts(-3), MIN_GOWA_MAX_ATTEMPTS);
        assert_eq!(clamp_gowa_max_attempts(7), 7);
        assert_eq!(clamp_gowa_max_attempts(99), MAX_GOWA_MAX_ATTEMPTS);

        let mut c = prod_gowa_base();
        c.gowa_max_attempts = 0;
        assert!(c.validate().is_err());
        c.gowa_max_attempts = 21;
        assert!(c.validate().is_err());
        c.gowa_max_attempts = 5;
        assert!(c.validate().is_ok());
    }

    #[test]
    fn test_midtrans_config_fail_closed() {
        let mut c = prod_base();
        c.payment_provider = "unknown".to_string();
        assert!(c.validate().is_err());

        c.payment_provider = "midtrans".to_string();
        c.payment_env = String::new();
        assert!(c.validate().is_err());

        // Sandbox midtrans requires sandbox key
        c.payment_env = "sandbox".to_string();
        c.midtrans_sandbox_server_key = String::new();
        assert!(c.validate().is_err());

        c.midtrans_sandbox_server_key = "SB-Mid-server-ValidSandboxKey_12345".to_string();
        assert!(c.validate().is_ok());

        // Production midtrans requires APP_ENV=production and non-SB key
        c.payment_env = "production".to_string();
        c.midtrans_production_server_key = "SB-Mid-server-WrongEnvKey_12345".to_string();
        assert!(c.validate().is_err());

        c.midtrans_production_server_key = "Mid-server-RealProdKey_1234567890".to_string();
        assert!(c.validate().is_ok());

        // Cannot run PAYMENT_ENV=production when APP_ENV=development
        c.app_env = "development".to_string();
        assert!(c.validate().is_err());
    }
}
