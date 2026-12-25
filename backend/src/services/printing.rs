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
}
