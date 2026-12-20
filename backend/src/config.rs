use std::env;

pub const DEFAULT_DEV_DB_PASSWORD: &str = "change_me_dev_password_only";
pub const DEFAULT_DEV_WEBHOOK_SECRET: &str = "dev_sandbox_webhook_secret_change_in_prod";

#[derive(Clone, Debug)]
pub struct Config {
    pub app_env: String,
    pub database_url: String,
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
    pub outbox_poll_interval_ms: u64,
    pub gowa_base_url: String,
    pub gowa_basic_auth: String,
    pub gowa_webhook_secret: String,
    pub gowa_webhook_tolerance_secs: i64,
    pub gowa_timeout_secs: u64,
    pub gowa_max_attempts: i32,
    pub notification_poll_interval_ms: u64,
    pub notification_worker_enabled: bool,
}

impl Config {
    pub fn is_production(&self) -> bool {
        matches!(self.app_env.to_lowercase().as_str(), "production" | "prod")
    }

    /// Fail-closed validation: refuses to boot production with dev secrets or dev seed enabled.
    pub fn validate(&self) -> Result<(), String> {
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
            .and_then(|v| v.parse().ok())
            .unwrap_or(5);
        let notification_poll_interval_ms = env::var("NOTIFICATION_POLL_INTERVAL_MS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(2000);
        let notification_worker_enabled = env::var("NOTIFICATION_WORKER_ENABLED")
            .map(|v| matches!(v.to_lowercase().as_str(), "true" | "1" | "yes"))
            .unwrap_or(true);

        Self {
            app_env,
            database_url,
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
            outbox_poll_interval_ms,
            gowa_base_url,
            gowa_basic_auth,
            gowa_webhook_secret,
            gowa_webhook_tolerance_secs,
            gowa_timeout_secs,
            gowa_max_attempts,
            notification_poll_interval_ms,
            notification_worker_enabled,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prod_base() -> Config {
        Config {
            app_env: "production".to_string(),
            database_url: "postgres://pos_user:StrongUniqueProdPass_9988@db:5432/pos".to_string(),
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
            outbox_poll_interval_ms: 1000,
            gowa_base_url: String::new(),
            gowa_basic_auth: String::new(),
            gowa_webhook_secret: String::new(),
            gowa_webhook_tolerance_secs: 300,
            gowa_timeout_secs: 10,
            gowa_max_attempts: 5,
            notification_poll_interval_ms: 2000,
            notification_worker_enabled: false,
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
}
