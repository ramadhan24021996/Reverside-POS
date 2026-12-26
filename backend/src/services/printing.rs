use crate::error::{AppError, AppResult};
use serde_json::{json, Value};
use sqlx::{PgPool, Postgres, Row, Transaction};
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;
use tokio::time::timeout;
use uuid::Uuid;

const ALLOWED_PRINTER_PORTS: &[i32] = &[9100, 9101, 9102];
const LAN_CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const LAN_WRITE_TIMEOUT: Duration = Duration::from_secs(3);

/// Strictly validate LAN printer target to prevent SSRF / internal port scanning.
/// Only literal IP addresses on ESC/POS ports (9100/9101/9102) are permitted;
/// hostnames, loopback, unspecified, link-local/metadata, and multicast are rejected.
pub fn validate_lan_printer_target(host: &str, port: i32) -> AppResult<SocketAddr> {
    if !ALLOWED_PRINTER_PORTS.contains(&port) {
        return Err(AppError::bad_request(
            "Port printer LAN hanya diizinkan: 9100, 9101, atau 9102",
        ));
    }

    let ip: IpAddr = host.trim().parse().map_err(|_| {
        AppError::bad_request("Host printer LAN wajib berupa alamat IP valid (bukan hostname)")
    })?;

    let is_forbidden = match ip {
        IpAddr::V4(v4) => {
            v4.is_loopback()
                || v4.is_unspecified()
                || v4.is_link_local()
                || v4.is_multicast()
                || v4.is_broadcast()
        }
        IpAddr::V6(v6) => {
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || v6.is_unicast_link_local()
        }
    };

    if is_forbidden {
        return Err(AppError::bad_request(
            "Alamat IP loopback, unspecified, link-local/metadata, atau multicast tidak diizinkan untuk printer LAN",
        ));
    }

    Ok(SocketAddr::new(ip, port as u16))
}

/// Strip ASCII control characters and fold non-ASCII characters to safe printable ASCII
/// so user-supplied notes/names cannot inject raw ESC/POS commands (e.g. drawer kick).
pub fn sanitize_escpos_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\u{00D7}' => out.push('x'),
            '\u{2013}' | '\u{2014}' => out.push('-'),
            '\u{2018}' | '\u{2019}' => out.push('\''),
            '\u{201C}' | '\u{201D}' => out.push('"'),
            '\u{00B7}' => out.push('.'),
            '\t' | '\n' | '\r' => out.push(' '),
            c if c.is_ascii() && !c.is_ascii_control() => out.push(c),
            c if c.is_control() => {}
            _ => out.push('?'),
        }
    }
    out
}

fn line_width(paper_width: i32) -> usize {
    if paper_width == 58 {
        32
    } else {
        48
    }
}

fn push_line(buf: &mut Vec<u8>, text: &str) {
    buf.extend_from_slice(sanitize_escpos_text(text).as_bytes());
    buf.push(b'\n');
}

fn push_sep(buf: &mut Vec<u8>, width: usize, ch: char) {
    for _ in 0..width {
        buf.push(ch as u8);
    }
    buf.push(b'\n');
}

fn format_two_col(left: &str, right: &str, width: usize) -> String {
    let l = sanitize_escpos_text(left);
    let r = sanitize_escpos_text(right);
    if l.len() + r.len() + 1 <= width {
        let spaces = width - l.len() - r.len();
        format!("{l}{}{r}", " ".repeat(spaces))
    } else {
        let max_left = width.saturating_sub(r.len() + 1);
        let truncated: String = l.chars().take(max_left).collect();
        let spaces = width.saturating_sub(truncated.len() + r.len());
        format!("{truncated}{}{r}", " ".repeat(spaces))
    }
}

fn format_idr_ascii(raw: &str) -> String {
    let trimmed = raw.trim();
    let num: f64 = trimmed.parse().unwrap_or(0.0);
    let rounded = num.round() as i64;
    let abs = rounded.abs().to_string();
    let mut grouped = String::new();
    for (idx, ch) in abs.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(ch);
    }
    let digits: String = grouped.chars().rev().collect();
    if rounded < 0 {
        format!("-Rp {digits}")
    } else {
        format!("Rp {digits}")
    }
}

fn init_escpos() -> Vec<u8> {
    vec![0x1B, 0x40] // ESC @ (Initialize printer)
}

fn set_align(buf: &mut Vec<u8>, align: u8) {
    // 0=left, 1=center, 2=right
    buf.extend_from_slice(&[0x1B, 0x61, align]);
}

fn set_bold(buf: &mut Vec<u8>, on: bool) {
    buf.extend_from_slice(&[0x1B, 0x45, u8::from(on)]);
}

fn set_size(buf: &mut Vec<u8>, double_height: bool, double_width: bool) {
    let n = (u8::from(double_height)) | (u8::from(double_width) << 4);
    buf.extend_from_slice(&[0x1D, 0x21, n]);
}

fn finalize_escpos(buf: &mut Vec<u8>, auto_cut: bool, cash_drawer: bool) {
    set_size(buf, false, false);
    set_bold(buf, false);
    set_align(buf, 0);
    buf.extend_from_slice(b"\n\n\n");
    if cash_drawer {
        // ESC p 0 25 250 (Pulse pin 2 to open cash drawer)
        buf.extend_from_slice(&[0x1B, 0x70, 0x00, 0x19, 0xFA]);
    }
    if auto_cut {
        // GS V 66 0 (Feed and partial cut)
        buf.extend_from_slice(&[0x1D, 0x56, 0x42, 0x00]);
    }
}

/// Build ESC/POS bytes for a printer test slip.
pub fn build_test_ticket_escpos(
    paper_width: i32,
    printer_name: &str,
    role: &str,
    station: &str,
    tested_by: &str,
    auto_cut: bool,
) -> Vec<u8> {
    let w = line_width(paper_width);
    let mut buf = init_escpos();
    set_align(&mut buf, 1);
    set_bold(&mut buf, true);
    set_size(&mut buf, true, false);
    push_line(&mut buf, "REVERSIDE POS");
    set_size(&mut buf, false, false);
    push_line(&mut buf, "TEST PRINT ESC/POS");
    set_bold(&mut buf, false);
    set_align(&mut buf, 0);
    push_sep(&mut buf, w, '=');
    push_line(&mut buf, &format_two_col("Printer:", printer_name, w));
    push_line(&mut buf, &format_two_col("Role:", role, w));
    push_line(&mut buf, &format_two_col("Stasiun:", station, w));
    push_line(&mut buf, &format_two_col("Oleh:", tested_by, w));
    push_sep(&mut buf, w, '-');
    set_align(&mut buf, 1);
    push_line(&mut buf, "Koneksi & format OK");
    finalize_escpos(&mut buf, auto_cut, false);
    buf
}

/// Build ESC/POS bytes for a Kitchen / Bar station preparation ticket.
pub fn build_kitchen_ticket_escpos(paper_width: i32, payload: &Value, auto_cut: bool) -> Vec<u8> {
    let w = line_width(paper_width);
    let station = payload
        .get("station_code")
        .and_then(|v| v.as_str())
        .unwrap_or("KITCHEN");
    let ticket_no = payload
        .get("ticket_number")
        .and_then(|v| v.as_str())
        .unwrap_or("-");
    let order_no = payload
        .get("order_number")
        .and_then(|v| v.as_str())
        .unwrap_or("-");
    let order_type = payload
        .get("order_type")
        .and_then(|v| v.as_str())
        .unwrap_or("DINE_IN");
    let order_channel = payload
        .get("order_channel")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty());
    let external_order_ref = payload
        .get("external_order_ref")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty());
    let actor_name = payload
        .get("actor_name")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty());
    let ordered_at_wib = payload
        .get("ordered_at_wib")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty());
    let table_code = payload.get("table_code").and_then(|v| v.as_str());
    let is_fallback = payload
        .get("fallback_from")
        .and_then(|v| v.as_str())
        .is_some();

    let mut buf = init_escpos();
    set_align(&mut buf, 1);
    set_bold(&mut buf, true);
    set_size(&mut buf, true, true);
    push_line(&mut buf, station);
    set_size(&mut buf, false, false);
    if is_fallback {
        let origin = payload
            .get("fallback_from")
            .and_then(|v| v.as_str())
            .unwrap_or("SLAVE");
        push_line(&mut buf, &format!("[FALLBACK DARI {origin}]"));
    }
    set_bold(&mut buf, false);
    set_align(&mut buf, 0);
    push_sep(&mut buf, w, '=');
    push_line(&mut buf, &format_two_col("Tiket:", ticket_no, w));
    push_line(&mut buf, &format_two_col("Order:", order_no, w));
    let type_display = match order_channel {
        Some(ch) => format!("{order_type} ({ch})"),
        None => order_type.to_string(),
    };
    push_line(&mut buf, &format_two_col("Tipe:", &type_display, w));
    if let Some(ext_ref) = external_order_ref {
        set_bold(&mut buf, true);
        push_line(&mut buf, &format_two_col("Ref:", ext_ref, w));
        set_bold(&mut buf, false);
    }
    if let Some(tbl) = table_code {
        set_bold(&mut buf, true);
        push_line(&mut buf, &format_two_col("Meja:", tbl, w));
        set_bold(&mut buf, false);
    }
    if let Some(actor) = actor_name {
        push_line(&mut buf, &format_two_col("Oleh:", actor, w));
    }
    if let Some(jam) = ordered_at_wib {
        push_line(&mut buf, &format_two_col("Jam:", jam, w));
    }
    push_sep(&mut buf, w, '-');

    if let Some(items) = payload.get("items").and_then(|v| v.as_array()) {
        for it in items {
            let qty = it.get("quantity").and_then(|v| v.as_i64()).unwrap_or(1);
            let name = it.get("name").and_then(|v| v.as_str()).unwrap_or("-");
            set_bold(&mut buf, true);
            push_line(&mut buf, &format!("{qty}x {name}"));
            set_bold(&mut buf, false);
            if let Some(mods) = it.get("modifiers").and_then(|v| v.as_str()) {
                if !mods.trim().is_empty() {
                    push_line(&mut buf, &format!("   + {mods}"));
                }
            }
            if let Some(notes) = it.get("notes").and_then(|v| v.as_str()) {
                if !notes.trim().is_empty() {
                    push_line(&mut buf, &format!("   * {notes}"));
                }
            }
        }
    }

    push_sep(&mut buf, w, '=');
    finalize_escpos(&mut buf, auto_cut, false);
    buf
}

/// Build ESC/POS bytes for a customer payment receipt from the immutable JSON snapshot.
pub fn build_receipt_escpos(
    paper_width: i32,
    payload: &Value,
    auto_cut: bool,
    cash_drawer: bool,
) -> Vec<u8> {
    let w = line_width(paper_width);
    let snap = payload.get("snapshot").unwrap_or(payload);
    let outlet_name = snap
        .get("outlet_name")
        .and_then(|v| v.as_str())
        .unwrap_or("Reverside POS");
    let outlet_addr = snap.get("outlet_address").and_then(|v| v.as_str());
    let outlet_phone = snap.get("outlet_phone").and_then(|v| v.as_str());
    let receipt_no = snap
        .get("receipt_number")
        .and_then(|v| v.as_str())
        .unwrap_or("-");
    let order_no = snap
        .get("order_number")
        .and_then(|v| v.as_str())
        .unwrap_or("-");
    let method = snap
        .get("payment_method")
        .and_then(|v| v.as_str())
        .unwrap_or("CASH");
    let footer = snap
        .get("footer")
        .and_then(|v| v.as_str())
        .unwrap_or("Terima kasih atas kunjungan Anda!");

    let mut buf = init_escpos();
    set_align(&mut buf, 1);
    set_bold(&mut buf, true);
    set_size(&mut buf, true, false);
    push_line(&mut buf, outlet_name);
    set_size(&mut buf, false, false);
    set_bold(&mut buf, false);
    if let Some(addr) = outlet_addr {
        if !addr.trim().is_empty() {
            push_line(&mut buf, addr);
        }
    }
    if let Some(phone) = outlet_phone {
        if !phone.trim().is_empty() {
            push_line(&mut buf, &format!("Telp: {phone}"));
        }
    }
    set_align(&mut buf, 0);
    push_sep(&mut buf, w, '=');
    push_line(&mut buf, &format_two_col("Struk:", receipt_no, w));
    push_line(&mut buf, &format_two_col("Order:", order_no, w));
    if let Some(ch) = snap.get("order_channel").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()) {
        push_line(&mut buf, &format_two_col("Channel:", ch, w));
    }
    if let Some(ext_ref) = snap.get("external_order_ref").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()) {
        push_line(&mut buf, &format_two_col("Ref:", ext_ref, w));
    }
    if let Some(cashier) = snap.get("cashier_name").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()) {
        push_line(&mut buf, &format_two_col("Kasir:", cashier, w));
    }
    push_line(&mut buf, &format_two_col("Metode:", method, w));
    push_sep(&mut buf, w, '-');

    if let Some(items) = snap.get("items").and_then(|v| v.as_array()) {
        for it in items {
            let qty = it.get("quantity").and_then(|v| v.as_i64()).unwrap_or(1);
            let name = it.get("name").and_then(|v| v.as_str()).unwrap_or("-");
            let line_total = it
                .get("line_total")
                .and_then(|v| v.as_str())
                .unwrap_or("0");
            push_line(
                &mut buf,
                &format_two_col(&format!("{qty}x {name}"), &format_idr_ascii(line_total), w),
            );
            if let Some(mods) = it.get("modifiers").and_then(|v| v.as_array()) {
                let mod_list: Vec<&str> = mods.iter().filter_map(|m| m.as_str()).collect();
                if !mod_list.is_empty() {
                    push_line(&mut buf, &format!("   + {}", mod_list.join(", ")));
                }
            }
            if let Some(notes) = it.get("notes").and_then(|v| v.as_str()) {
                if !notes.trim().is_empty() {
                    push_line(&mut buf, &format!("   * {notes}"));
                }
            }
        }
    }

    push_sep(&mut buf, w, '-');
    let subtotal = snap.get("subtotal").and_then(|v| v.as_str()).unwrap_or("0");
    push_line(
        &mut buf,
        &format_two_col("Subtotal", &format_idr_ascii(subtotal), w),
    );
    let discount: f64 = snap
        .get("discount_amount")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.0);
    if discount > 0.0 {
        push_line(
            &mut buf,
            &format_two_col("Diskon", &format!("-{}", format_idr_ascii(&discount.to_string())), w),
        );
    }
    let loyalty_disc: f64 = snap
        .get("loyalty_discount_amount")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.0);
    if loyalty_disc > 0.0 {
        push_line(
            &mut buf,
            &format_two_col("Poin", &format!("-{}", format_idr_ascii(&loyalty_disc.to_string())), w),
        );
    }
    let svc: f64 = snap
        .get("service_charge_amount")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.0);
    if svc > 0.0 {
        push_line(
            &mut buf,
            &format_two_col("Service", &format_idr_ascii(&svc.to_string()), w),
        );
    }
    let tax: f64 = snap
        .get("tax_amount")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.0);
    if tax > 0.0 {
        push_line(
            &mut buf,
            &format_two_col("PPN", &format_idr_ascii(&tax.to_string()), w),
        );
    }
    push_sep(&mut buf, w, '-');
    let total = snap
        .get("total_amount")
        .and_then(|v| v.as_str())
        .unwrap_or("0");
    set_bold(&mut buf, true);
    push_line(
        &mut buf,
        &format_two_col("TOTAL", &format_idr_ascii(total), w),
    );
    set_bold(&mut buf, false);
    if let Some(tendered) = snap.get("tendered_amount").and_then(|v| v.as_str()) {
        push_line(
            &mut buf,
            &format_two_col("Tunai", &format_idr_ascii(tendered), w),
        );
    }
    if let Some(change) = snap.get("change_amount").and_then(|v| v.as_str()) {
        push_line(
            &mut buf,
            &format_two_col("Kembali", &format_idr_ascii(change), w),
        );
    }
    push_sep(&mut buf, w, '=');
    set_align(&mut buf, 1);
    push_line(&mut buf, footer);
    let open_drawer = cash_drawer && method == "CASH";
    finalize_escpos(&mut buf, auto_cut, open_drawer);
    buf
}

/// Build ESC/POS bytes from any print_jobs row payload.
pub fn build_job_escpos(
    job_type: &str,
    paper_width: i32,
    payload: &Value,
    auto_cut: bool,
    cash_drawer: bool,
) -> Vec<u8> {
    match job_type {
        "TICKET" => build_kitchen_ticket_escpos(paper_width, payload, auto_cut),
        "RECEIPT" => build_receipt_escpos(paper_width, payload, auto_cut, cash_drawer),
        _ => {
            let printer_name = payload
                .get("printer_name")
                .and_then(|v| v.as_str())
                .unwrap_or("Printer");
            let role = payload
                .get("role")
                .and_then(|v| v.as_str())
                .unwrap_or("SLAVE");
            let station = payload
                .get("station")
                .and_then(|v| v.as_str())
                .unwrap_or("CASHIER");
            let tested_by = payload
                .get("tested_by")
                .and_then(|v| v.as_str())
                .unwrap_or("system");
            build_test_ticket_escpos(paper_width, printer_name, role, station, tested_by, auto_cut)
        }
    }
}

/// Send raw ESC/POS bytes to a validated LAN thermal printer over TCP with strict timeouts.
pub async fn send_escpos_lan(host: &str, port: i32, bytes: &[u8]) -> Result<(), String> {
    let target = validate_lan_printer_target(host, port).map_err(|e| e.to_string())?;
    let mut stream = timeout(LAN_CONNECT_TIMEOUT, TcpStream::connect(target))
        .await
        .map_err(|_| format!("TCP timeout ({}s) ke {target}", LAN_CONNECT_TIMEOUT.as_secs()))?
        .map_err(|e| format!("TCP gagal ke {target}: {e}"))?;

    timeout(LAN_WRITE_TIMEOUT, stream.write_all(bytes))
        .await
        .map_err(|_| format!("TCP write timeout ke {target}"))?
        .map_err(|e| format!("Gagal mengirim ESC/POS ke {target}: {e}"))?;

    let _ = stream.shutdown().await;
    Ok(())
}

/// Enqueue a durable print job inside the caller's DB transaction.
/// If no active printer matches the station or MASTER fallback, returns Ok(None) cleanly.
pub async fn enqueue_print_job_tx(
    tx: &mut Transaction<'_, Postgres>,
    outlet_id: Uuid,
    station_code: &str,
    job_type: &str,
    payload: Value,
) -> AppResult<Option<Uuid>> {
    let target = sqlx::query(
        r#"
        SELECT id, role
        FROM printers
        WHERE outlet_id = $1 AND is_active = true AND station_code = $2
        ORDER BY CASE role WHEN 'SLAVE' THEN 0 ELSE 1 END, created_at ASC
        LIMIT 1
        "#,
    )
    .bind(outlet_id)
    .bind(station_code)
    .fetch_optional(&mut **tx)
    .await?;

    let chosen = match target {
        Some(row) => Some((row.get::<Uuid, _>("id"), row.get::<String, _>("role"))),
        None => {
            sqlx::query(
                r#"
                SELECT id, role
                FROM printers
                WHERE outlet_id = $1 AND is_active = true AND role = 'MASTER'
                LIMIT 1
                "#,
            )
            .bind(outlet_id)
            .fetch_optional(&mut **tx)
            .await?
            .map(|r| (r.get::<Uuid, _>("id"), r.get::<String, _>("role")))
        }
    };

    let Some((printer_id, role)) = chosen else {
        return Ok(None);
    };

    let job_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO print_jobs
            (outlet_id, printer_id, target_role, station_code, job_type, payload, status, processed_at)
        VALUES ($1, $2, $3, $4, $5, $6, 'QUEUED', NULL)
        RETURNING id
        "#,
    )
    .bind(outlet_id)
    .bind(printer_id)
    .bind(&role)
    .bind(station_code)
    .bind(job_type)
    .bind(&payload)
    .fetch_one(&mut **tx)
    .await?;

    Ok(Some(job_id))
}

/// Dispatch up to 20 pending LAN print jobs asynchronously (single attempt + SLAVE->MASTER fallback).
/// USB/BLUETOOTH/BROWSER jobs remain `QUEUED` for local/desktop handling.
pub async fn dispatch_pending_lan_print_jobs(pool: &PgPool) -> Result<usize, sqlx::Error> {
    let rows = sqlx::query(
        r#"
        SELECT j.id, j.outlet_id, j.printer_id, j.target_role, j.station_code, j.job_type, j.payload,
               p.name AS printer_name, p.host, p.port, p.paper_width, p.auto_cut, p.cash_drawer,
               p.fallback_to_master
        FROM print_jobs j
        JOIN printers p ON p.id = j.printer_id
        WHERE j.status = 'QUEUED'
          AND j.processed_at IS NULL
          AND p.connection_type = 'LAN'
        ORDER BY j.created_at ASC
        LIMIT 20
        "#,
    )
    .fetch_all(pool)
    .await?;

    let count = rows.len();
    for r in rows {
        let job_id: Uuid = r.get("id");
        let outlet_id: Uuid = r.get("outlet_id");
        let target_role: String = r.get("target_role");
        let station_code: String = r.get("station_code");
        let job_type: String = r.get("job_type");
        let payload: Value = r.get("payload");
        let printer_name: String = r.get("printer_name");
        let host: Option<String> = r.get("host");
        let port: i32 = r.get("port");
        let paper_width: i32 = r.get("paper_width");
        let auto_cut: bool = r.get("auto_cut");
        let cash_drawer: bool = r.get("cash_drawer");
        let fallback_to_master: bool = r.get("fallback_to_master");

        let bytes = build_job_escpos(&job_type, paper_width, &payload, auto_cut, cash_drawer);
        match send_escpos_lan(host.as_deref().unwrap_or_default(), port, &bytes).await {
            Ok(()) => {
                sqlx::query(
                    "UPDATE print_jobs SET status = 'SENT', last_error = NULL, processed_at = NOW() WHERE id = $1",
                )
                .bind(job_id)
                .execute(pool)
                .await?;
            }
            Err(err_msg) => {
                if target_role == "SLAVE" && fallback_to_master {
                    let master = sqlx::query(
                        "SELECT id, name FROM printers WHERE outlet_id = $1 AND role = 'MASTER' AND is_active = true LIMIT 1",
                    )
                    .bind(outlet_id)
                    .fetch_optional(pool)
                    .await?;
                    if let Some(m) = master {
                        let m_id: Uuid = m.get("id");
                        let mut fb_payload = payload.clone();
                        if let Some(obj) = fb_payload.as_object_mut() {
                            obj.insert("fallback_from".to_string(), json!(printer_name));
                        }
                        sqlx::query(
                            r#"
                            INSERT INTO print_jobs
                                (outlet_id, printer_id, target_role, station_code, job_type, payload, status, last_error, processed_at)
                            VALUES ($1, $2, 'MASTER', $3, $4, $5, 'QUEUED', $6, NULL)
                            "#,
                        )
                        .bind(outlet_id)
                        .bind(m_id)
                        .bind(&station_code)
                        .bind(&job_type)
                        .bind(&fb_payload)
                        .bind(&err_msg)
                        .execute(pool)
                        .await?;

                        sqlx::query(
                            "UPDATE print_jobs SET status = 'FALLBACK_MASTER', last_error = $2, processed_at = NOW() WHERE id = $1",
                        )
                        .bind(job_id)
                        .bind(&err_msg)
                        .execute(pool)
                        .await?;
                        continue;
                    }
                }
                sqlx::query(
                    "UPDATE print_jobs SET status = 'FAILED', last_error = $2, processed_at = NOW() WHERE id = $1",
                )
                .bind(job_id)
                .bind(&err_msg)
                .execute(pool)
                .await?;
            }
        }
    }

    Ok(count)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DconfPrinterEntry {
    pub section: String,
    pub name: String,
    pub role: String,
    pub station_code: String,
    pub connection_type: String,
    pub host: Option<String>,
    pub port: i32,
    pub paper_width: i32,
    pub auto_cut: bool,
    pub cash_drawer: bool,
    pub fallback_to_master: bool,
    pub is_active: bool,
}

fn parse_bool_val(v: &str) -> Option<bool> {
    match v.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Some(true),
        "false" | "0" | "no" | "off" => Some(false),
        _ => None,
    }
}

/// Parse central `d.conf` INI-style printer definitions (`[printer.<id>]`).
pub fn parse_dconf(content: &str) -> Result<Vec<DconfPrinterEntry>, String> {
    let mut entries = Vec::new();
    let mut current_section: Option<String> = None;
    let mut kv: std::collections::HashMap<String, String> = std::collections::HashMap::new();

    let flush = |sec: Option<String>,
                 map: &mut std::collections::HashMap<String, String>,
                 out: &mut Vec<DconfPrinterEntry>|
     -> Result<(), String> {
        let Some(section) = sec else { return Ok(()); };
        let name = map
            .get("name")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty() && s.len() <= 80)
            .ok_or_else(|| format!("[{section}] wajib memiliki 'name' (1-80 karakter)"))?;
        let role = map
            .get("role")
            .map(|s| s.trim().to_uppercase())
            .unwrap_or_else(|| "SLAVE".to_string());
        if !matches!(role.as_str(), "MASTER" | "SLAVE") {
            return Err(format!("[{section}] role harus MASTER atau SLAVE"));
        }
        let station_code = map
            .get("station")
            .or_else(|| map.get("station_code"))
            .map(|s| s.trim().to_uppercase())
            .unwrap_or_else(|| "CASHIER".to_string());
        if !matches!(station_code.as_str(), "CASHIER" | "KITCHEN" | "BAR" | "CHECKER") {
            return Err(format!("[{section}] station harus CASHIER, KITCHEN, BAR, atau CHECKER"));
        }
        let connection_type = map
            .get("connection")
            .or_else(|| map.get("connection_type"))
            .map(|s| s.trim().to_uppercase())
            .unwrap_or_else(|| "LAN".to_string());
        if !matches!(connection_type.as_str(), "LAN" | "USB" | "BLUETOOTH" | "BROWSER") {
            return Err(format!("[{section}] connection harus LAN, USB, BLUETOOTH, atau BROWSER"));
        }
        let host = map
            .get("host")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let port = map
            .get("port")
            .and_then(|s| s.trim().parse::<i32>().ok())
            .unwrap_or(9100);
        if connection_type == "LAN" {
            let h = host
                .as_deref()
                .ok_or_else(|| format!("[{section}] printer LAN wajib memiliki 'host' IP"))?;
            validate_lan_printer_target(h, port).map_err(|e| format!("[{section}] {e}"))?;
        } else if !(1..=65535).contains(&port) {
            return Err(format!("[{section}] port harus antara 1 dan 65535"));
        }
        let paper_width = map
            .get("paper_width")
            .and_then(|s| s.trim().parse::<i32>().ok())
            .unwrap_or(80);
        if !matches!(paper_width, 58 | 80) {
            return Err(format!("[{section}] paper_width harus 58 atau 80"));
        }
        let auto_cut = map.get("auto_cut").and_then(|s| parse_bool_val(s)).unwrap_or(true);
        let cash_drawer = map.get("cash_drawer").and_then(|s| parse_bool_val(s)).unwrap_or(false);
        let fallback_to_master = map
            .get("fallback_to_master")
            .and_then(|s| parse_bool_val(s))
            .unwrap_or(true);
        let is_active = map
            .get("active")
            .or_else(|| map.get("is_active"))
            .and_then(|s| parse_bool_val(s))
            .unwrap_or(true);

        out.push(DconfPrinterEntry {
            section,
            name,
            role,
            station_code,
            connection_type,
            host,
            port,
            paper_width,
            auto_cut,
            cash_drawer,
            fallback_to_master,
            is_active,
        });
        map.clear();
        Ok(())
    };

    for (idx, raw_line) in content.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            flush(current_section.take(), &mut kv, &mut entries)?;
            let sec = line[1..line.len() - 1].trim().to_string();
            if !sec.starts_with("printer.") || sec.len() <= "printer.".len() {
                return Err(format!("Baris {}: section harus berformat [printer.<nama>]", idx + 1));
            }
            current_section = Some(sec);
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            return Err(format!("Baris {}: format harus key = value", idx + 1));
        };
        if current_section.is_none() {
            return Err(format!("Baris {}: key berada di luar section [printer.*]", idx + 1));
        }
        kv.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
    }
    flush(current_section, &mut kv, &mut entries)?;

    let active_masters = entries
        .iter()
        .filter(|e| e.role == "MASTER" && e.is_active)
        .count();
    if active_masters > 1 {
        return Err("d.conf hanya boleh memiliki maksimal 1 printer MASTER aktif".to_string());
    }
    Ok(entries)
}

/// Render outlet printers into `d.conf` INI format.
pub fn render_dconf(entries: &[DconfPrinterEntry]) -> String {
    let mut out = String::from(
        "# Reverside POS — Central Printer Configuration (d.conf)\n\
         # Disimpan di server agar semua PC client memakai konfigurasi printer yang sama.\n\n",
    );
    for (i, e) in entries.iter().enumerate() {
        let slug: String = e
            .section
            .trim_start_matches("printer.")
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
            .collect();
        let sec = if slug.is_empty() { format!("printer_{}", i + 1) } else { slug };
        out.push_str(&format!("[printer.{sec}]\n"));
        out.push_str(&format!("name = {}\n", e.name));
        out.push_str(&format!("role = {}\n", e.role));
        out.push_str(&format!("station = {}\n", e.station_code));
        out.push_str(&format!("connection = {}\n", e.connection_type));
        if let Some(ref h) = e.host {
            out.push_str(&format!("host = {h}\n"));
        }
        out.push_str(&format!("port = {}\n", e.port));
        out.push_str(&format!("paper_width = {}\n", e.paper_width));
        out.push_str(&format!("auto_cut = {}\n", e.auto_cut));
        out.push_str(&format!("cash_drawer = {}\n", e.cash_drawer));
        out.push_str(&format!("fallback_to_master = {}\n", e.fallback_to_master));
        out.push_str(&format!("active = {}\n\n", e.is_active));
    }
    out
}

/// Sync printers from server `d.conf` file into PostgreSQL `printers` table for `outlet_id`.
pub async fn sync_dconf_to_db(pool: &PgPool, path: &str, outlet_id: Uuid) -> Result<usize, String> {
    let p = std::path::Path::new(path);
    if !p.exists() {
        return Ok(0);
    }
    let content = std::fs::read_to_string(p)
        .map_err(|e| format!("Gagal membaca d.conf ({path}): {e}"))?;
    let entries = parse_dconf(&content)?;
    if entries.is_empty() {
        return Ok(0);
    }

    let mut tx = pool.begin().await.map_err(|e| format!("DB begin error: {e}"))?;
    let mut synced = 0usize;
    for entry in &entries {
        let existing_id: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM printers WHERE outlet_id = $1 AND LOWER(name) = LOWER($2) LIMIT 1",
        )
        .bind(outlet_id)
        .bind(&entry.name)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| format!("DB query error: {e}"))?;

        if let Some(id) = existing_id {
            if entry.role == "MASTER" && entry.is_active {
                let conflict: Option<Uuid> = sqlx::query_scalar(
                    "SELECT id FROM printers WHERE outlet_id = $1 AND role = 'MASTER' AND is_active = TRUE AND id <> $2 LIMIT 1",
                )
                .bind(outlet_id)
                .bind(id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(|e| format!("DB query error: {e}"))?;
                if conflict.is_some() {
                    sqlx::query("UPDATE printers SET is_active = FALSE, updated_at = NOW() WHERE outlet_id = $1 AND role = 'MASTER' AND id <> $2")
                        .bind(outlet_id)
                        .bind(id)
                        .execute(&mut *tx)
                        .await
                        .map_err(|e| format!("DB update error: {e}"))?;
                }
            }
            sqlx::query(
                r#"
                UPDATE printers
                SET name = $2, role = $3, station_code = $4, connection_type = $5,
                    host = $6, port = $7, paper_width = $8, auto_cut = $9,
                    cash_drawer = $10, fallback_to_master = $11, is_active = $12,
                    updated_at = NOW()
                WHERE id = $1
                "#,
            )
            .bind(id)
            .bind(&entry.name)
            .bind(&entry.role)
            .bind(&entry.station_code)
            .bind(&entry.connection_type)
            .bind(&entry.host)
            .bind(entry.port)
            .bind(entry.paper_width)
            .bind(entry.auto_cut)
            .bind(entry.cash_drawer)
            .bind(entry.fallback_to_master)
            .bind(entry.is_active)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("DB update error: {e}"))?;
        } else {
            if entry.role == "MASTER" && entry.is_active {
                sqlx::query("UPDATE printers SET is_active = FALSE, updated_at = NOW() WHERE outlet_id = $1 AND role = 'MASTER'")
                    .bind(outlet_id)
                    .execute(&mut *tx)
                    .await
                    .map_err(|e| format!("DB update error: {e}"))?;
            }
            sqlx::query(
                r#"
                INSERT INTO printers (
                    outlet_id, name, role, station_code, connection_type,
                    host, port, paper_width, auto_cut, cash_drawer,
                    fallback_to_master, is_active
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
                "#,
            )
            .bind(outlet_id)
            .bind(&entry.name)
            .bind(&entry.role)
            .bind(&entry.station_code)
            .bind(&entry.connection_type)
            .bind(&entry.host)
            .bind(entry.port)
            .bind(entry.paper_width)
            .bind(entry.auto_cut)
            .bind(entry.cash_drawer)
            .bind(entry.fallback_to_master)
            .bind(entry.is_active)
            .execute(&mut *tx)
            .await
            .map_err(|e| format!("DB insert error: {e}"))?;
        }
        synced += 1;
    }

    tx.commit().await.map_err(|e| format!("DB commit error: {e}"))?;
    Ok(synced)
}

/// Export outlet printers from PostgreSQL into `d.conf` text and best-effort persist to `path` on server.
pub async fn export_db_to_dconf(pool: &PgPool, path: &str, outlet_id: Uuid) -> Result<String, String> {
    let rows = sqlx::query(
        r#"
        SELECT name, role, station_code, connection_type, host, port,
               paper_width, auto_cut, cash_drawer, fallback_to_master, is_active
        FROM printers
        WHERE outlet_id = $1
        ORDER BY CASE WHEN role = 'MASTER' THEN 0 ELSE 1 END, station_code, name
        "#,
    )
    .bind(outlet_id)
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Gagal membaca daftar printer: {e}"))?;

    let entries: Vec<DconfPrinterEntry> = rows
        .into_iter()
        .map(|r| {
            let name: String = r.get("name");
            let section = format!(
                "printer.{}",
                name.chars()
                    .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
                    .collect::<String>()
            );
            DconfPrinterEntry {
                section,
                name,
                role: r.get("role"),
                station_code: r.get("station_code"),
                connection_type: r.get("connection_type"),
                host: r.get("host"),
                port: r.get("port"),
                paper_width: r.get("paper_width"),
                auto_cut: r.get("auto_cut"),
                cash_drawer: r.get("cash_drawer"),
                fallback_to_master: r.get("fallback_to_master"),
                is_active: r.get("is_active"),
            }
        })
        .collect();

    let rendered = render_dconf(&entries);
    let p = std::path::Path::new(path);
    if let Some(parent) = p.parent() {
        if parent.exists() {
            if let Err(e) = std::fs::write(p, &rendered) {
                tracing::warn!(path = %path, error = %e, "Tidak dapat menulis d.conf ke disk server");
            }
        }
    }
    Ok(rendered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_escpos_text_strips_control_chars() {
        let dirty = "No sugar\x1B\x70\x00\x19\x7F — Extra\nIce";
        let clean = sanitize_escpos_text(dirty);
        assert!(!clean.contains('\x1B'));
        assert!(!clean.contains('\x00'));
        assert!(!clean.contains('\n'));
        assert!(clean.contains("No sugar"));
        assert!(clean.contains("Extra Ice"));
    }

    #[test]
    fn test_build_test_ticket_escpos_contains_init_and_cut() {
        let bytes = build_test_ticket_escpos(80, "Kasir Utama", "MASTER", "CASHIER", "admin", true);
        assert_eq!(&bytes[0..2], &[0x1B, 0x40]);
        assert!(bytes.ends_with(&[0x1D, 0x56, 0x42, 0x00]));
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("REVERSIDE POS"));
        assert!(text.contains("Kasir Utama"));
    }

    #[test]
    fn test_build_kitchen_ticket_escpos_formats_items_and_notes() {
        let payload = json!({
            "station_code": "KITCHEN",
            "ticket_number": "TKT-KITCHEN-1234",
            "order_number": "ORD-0001",
            "order_type": "ONLINE",
            "order_channel": "ONLINE_GOFOOD",
            "external_order_ref": "GF-12345",
            "actor_name": "Nadia Kasir",
            "ordered_at_wib": "17:00 WIB",
            "table_code": "A01",
            "items": [
                { "quantity": 2, "name": "Nasi Goreng", "modifiers": "Pedas", "notes": "Tanpa daun bawang" }
            ]
        });
        let bytes = build_kitchen_ticket_escpos(58, &payload, false);
        assert_eq!(&bytes[0..2], &[0x1B, 0x40]);
        assert!(!bytes.ends_with(&[0x1D, 0x56, 0x42, 0x00]));
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("KITCHEN"));
        assert!(text.contains("ORD-0001"));
        assert!(text.contains("ONLINE_GOFOOD"));
        assert!(text.contains("GF-12345"));
        assert!(text.contains("Nadia Kasir"));
        assert!(text.contains("17:00 WIB"));
        assert!(text.contains("A01"));
        assert!(text.contains("2x Nasi Goreng"));
        assert!(text.contains("+ Pedas"));
        assert!(text.contains("* Tanpa daun bawang"));
    }

    #[test]
    fn test_build_receipt_escpos_includes_totals_and_cash_drawer() {
        let payload = json!({
            "snapshot": {
                "outlet_name": "Kedai Test",
                "receipt_number": "RCP-20261225-ABC123",
                "order_number": "ORD-0099",
                "order_channel": "ONLINE_GRABFOOD",
                "external_order_ref": "GRB-7788",
                "cashier_name": "Nadia Kasir",
                "payment_method": "CASH",
                "items": [
                    { "quantity": 1, "name": "Kopi Susu", "line_total": "25000", "modifiers": ["Less Sugar"] }
                ],
                "subtotal": "25000",
                "discount_amount": "0",
                "loyalty_discount_amount": "0",
                "service_charge_amount": "0",
                "tax_amount": "2750",
                "total_amount": "27750",
                "tendered_amount": "50000",
                "change_amount": "22250",
                "footer": "Terima kasih!"
            }
        });
        let bytes = build_receipt_escpos(80, &payload, true, true);
        assert!(bytes.windows(5).any(|w| w == [0x1B, 0x70, 0x00, 0x19, 0xFA]));
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("Kedai Test"));
        assert!(text.contains("RCP-20261225-ABC123"));
        assert!(text.contains("ONLINE_GRABFOOD"));
        assert!(text.contains("GRB-7788"));
        assert!(text.contains("Nadia Kasir"));
        assert!(text.contains("Rp 27.750"));
        assert!(text.contains("Rp 22.250"));
        assert!(text.contains("Terima kasih!"));
    }

    #[test]
    fn test_build_receipt_escpos_skips_cash_drawer_for_qris() {
        let payload = json!({
            "snapshot": {
                "outlet_name": "Kedai Test",
                "receipt_number": "RCP-1",
                "order_number": "ORD-1",
                "payment_method": "QRIS",
                "items": [],
                "subtotal": "10000",
                "total_amount": "10000"
            }
        });
        let bytes = build_receipt_escpos(80, &payload, true, true);
        assert!(!bytes.windows(5).any(|w| w == [0x1B, 0x70, 0x00, 0x19, 0xFA]));
    }

    #[test]
    fn test_parse_and_render_dconf_roundtrip() {
        let sample = r#"
# Komentar d.conf
[printer.kasir_master]
name = Printer Kasir Utama
role = MASTER
station = CASHIER
connection = LAN
host = 192.168.1.50
port = 9100
paper_width = 80
auto_cut = true
cash_drawer = true
fallback_to_master = true
active = true

[printer.dapur]
name = Printer Dapur
role = SLAVE
station = KITCHEN
connection = LAN
host = 192.168.1.51
port = 9100
paper_width = 58
auto_cut = true
cash_drawer = false
fallback_to_master = true
active = true
"#;
        let entries = parse_dconf(sample).expect("valid d.conf");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].role, "MASTER");
        assert_eq!(entries[1].station_code, "KITCHEN");
        let rendered = render_dconf(&entries);
        let reparsed = parse_dconf(&rendered).expect("roundtrip parse");
        assert_eq!(reparsed.len(), 2);

        // Reject SSRF target inside d.conf
        let bad = sample.replace("192.168.1.50", "127.0.0.1");
        assert!(parse_dconf(&bad).is_err());
    }
}
