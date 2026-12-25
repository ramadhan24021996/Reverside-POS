use crate::config::Config;
use crate::error::{AppError, AppResult};
use lettre::message::{header::ContentType, Mailbox};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{Address, AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use serde_json::Value;
use sqlx::{PgPool, Row};
use std::time::Duration;
use uuid::Uuid;

pub const SMTP_TIMEOUT_SECS: u64 = 10;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SmtpTlsMode {
    StartTls,
    Tls,
    None,
}

impl SmtpTlsMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::StartTls => "STARTTLS",
            Self::Tls => "TLS",
            Self::None => "NONE",
        }
    }
}

pub fn parse_tls_mode(raw: &str) -> Result<SmtpTlsMode, String> {
    match raw.trim().to_uppercase().as_str() {
        "STARTTLS" | "" => Ok(SmtpTlsMode::StartTls),
        "TLS" | "SSL" | "SMTPS" => Ok(SmtpTlsMode::Tls),
        "NONE" | "PLAIN" => Ok(SmtpTlsMode::None),
        other => Err(format!(
            "Mode TLS SMTP tidak valid: '{other}' (gunakan STARTTLS, TLS, atau NONE)"
        )),
    }
}

/// Remove CR, LF, and NUL characters to prevent SMTP header injection.
pub fn sanitize_header_value(raw: &str) -> String {
    raw.chars()
        .filter(|&c| c != '\r' && c != '\n' && c != '\0')
        .collect::<String>()
        .trim()
        .to_string()
}

/// Basic RFC-pragmatic email validation rejecting whitespace, control chars, and malformed addresses.
pub fn is_valid_email(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 254 {
        return false;
    }
    if trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    let Some((local, domain)) = trimmed.split_once('@') else {
        return false;
    };
    if local.is_empty() || domain.is_empty() || domain.contains('@') {
        return false;
    }
    if !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.') {
        return false;
    }
    trimmed.parse::<Address>().is_ok()
}

#[derive(Clone, Debug)]
pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
    pub tls_mode: SmtpTlsMode,
    pub username: String,
    pub password: String,
    pub from_email: String,
    pub from_name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmtpSource {
    Database,
    Env,
}

impl SmtpSource {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Database => "DATABASE",
            Self::Env => "ENV",
        }
    }
}

pub fn validate_smtp_fields(
    enabled: bool,
    host: &str,
    port: i32,
    tls_mode: &str,
    from_email: &str,
    from_name: &str,
) -> Result<(String, u16, SmtpTlsMode, String, String), String> {
    let clean_host = sanitize_header_value(host);
    if !(1..=65535).contains(&port) {
        return Err("Port SMTP harus berada di antara 1 dan 65535".to_string());
    }
    let parsed_tls = parse_tls_mode(tls_mode)?;
    let clean_from_email = sanitize_header_value(from_email);
    let clean_from_name = sanitize_header_value(from_name);
    let effective_name = if clean_from_name.is_empty() {
        "Reverside POS".to_string()
    } else if clean_from_name.len() > 150 {
        clean_from_name.chars().take(150).collect()
    } else {
        clean_from_name
    };

    if !clean_host.is_empty() && clean_host.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("Host SMTP tidak boleh mengandung spasi".to_string());
    }
    if enabled {
        if clean_host.is_empty() {
            return Err("Host SMTP wajib diisi saat SMTP diaktifkan".to_string());
        }
        if !is_valid_email(&clean_from_email) {
            return Err("Alamat email pengirim (From Email) tidak valid".to_string());
        }
    } else if !clean_from_email.is_empty() && !is_valid_email(&clean_from_email) {
        return Err("Alamat email pengirim (From Email) tidak valid".to_string());
    }

    Ok((
        clean_host,
        port as u16,
        parsed_tls,
        clean_from_email,
        effective_name,
    ))
}

pub fn env_smtp_config(config: &Config) -> Option<SmtpConfig> {
    let host = sanitize_header_value(&config.smtp_host);
    let from_email = sanitize_header_value(&config.smtp_from_email);
    if host.is_empty() || !is_valid_email(&from_email) {
        return None;
    }
    let tls_mode = parse_tls_mode(&config.smtp_tls_mode).ok()?;
    let from_name = sanitize_header_value(&config.smtp_from_name);
    Some(SmtpConfig {
        host,
        port: config.smtp_port.max(1),
        tls_mode,
        username: config.smtp_username.trim().to_string(),
        password: config.smtp_password.clone(),
        from_email,
        from_name: if from_name.is_empty() {
            "Reverside POS".to_string()
        } else {
            from_name
        },
    })
}

/// Resolves the active SMTP configuration for an outlet:
/// 1. Database settings (`smtp_settings`) when `enabled = true` (or when `include_disabled_db = true` for test sends).
/// 2. `.env` fallback (`SMTP_*`).
pub async fn resolve_effective_smtp(
    pool: &PgPool,
    config: &Config,
    outlet_id: Uuid,
    include_disabled_db: bool,
) -> AppResult<Option<(SmtpConfig, SmtpSource)>> {
    let row = sqlx::query(
        r#"
        SELECT enabled, host, port, tls_mode, username, password, from_email, from_name
        FROM smtp_settings
        WHERE outlet_id = $1
        "#,
    )
    .bind(outlet_id)
    .fetch_optional(pool)
    .await?;

    if let Some(r) = row {
        let enabled: bool = r.get("enabled");
        let host: String = r.get("host");
        let port: i32 = r.get("port");
        let tls_mode_raw: String = r.get("tls_mode");
        let username: String = r.get("username");
        let password: String = r.get("password");
        let from_email: String = r.get("from_email");
        let from_name: String = r.get("from_name");

        if (enabled || include_disabled_db)
            && !host.trim().is_empty()
            && is_valid_email(&from_email)
        {
            let tls_mode = parse_tls_mode(&tls_mode_raw).unwrap_or(SmtpTlsMode::StartTls);
            return Ok(Some((
                SmtpConfig {
                    host: sanitize_header_value(&host),
                    port: port.clamp(1, 65535) as u16,
                    tls_mode,
                    username: username.trim().to_string(),
                    password,
                    from_email: sanitize_header_value(&from_email),
                    from_name: {
                        let clean = sanitize_header_value(&from_name);
                        if clean.is_empty() {
                            "Reverside POS".to_string()
                        } else {
                            clean
                        }
                    },
                },
                SmtpSource::Database,
            )));
        }
    }

    Ok(env_smtp_config(config).map(|cfg| (cfg, SmtpSource::Env)))
}

pub async fn send_email_smtp(
    cfg: &SmtpConfig,
    to_email: &str,
    subject: &str,
    body_text: &str,
) -> AppResult<()> {
    let clean_to = sanitize_header_value(to_email);
    if !is_valid_email(&clean_to) {
        return Err(AppError::bad_request("Alamat email tujuan tidak valid"));
    }
    if !is_valid_email(&cfg.from_email) {
        return Err(AppError::bad_request(
            "Alamat email pengirim (From Email) SMTP tidak valid",
        ));
    }

    let from_addr: Address = cfg
        .from_email
        .parse()
        .map_err(|_| AppError::bad_request("Alamat email pengirim SMTP tidak valid"))?;
    let to_addr: Address = clean_to
        .parse()
        .map_err(|_| AppError::bad_request("Alamat email tujuan tidak valid"))?;

    let from_mailbox = Mailbox::new(
        Some(sanitize_header_value(&cfg.from_name)).filter(|s| !s.is_empty()),
        from_addr,
    );
    let to_mailbox = Mailbox::new(None, to_addr);
    let clean_subject = sanitize_header_value(subject);

    let message = Message::builder()
        .from(from_mailbox)
        .to(to_mailbox)
        .subject(clean_subject)
        .header(ContentType::TEXT_PLAIN)
        .body(body_text.to_string())
        .map_err(|e| AppError::bad_request(format!("Gagal membangun pesan email: {e}")))?;

    let mut builder = match cfg.tls_mode {
        SmtpTlsMode::StartTls => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&cfg.host)
            .map_err(|e| AppError::bad_request(format!("Konfigurasi STARTTLS SMTP gagal: {e}")))?,
        SmtpTlsMode::Tls => AsyncSmtpTransport::<Tokio1Executor>::relay(&cfg.host)
            .map_err(|e| AppError::bad_request(format!("Konfigurasi TLS SMTP gagal: {e}")))?,
        SmtpTlsMode::None => AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&cfg.host),
    }
    .port(cfg.port)
    .timeout(Some(Duration::from_secs(SMTP_TIMEOUT_SECS)));

    if !cfg.username.trim().is_empty() {
        builder = builder.credentials(Credentials::new(
            cfg.username.trim().to_string(),
            cfg.password.clone(),
        ));
    }

    let mailer = builder.build();
    mailer.send(message).await.map_err(|e| {
        tracing::warn!(host = %cfg.host, port = cfg.port, error = %e, "SMTP send failed");
        AppError::bad_gateway(format!("Gagal mengirim email via SMTP: {e}"))
    })?;

    Ok(())
}

fn format_idr_str(raw: &str) -> String {
    let trimmed = raw.trim();
    let num = trimmed.parse::<f64>().unwrap_or(0.0);
    let rounded = num.round() as i64;
    let abs = rounded.abs();
    let digits = abs.to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    let formatted: String = out.chars().rev().collect();
    if rounded < 0 {
        format!("-Rp {formatted}")
    } else {
        format!("Rp {formatted}")
    }
}

/// Formats a receipt JSON snapshot into a clean plain-text email (without internal UUIDs).
pub fn format_receipt_email_text(snapshot: &Value, reprint_count: i32) -> String {
    let s = |key: &str| {
        snapshot
            .get(key)
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
    };

    let mut lines: Vec<String> = Vec::new();
    let outlet_name = if s("outlet_name").is_empty() {
        "Reverside POS"
    } else {
        s("outlet_name")
    };
    lines.push(outlet_name.to_string());
    if !s("outlet_address").is_empty() {
        lines.push(s("outlet_address").to_string());
    }
    if !s("outlet_phone").is_empty() {
        lines.push(format!("Telp: {}", s("outlet_phone")));
    }
    lines.push("----------------------------------------".to_string());
    lines.push(format!("No. Struk : {}", s("receipt_number")));
    lines.push(format!("Order     : {}", s("order_number")));
    if !s("order_channel").is_empty() {
        lines.push(format!(
            "Channel   : {}",
            s("order_channel").trim_start_matches("ONLINE_")
        ));
    }
    if !s("external_order_ref").is_empty() {
        lines.push(format!("Ref Order : {}", s("external_order_ref")));
    }
    if !s("cashier_name").is_empty() {
        lines.push(format!("Kasir     : {}", s("cashier_name")));
    }
    if !s("issued_at").is_empty() {
        lines.push(format!("Waktu     : {}", s("issued_at")));
    }
    if !s("payment_method").is_empty() {
        lines.push(format!(
            "Metode    : {} ({})",
            s("payment_method"),
            s("provider_mode")
        ));
    }
    if reprint_count > 0 {
        lines.push(format!("*** SALINAN / REPRINT #{reprint_count} ***"));
    }
    lines.push("----------------------------------------".to_string());

    if let Some(items) = snapshot.get("items").and_then(|v| v.as_array()) {
        for item in items {
            let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("-");
            let qty = item.get("quantity").and_then(|v| v.as_i64()).unwrap_or(1);
            let total = item.get("line_total").and_then(|v| v.as_str()).unwrap_or("0");
            lines.push(format!("{qty}x {name} — {}", format_idr_str(total)));
            if let Some(mods) = item.get("modifiers").and_then(|v| v.as_array()) {
                let mod_list: Vec<&str> = mods.iter().filter_map(|m| m.as_str()).collect();
                if !mod_list.is_empty() {
                    lines.push(format!("   ({})", mod_list.join(", ")));
                }
            }
            if let Some(note) = item.get("notes").and_then(|v| v.as_str()) {
                if !note.trim().is_empty() {
                    lines.push(format!("   Catatan: {}", note.trim()));
                }
            }
        }
    }

    lines.push("----------------------------------------".to_string());
    lines.push(format!("Subtotal  : {}", format_idr_str(s("subtotal"))));
    let disc = s("discount_amount").parse::<f64>().unwrap_or(0.0);
    if disc > 0.0 {
        lines.push(format!(
            "Diskon    : -{}",
            format_idr_str(s("discount_amount"))
        ));
    }
    let ldisc = s("loyalty_discount_amount").parse::<f64>().unwrap_or(0.0);
    if ldisc > 0.0 {
        lines.push(format!(
            "Diskon Poin: -{}",
            format_idr_str(s("loyalty_discount_amount"))
        ));
    }
    lines.push(format!(
        "Service   : {}",
        format_idr_str(s("service_charge_amount"))
    ));
    lines.push(format!("PPN       : {}", format_idr_str(s("tax_amount"))));
    lines.push(format!("TOTAL     : {}", format_idr_str(s("total_amount"))));

    if !s("tendered_amount").is_empty() {
        lines.push(format!(
            "Tunai     : {}",
            format_idr_str(s("tendered_amount"))
        ));
        lines.push(format!(
            "Kembali   : {}",
            format_idr_str(s("change_amount"))
        ));
    }

    lines.push("----------------------------------------".to_string());
    let footer = if s("footer").is_empty() {
        "Terima kasih atas kunjungan Anda!"
    } else {
        s("footer")
    };
    lines.push(footer.to_string());
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_parse_tls_mode() {
        assert_eq!(parse_tls_mode("STARTTLS").unwrap(), SmtpTlsMode::StartTls);
        assert_eq!(parse_tls_mode("starttls").unwrap(), SmtpTlsMode::StartTls);
        assert_eq!(parse_tls_mode("").unwrap(), SmtpTlsMode::StartTls);
        assert_eq!(parse_tls_mode("TLS").unwrap(), SmtpTlsMode::Tls);
        assert_eq!(parse_tls_mode("smtps").unwrap(), SmtpTlsMode::Tls);
        assert_eq!(parse_tls_mode("NONE").unwrap(), SmtpTlsMode::None);
        assert!(parse_tls_mode("INVALID").is_err());
    }

    #[test]
    fn test_sanitize_header_value_strips_crlf() {
        let dirty = "Reverside POS\r\nBcc: evil@example.com\0";
        assert_eq!(
            sanitize_header_value(dirty),
            "Reverside POSBcc: evil@example.com"
        );
    }

    #[test]
    fn test_is_valid_email() {
        assert!(is_valid_email("kasir@toko.co.id"));
        assert!(is_valid_email("admin+pos@gmail.com"));
        assert!(!is_valid_email(""));
        assert!(!is_valid_email("not-an-email"));
        assert!(!is_valid_email("a@b"));
        assert!(!is_valid_email("a@b..com"));
        assert!(!is_valid_email("a@b.com\r\nBcc: x@y.com"));
        assert!(!is_valid_email("user @example.com"));
    }

    #[test]
    fn test_validate_smtp_fields() {
        assert!(validate_smtp_fields(true, "", 587, "STARTTLS", "a@b.com", "POS").is_err());
        assert!(validate_smtp_fields(true, "smtp.gmail.com", 0, "STARTTLS", "a@b.com", "POS").is_err());
        assert!(validate_smtp_fields(true, "smtp.gmail.com", 70000, "STARTTLS", "a@b.com", "POS").is_err());
        assert!(validate_smtp_fields(true, "smtp.gmail.com", 587, "STARTTLS", "bad", "POS").is_err());
        assert!(validate_smtp_fields(true, "smtp host", 587, "STARTTLS", "a@b.com", "POS").is_err());
        let ok = validate_smtp_fields(true, "smtp.gmail.com", 587, "starttls", "pos@toko.com", "").unwrap();
        assert_eq!(ok.0, "smtp.gmail.com");
        assert_eq!(ok.1, 587);
        assert_eq!(ok.2, SmtpTlsMode::StartTls);
        assert_eq!(ok.3, "pos@toko.com");
        assert_eq!(ok.4, "Reverside POS");
    }

    #[test]
    fn test_format_receipt_email_text_omits_uuid() {
        let snap = json!({
            "receipt_number": "RCP-20261225-ABC123",
            "order_number": "ORD-001",
            "order_channel": "ONLINE_GOFOOD",
            "external_order_ref": "GF-8812",
            "cashier_name": "Nadia Kasir",
            "outlet_name": "Kopi Kita",
            "outlet_phone": "08123456789",
            "issued_at": "2026-12-25T10:00:00Z",
            "payment_method": "QRIS",
            "provider_mode": "SANDBOX",
            "items": [
                {
                    "name": "Es Kopi Susu",
                    "quantity": 2,
                    "line_total": "40000.00",
                    "modifiers": ["Less Sugar"],
                    "notes": "Es terpisah"
                }
            ],
            "subtotal": "40000.00",
            "discount_amount": "0.00",
            "loyalty_discount_amount": "0.00",
            "service_charge_amount": "2000.00",
            "tax_amount": "4620.00",
            "total_amount": "46620.00",
            "footer": "Sampai jumpa lagi!"
        });
        let text = format_receipt_email_text(&snap, 0);
        assert!(text.contains("Kopi Kita"));
        assert!(text.contains("Ref Order : GF-8812"));
        assert!(text.contains("Kasir     : Nadia Kasir"));
        assert!(text.contains("2x Es Kopi Susu — Rp 40.000"));
        assert!(text.contains("TOTAL     : Rp 46.620"));
        assert!(text.contains("Sampai jumpa lagi!"));
        assert!(!text.contains("user_id"));
    }
}
