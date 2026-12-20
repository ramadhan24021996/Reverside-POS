use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub bind_addr: String,
    pub session_ttl_hours: i64,
    pub payment_webhook_secret: String,
    pub cors_allowed_origins: Vec<String>,
    pub enable_dev_seed: bool,
}

impl Config {
    pub fn from_env() -> Self {
        let _ = dotenvy::dotenv();
        let database_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgres://pos_user:change_me_dev_password_only@localhost:5432/pos_cafe_resto".to_string());
        let bind_addr = env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string());
        let session_ttl_hours = env::var("SESSION_TTL_HOURS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(12);
        let payment_webhook_secret = env::var("PAYMENT_WEBHOOK_SECRET")
            .unwrap_or_else(|_| "dev_sandbox_webhook_secret_change_in_prod".to_string());
        let cors_allowed_origins = env::var("CORS_ALLOWED_ORIGINS")
            .unwrap_or_else(|_| "http://localhost:3000,http://127.0.0.1:3000".to_string())
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let enable_dev_seed = env::var("ENABLE_DEV_SEED")
            .map(|v| matches!(v.to_lowercase().as_str(), "true" | "1" | "yes"))
            .unwrap_or(true);

        Self {
            database_url,
            bind_addr,
            session_ttl_hours,
            payment_webhook_secret,
            cors_allowed_origins,
            enable_dev_seed,
        }
    }
}
