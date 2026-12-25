use crate::auth::{hash_password, AuthUser};
use crate::error::{AppError, AppResult};
use crate::services::audit::write_audit;
use crate::AppState;
use axum::{
    extract::{Path, State},
    routing::{get, patch, post, put},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::Row;
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/users", get(list_users).post(create_user))
        .route("/users/:id", patch(update_user))
        .route("/users/:id/roles", put(assign_roles))
        .route("/roles", get(list_roles))
        .route("/roles/:id/permissions", put(update_role_permissions))
        .route("/permissions", get(list_permissions))
        .route("/employees", get(list_employees))
        .route("/users/:id/reset-password", post(reset_password))
}

#[derive(Serialize)]
pub struct UserDto {
    pub id: Uuid,
    pub username: String,
    pub email: Option<String>,
    pub full_name: String,
    pub is_active: bool,
    pub roles: Vec<String>,
    pub last_login_at: Option<String>,
}

async fn list_users(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<Vec<UserDto>>> {
    auth.require_permission("user.manage")?;
    let rows = sqlx::query(
        r#"
        SELECT u.id, u.username, u.email, u.full_name, u.is_active, u.last_login_at,
               COALESCE(ARRAY_AGG(r.code ORDER BY r.code) FILTER (WHERE r.code IS NOT NULL), '{}') AS roles
        FROM users u
        LEFT JOIN user_roles ur ON ur.user_id = u.id
        LEFT JOIN roles r ON r.id = ur.role_id
        WHERE u.outlet_id = $1
        GROUP BY u.id
        ORDER BY u.username
        "#,
    )
    .bind(auth.outlet_id)
    .fetch_all(&state.pool)
    .await?;

    let result = rows
        .into_iter()
        .map(|r| UserDto {
            id: r.get("id"),
            username: r.get("username"),
            email: r.get("email"),
            full_name: r.get("full_name"),
            is_active: r.get("is_active"),
            roles: r.get("roles"),
            last_login_at: r
                .get::<Option<chrono::DateTime<chrono::Utc>>, _>("last_login_at")
                .map(|d| d.to_rfc3339()),
        })
        .collect();
    Ok(Json(result))
}

#[derive(Deserialize)]
pub struct CreateUserReq {
    pub username: String,
    pub full_name: String,
    pub email: Option<String>,
    pub password: String,
    pub role_codes: Vec<String>,
}

async fn create_user(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateUserReq>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("user.manage")?;
    if let Err(retry) = state.admin_limiter.check(&format!("admin:{}", auth.user_id)) {
        return Err(AppError::too_many_requests(
            format!("Terlalu banyak aksi administratif. Coba lagi dalam {retry} detik."),
            retry,
        ));
    }
    if req.username.trim().len() < 3 || req.password.len() < 8 {
        return Err(AppError::bad_request(
            "Username minimal 3 karakter dan password minimal 8 karakter",
        ));
    }

    let pw_hash = hash_password(&req.password)?;
    let mut tx = state.pool.begin().await?;
    let user_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO users (outlet_id, username, email, full_name, password_hash)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id
        "#,
    )
    .bind(auth.outlet_id)
    .bind(req.username.trim())
    .bind(req.email.as_deref().filter(|s| !s.is_empty()))
    .bind(req.full_name.trim())
    .bind(&pw_hash)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| AppError::conflict(format!("Username atau email sudah digunakan: {e}")))?;

    for code in &req.role_codes {
        if let Some(rid) = sqlx::query_scalar::<_, Uuid>("SELECT id FROM roles WHERE code = $1")
            .bind(code)
            .fetch_optional(&mut *tx)
            .await?
        {
            sqlx::query("INSERT INTO user_roles (user_id, role_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
                .bind(user_id)
                .bind(rid)
                .execute(&mut *tx)
                .await?;
        }
    }

    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "user.create",
        "USER",
        Some(&user_id.to_string()),
        "SUCCESS",
        None,
        Some(json!({ "username": req.username, "roles": req.role_codes })),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(json!({ "id": user_id })))
}

#[derive(Deserialize)]
pub struct UpdateUserReq {
    pub full_name: Option<String>,
    pub email: Option<String>,
    pub is_active: Option<bool>,
}

async fn update_user(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateUserReq>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("user.manage")?;
    let mut tx = state.pool.begin().await?;
    let exists: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM users WHERE id = $1 AND outlet_id = $2")
            .bind(id)
            .bind(auth.outlet_id)
            .fetch_optional(&mut *tx)
            .await?;
    if exists.is_none() {
        return Err(AppError::not_found("Pengguna tidak ditemukan pada outlet ini"));
    }
    if let Some(name) = req.full_name {
        sqlx::query("UPDATE users SET full_name = $2, updated_at = NOW() WHERE id = $1 AND outlet_id = $3")
            .bind(id)
            .bind(name.trim())
            .bind(auth.outlet_id)
            .execute(&mut *tx)
            .await?;
    }
    if let Some(email) = req.email {
        sqlx::query("UPDATE users SET email = $2, updated_at = NOW() WHERE id = $1 AND outlet_id = $3")
            .bind(id)
            .bind(if email.trim().is_empty() { None } else { Some(email.trim().to_string()) })
            .bind(auth.outlet_id)
            .execute(&mut *tx)
            .await?;
    }
    if let Some(active) = req.is_active {
        if !active && id == auth.user_id {
            return Err(AppError::bad_request("Tidak dapat menonaktifkan akun sendiri"));
        }
        sqlx::query("UPDATE users SET is_active = $2, updated_at = NOW() WHERE id = $1 AND outlet_id = $3")
            .bind(id)
            .bind(active)
            .bind(auth.outlet_id)
            .execute(&mut *tx)
            .await?;
        if !active {
            sqlx::query("UPDATE sessions SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL")
                .bind(id)
                .execute(&mut *tx)
                .await?;
        }
    }

    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "user.update",
        "USER",
        Some(&id.to_string()),
        "SUCCESS",
        None,
        Some(json!({ "is_active": req.is_active })),
    )
    .await?;

    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct AssignRolesReq {
    pub role_codes: Vec<String>,
}

async fn assign_roles(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<AssignRolesReq>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("user.manage")?;
    let mut tx = state.pool.begin().await?;
    let exists: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM users WHERE id = $1 AND outlet_id = $2")
            .bind(id)
            .bind(auth.outlet_id)
            .fetch_optional(&mut *tx)
            .await?;
    if exists.is_none() {
        return Err(AppError::not_found("Pengguna tidak ditemukan pada outlet ini"));
    }
    sqlx::query("DELETE FROM user_roles WHERE user_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    for code in &req.role_codes {
        if let Some(rid) = sqlx::query_scalar::<_, Uuid>("SELECT id FROM roles WHERE code = $1")
            .bind(code)
            .fetch_optional(&mut *tx)
            .await?
        {
            sqlx::query("INSERT INTO user_roles (user_id, role_id) VALUES ($1, $2)")
                .bind(id)
                .bind(rid)
                .execute(&mut *tx)
                .await?;
        }
    }
    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "user.assign_roles",
        "USER",
        Some(&id.to_string()),
        "SUCCESS",
        None,
        Some(json!({ "roles": req.role_codes })),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct ResetPasswordReq {
    pub new_password: String,
}

async fn reset_password(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<ResetPasswordReq>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("user.manage")?;
    if let Err(retry) = state.admin_limiter.check(&format!("admin:{}", auth.user_id)) {
        return Err(AppError::too_many_requests(
            format!("Terlalu banyak aksi reset password. Coba lagi dalam {retry} detik."),
            retry,
        ));
    }
    if req.new_password.len() < 8 {
        return Err(AppError::bad_request("Password minimal 8 karakter"));
    }
    let hash = hash_password(&req.new_password)?;
    let mut tx = state.pool.begin().await?;
    let updated = sqlx::query(
        "UPDATE users SET password_hash = $2, updated_at = NOW() WHERE id = $1 AND outlet_id = $3",
    )
    .bind(id)
    .bind(&hash)
    .bind(auth.outlet_id)
    .execute(&mut *tx)
    .await?;
    if updated.rows_affected() == 0 {
        return Err(AppError::not_found("Pengguna tidak ditemukan pada outlet ini"));
    }
    sqlx::query("UPDATE sessions SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "user.reset_password",
        "USER",
        Some(&id.to_string()),
        "SUCCESS",
        None,
        None,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Serialize)]
pub struct RoleDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub permissions: Vec<String>,
}

async fn list_roles(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<Vec<RoleDto>>> {
    auth.require_permission("user.manage")?;
    let rows = sqlx::query(
        r#"
        SELECT r.id, r.code, r.name, r.description,
               COALESCE(ARRAY_AGG(p.code ORDER BY p.code) FILTER (WHERE p.code IS NOT NULL), '{}') AS perms
        FROM roles r
        LEFT JOIN role_permissions rp ON rp.role_id = r.id
        LEFT JOIN permissions p ON p.id = rp.permission_id
        GROUP BY r.id
        ORDER BY r.code
        "#,
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| RoleDto {
                id: r.get("id"),
                code: r.get("code"),
                name: r.get("name"),
                description: r.get("description"),
                permissions: r.get("perms"),
            })
            .collect(),
    ))
}

#[derive(Deserialize)]
pub struct UpdateRolePermsReq {
    pub permission_codes: Vec<String>,
}

async fn update_role_permissions(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateRolePermsReq>,
) -> AppResult<Json<serde_json::Value>> {
    auth.require_permission("user.manage")?;
    if let Err(retry) = state.admin_limiter.check(&format!("admin:{}", auth.user_id)) {
        return Err(AppError::too_many_requests(
            format!("Terlalu banyak perubahan izin. Coba lagi dalam {retry} detik."),
            retry,
        ));
    }
    let mut tx = state.pool.begin().await?;
    sqlx::query("DELETE FROM role_permissions WHERE role_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    for code in &req.permission_codes {
        if let Some(pid) =
            sqlx::query_scalar::<_, Uuid>("SELECT id FROM permissions WHERE code = $1")
                .bind(code)
                .fetch_optional(&mut *tx)
                .await?
        {
            sqlx::query("INSERT INTO role_permissions (role_id, permission_id) VALUES ($1, $2)")
                .bind(id)
                .bind(pid)
                .execute(&mut *tx)
                .await?;
        }
    }
    write_audit(
        &mut *tx,
        Some(auth.outlet_id),
        Some(auth.user_id),
        Some(&auth.username),
        "role.update_permissions",
        "ROLE",
        Some(&id.to_string()),
        "SUCCESS",
        None,
        Some(json!({ "count": req.permission_codes.len() })),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

async fn list_permissions(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<serde_json::Value>>> {
    auth.require_permission("user.manage")?;
    let rows = sqlx::query("SELECT id, code, module, description FROM permissions ORDER BY module, code")
        .fetch_all(&state.pool)
        .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| {
                json!({
                    "id": r.get::<Uuid, _>("id"),
                    "code": r.get::<String, _>("code"),
                    "module": r.get::<String, _>("module"),
                    "description": r.get::<String, _>("description"),
                })
            })
            .collect(),
    ))
}

async fn list_employees(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<serde_json::Value>>> {
    auth.require_any_permission(&["user.manage", "shift.view", "order.view"])?;
    let rows = sqlx::query(
        "SELECT id, user_id, employee_code, full_name, position, phone, employment_status FROM employees ORDER BY employee_code",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| {
                json!({
                    "id": r.get::<Uuid, _>("id"),
                    "user_id": r.get::<Option<Uuid>, _>("user_id"),
                    "employee_code": r.get::<String, _>("employee_code"),
                    "full_name": r.get::<String, _>("full_name"),
                    "position": r.get::<String, _>("position"),
                    "phone": r.get::<Option<String>, _>("phone"),
                    "employment_status": r.get::<String, _>("employment_status"),
                })
            })
            .collect(),
    ))
}
