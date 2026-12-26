use crate::{
    auth::AuthUser,
    error::{AppError, AppResult},
    services::audit::write_audit,
    services::printing::{
        build_test_ticket_escpos, export_db_to_dconf, send_escpos_lan, sync_dconf_to_db,
    },
    AppState,
};
pub use crate::services::printing::validate_lan_printer_target;
use axum::{
    extract::{Path, State},
    routing::{get, post, put},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/printers", get(list_printers).post(create_printer))
        .route("/printers/jobs", get(list_print_jobs))
        .route("/printers/dconf", get(get_printer_dconf))
        .route("/printers/sync-dconf", post(sync_printer_dconf))
        .route(
            "/printers/:id",
            put(update_printer).delete(delete_printer),
        )
        .route("/printers/:id/test", post(test_printer))
}

#[derive(Deserialize)]
pub struct PrinterInput {
    pub name: String,
    pub role: String,
    pub station_code: String,
    pub connection_type: String,
    pub host: Option<String>,
    pub port: Option<i32>,
    pub paper_width: Option<i32>,
    pub auto_cut: Option<bool>,
    pub cash_drawer: Option<bool>,
    pub fallback_to_master: Option<bool>,
    pub is_active: Option<bool>,
}

/// Validate printer creation/update fields.
fn validate_printer_input(req: &PrinterInput) -> AppResult<(String, String, String, String, Option<String>, i32, i32)> {
    let name = req.name.trim().to_string();
    if name.is_empty() || name.len() > 80 {
        return Err(AppError::bad_request("Nama printer wajib diisi (maks 80 karakter)"));
    }
    let role = req.role.trim().to_uppercase();
    if !matches!(role.as_str(), "MASTER" | "SLAVE") {
        return Err(AppError::bad_request("role harus MASTER atau SLAVE"));
    }
    let station = req.station_code.trim().to_uppercase();
    if !matches!(station.as_str(), "CASHIER" | "KITCHEN" | "BAR" | "CHECKER") {
        return Err(AppError::bad_request("station_code harus CASHIER, KITCHEN, BAR, atau CHECKER"));
    }
    let conn = req.connection_type.trim().to_uppercase();
    if !matches!(conn.as_str(), "LAN" | "USB" | "BLUETOOTH" | "BROWSER") {
        return Err(AppError::bad_request("connection_type harus LAN, USB, BLUETOOTH, atau BROWSER"));
    }
    let host = req
        .host
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let port = req.port.unwrap_or(9100);
    if conn == "LAN" {
        let h = host
            .as_deref()
            .ok_or_else(|| AppError::bad_request("Printer LAN wajib mengisi IP"))?;
        validate_lan_printer_target(h, port)?;
    } else if !(1..=65535).contains(&port) {
        return Err(AppError::bad_request("port harus antara 1 dan 65535"));
    }
    let paper_width = req.paper_width.unwrap_or(80);
    if !matches!(paper_width, 58 | 80) {
        return Err(AppError::bad_request("paper_width harus 58 atau 80"));
    }
    Ok((name, role, station, conn, host, port, paper_width))
}

async fn list_printers(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Value>> {
    auth.require_any_permission(&["settings.manage", "order.view", "payment.view"])?;
    let rows = sqlx::query(
        r#"
        SELECT id, name, role, station_code, connection_type, host, port,
               paper_width, auto_cut, cash_drawer, fallback_to_master, is_active,
               created_at, updated_at
        FROM printers
        WHERE outlet_id = $1
        ORDER BY CASE WHEN role = 'MASTER' THEN 0 ELSE 1 END, station_code, name
        "#,
    )
    .bind(auth.outlet_id)
    .fetch_all(&state.pool)
    .await?;

    let items: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id"),
                "name": r.get::<String, _>("name"),
                "role": r.get::<String, _>("role"),
                "station_code": r.get::<String, _>("station_code"),
                "connection_type": r.get::<String, _>("connection_type"),
                "host": r.get::<Option<String>, _>("host"),
                "port": r.get::<i32, _>("port"),
                "paper_width": r.get::<i32, _>("paper_width"),
                "auto_cut": r.get::<bool, _>("auto_cut"),
                "cash_drawer": r.get::<bool, _>("cash_drawer"),
                "fallback_to_master": r.get::<bool, _>("fallback_to_master"),
                "is_active": r.get::<bool, _>("is_active"),
                "created_at": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
                "updated_at": r.get::<DateTime<Utc>, _>("updated_at").to_rfc3339(),
            })
        })
        .collect();

    Ok(Json(json!({ "data": items })))
}

async fn create_printer(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<PrinterInput>,
) -> AppResult<Json<Value>> {
    auth.require_permission("settings.manage")?;
    let (name, role, station, conn, host, port, paper_width) = validate_printer_input(&req)?;
    let auto_cut = req.auto_cut.unwrap_or(true);
    let cash_drawer = req.cash_drawer.unwrap_or(role == "MASTER");
    let fallback = req.fallback_to_master.unwrap_or(role == "SLAVE");
    let is_active = req.is_active.unwrap_or(true);

    let id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO printers
            (outlet_id, name, role, station_code, connection_type, host, port,
             paper_width, auto_cut, cash_drawer, fallback_to_master, is_active)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
        RETURNING id
        "#,
    )
    .bind(auth.outlet_id)
    .bind(&name)
    .bind(&role)
    .bind(&station)
    .bind(&conn)
    .bind(host.as_deref())
    .bind(port)
    .bind(paper_width)
    .bind(auto_cut)
    .bind(cash_drawer)
    .bind(fallback)
    .bind(is_active)
    .fetch_one(&state.pool)
    .await
    .map_err(|e| {
        if e.to_string().contains("idx_printers_one_active_master") {
            AppError::conflict("Outlet sudah memiliki 1 printer MASTER aktif. Nonaktifkan atau ubah ke SLAVE terlebih dahulu.")
        } else {
            AppError::from(e)
        }
    })?;

    write_audit(
        &state.pool,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "PRINTER_CREATED",
        "printers",
        Some(&id.to_string()),
        "SUCCESS",
        None,
        Some(json!({ "name": name, "role": role, "station_code": station, "connection_type": conn, "host": host, "port": port })),
    )
    .await?;

    let _ = export_db_to_dconf(&state.pool, &state.config.printer_dconf_path, auth.outlet_id).await;

    Ok(Json(json!({
        "id": id,
        "name": name,
        "role": role,
        "station_code": station,
        "connection_type": conn,
        "host": host,
        "port": port,
        "paper_width": paper_width,
        "auto_cut": auto_cut,
        "cash_drawer": cash_drawer,
        "fallback_to_master": fallback,
        "is_active": is_active,
    })))
}

async fn update_printer(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<PrinterInput>,
) -> AppResult<Json<Value>> {
    auth.require_permission("settings.manage")?;
    let (name, role, station, conn, host, port, paper_width) = validate_printer_input(&req)?;
    let auto_cut = req.auto_cut.unwrap_or(true);
    let cash_drawer = req.cash_drawer.unwrap_or(false);
    let fallback = req.fallback_to_master.unwrap_or(role == "SLAVE");
    let is_active = req.is_active.unwrap_or(true);

    let updated = sqlx::query(
        r#"
        UPDATE printers
        SET name = $3, role = $4, station_code = $5, connection_type = $6,
            host = $7, port = $8, paper_width = $9, auto_cut = $10,
            cash_drawer = $11, fallback_to_master = $12, is_active = $13,
            updated_at = NOW()
        WHERE id = $1 AND outlet_id = $2
        "#,
    )
    .bind(id)
    .bind(auth.outlet_id)
    .bind(&name)
    .bind(&role)
    .bind(&station)
    .bind(&conn)
    .bind(host.as_deref())
    .bind(port)
    .bind(paper_width)
    .bind(auto_cut)
    .bind(cash_drawer)
    .bind(fallback)
    .bind(is_active)
    .execute(&state.pool)
    .await
    .map_err(|e| {
        if e.to_string().contains("idx_printers_one_active_master") {
            AppError::conflict("Outlet sudah memiliki 1 printer MASTER aktif.")
        } else {
            AppError::from(e)
        }
    })?;

    if updated.rows_affected() == 0 {
        return Err(AppError::not_found("Printer tidak ditemukan"));
    }

    write_audit(
        &state.pool,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "PRINTER_UPDATED",
        "printers",
        Some(&id.to_string()),
        "SUCCESS",
        None,
        Some(json!({ "name": name, "role": role, "station_code": station, "connection_type": conn, "host": host, "port": port, "is_active": is_active })),
    )
    .await?;

    let _ = export_db_to_dconf(&state.pool, &state.config.printer_dconf_path, auth.outlet_id).await;

    Ok(Json(json!({ "ok": true, "id": id })))
}

async fn delete_printer(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    auth.require_permission("settings.manage")?;
    let res = sqlx::query("DELETE FROM printers WHERE id = $1 AND outlet_id = $2")
        .bind(id)
        .bind(auth.outlet_id)
        .execute(&state.pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Printer tidak ditemukan"));
    }

    write_audit(
        &state.pool,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "PRINTER_DELETED",
        "printers",
        Some(&id.to_string()),
        "SUCCESS",
        None,
        None,
    )
    .await?;

    let _ = export_db_to_dconf(&state.pool, &state.config.printer_dconf_path, auth.outlet_id).await;

    Ok(Json(json!({ "ok": true, "id": id })))
}

async fn get_printer_dconf(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Value>> {
    auth.require_permission("settings.manage")?;
    let content = export_db_to_dconf(&state.pool, &state.config.printer_dconf_path, auth.outlet_id)
        .await
        .map_err(AppError::Internal)?;
    Ok(Json(json!({
        "path": state.config.printer_dconf_path,
        "content": content,
    })))
}

async fn sync_printer_dconf(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Value>> {
    auth.require_permission("settings.manage")?;
    let synced = sync_dconf_to_db(&state.pool, &state.config.printer_dconf_path, auth.outlet_id)
        .await
        .map_err(AppError::bad_request)?;
    write_audit(
        &state.pool,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "PRINTER_DCONF_SYNCED",
        "printers",
        None,
        "SUCCESS",
        None,
        Some(json!({ "synced": synced, "path": state.config.printer_dconf_path })),
    )
    .await?;
    Ok(Json(json!({
        "ok": true,
        "synced": synced,
        "path": state.config.printer_dconf_path,
    })))
}

async fn test_printer(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    auth.require_permission("settings.manage")?;
    let row = sqlx::query(
        r#"
        SELECT id, name, role, station_code, connection_type, host, port, paper_width, auto_cut, fallback_to_master
        FROM printers
        WHERE id = $1 AND outlet_id = $2
        "#,
    )
    .bind(id)
    .bind(auth.outlet_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::not_found("Printer tidak ditemukan"))?;

    let name: String = row.get("name");
    let role: String = row.get("role");
    let station: String = row.get("station_code");
    let conn: String = row.get("connection_type");
    let host: Option<String> = row.get("host");
    let port: i32 = row.get("port");
    let paper_width: i32 = row.get("paper_width");
    let auto_cut: bool = row.get("auto_cut");
    let fallback: bool = row.get("fallback_to_master");

    let payload = json!({
        "title": "TEST PRINT — Reverside POS",
        "printer_name": name,
        "role": role,
        "station": station,
        "connection": conn,
        "tested_by": auth.username,
    });

    // Defense-in-depth: validate LAN target & send real ESC/POS bytes.
    let (status, last_error): (&str, Option<String>) = if conn == "LAN" {
        let _ = validate_lan_printer_target(host.as_deref().unwrap_or_default(), port)?;
        let bytes = build_test_ticket_escpos(
            paper_width,
            &name,
            &role,
            &station,
            &auth.username,
            auto_cut,
        );
        match send_escpos_lan(host.as_deref().unwrap_or_default(), port, &bytes).await {
            Ok(()) => ("SENT", None),
            Err(err) => ("FAILED", Some(err)),
        }
    } else {
        ("QUEUED", None)
    };

    let mut final_status = status.to_string();
    let mut fallback_job_id: Option<Uuid> = None;
    let mut fallback_master_name: Option<String> = None;

    if status == "FAILED" && role == "SLAVE" && fallback {
        let master = sqlx::query(
            "SELECT id, name FROM printers WHERE outlet_id = $1 AND role = 'MASTER' AND is_active = true LIMIT 1",
        )
        .bind(auth.outlet_id)
        .fetch_optional(&state.pool)
        .await?;

        if let Some(m) = master {
            let m_id: Uuid = m.get("id");
            let m_name: String = m.get("name");
            final_status = "FALLBACK_MASTER".to_string();
            let fallback_id: Uuid = sqlx::query_scalar(
                r#"
                INSERT INTO print_jobs
                    (outlet_id, printer_id, target_role, station_code, job_type, payload, status, last_error, processed_at)
                VALUES ($1, $2, 'MASTER', $3, 'TEST', $4, 'QUEUED', $5, NULL)
                RETURNING id
                "#,
            )
            .bind(auth.outlet_id)
            .bind(m_id)
            .bind(&station)
            .bind(json!({
                "title": "FALLBACK TEST PRINT — Reverside POS",
                "printer_name": m_name,
                "role": "MASTER",
                "station": station,
                "tested_by": auth.username,
                "origin_slave": name,
                "origin_station": station,
                "routed_to_master": m_name,
            }))
            .bind(last_error.as_deref())
            .fetch_one(&state.pool)
            .await?;
            fallback_job_id = Some(fallback_id);
            fallback_master_name = Some(m_name);
        }
    }

    let job_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO print_jobs
            (outlet_id, printer_id, target_role, station_code, job_type, payload, status, last_error, processed_at)
        VALUES ($1, $2, $3, $4, 'TEST', $5, $6, $7, NOW())
        RETURNING id
        "#,
    )
    .bind(auth.outlet_id)
    .bind(id)
    .bind(&role)
    .bind(&station)
    .bind(&payload)
    .bind(&final_status)
    .bind(last_error.as_deref())
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(json!({
        "job_id": job_id,
        "status": final_status,
        "last_error": last_error,
        "fallback_job_id": fallback_job_id,
        "fallback_master_name": fallback_master_name,
    })))
}

async fn list_print_jobs(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Value>> {
    auth.require_any_permission(&["settings.manage", "order.view", "payment.view"])?;
    let rows = sqlx::query(
        r#"
        SELECT j.id, j.printer_id, p.name AS printer_name, j.target_role, j.station_code,
               j.job_type, j.status, j.last_error, j.created_at, j.processed_at
        FROM print_jobs j
        LEFT JOIN printers p ON p.id = j.printer_id
        WHERE j.outlet_id = $1
        ORDER BY j.created_at DESC
        LIMIT 50
        "#,
    )
    .bind(auth.outlet_id)
    .fetch_all(&state.pool)
    .await?;

    let items: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id"),
                "printer_id": r.get::<Option<Uuid>, _>("printer_id"),
                "printer_name": r.get::<Option<String>, _>("printer_name"),
                "target_role": r.get::<String, _>("target_role"),
                "station_code": r.get::<String, _>("station_code"),
                "job_type": r.get::<String, _>("job_type"),
                "status": r.get::<String, _>("status"),
                "last_error": r.get::<Option<String>, _>("last_error"),
                "created_at": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
                "processed_at": r.get::<Option<DateTime<Utc>>, _>("processed_at").map(|d| d.to_rfc3339()),
            })
        })
        .collect();

    Ok(Json(json!({ "data": items })))
}

#[cfg(test)]
mod tests {
    use super::validate_lan_printer_target;

    #[test]
    fn test_validate_lan_printer_allows_valid_lan_ip_and_escpos_ports() {
        assert!(validate_lan_printer_target("192.168.1.50", 9100).is_ok());
        assert!(validate_lan_printer_target("10.0.0.15", 9101).is_ok());
        assert!(validate_lan_printer_target("172.16.0.20", 9102).is_ok());
    }

    #[test]
    fn test_validate_lan_printer_blocks_ssrf_targets() {
        assert!(validate_lan_printer_target("127.0.0.1", 9100).is_err());
        assert!(validate_lan_printer_target("::1", 9100).is_err());
        assert!(validate_lan_printer_target("0.0.0.0", 9100).is_err());
        assert!(validate_lan_printer_target("169.254.169.254", 9100).is_err());
        assert!(validate_lan_printer_target("postgres", 5432).is_err());
        assert!(validate_lan_printer_target("pos-gowa-sandbox", 3000).is_err());
        assert!(validate_lan_printer_target("192.168.1.50", 5432).is_err());
        assert!(validate_lan_printer_target("192.168.1.50", 8080).is_err());
    }
}
