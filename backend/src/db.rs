use crate::auth::{hash_password, DEFAULT_OUTLET_ID};
use sqlx::{postgres::PgPoolOptions, PgPool};
use uuid::Uuid;

/// Connect runtime PostgreSQL pool without running DDL migrations (least-privilege runtime).
pub async fn connect_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(15)
        .connect(database_url)
        .await
}

/// Run SQLx migrations using a dedicated migration role/URL.
pub async fn run_migrations(database_url: &str) -> Result<(), sqlx::Error> {
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(database_url)
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(())
}

pub async fn connect_and_migrate(database_url: &str, enable_dev_seed: bool) -> Result<PgPool, sqlx::Error> {
    run_migrations(database_url).await?;
    let pool = connect_pool(database_url).await?;

    if enable_dev_seed {
        seed_dev_data(&pool).await?;
        seed_dev_users(&pool).await?;
    }

    Ok(pool)
}

/// Seed optional development demo data (outlet profile, dining areas, tables, menu, stock, recipes, customers).
/// Strictly skipped when ENABLE_DEV_SEED=false so clean production installs start empty.
pub async fn seed_dev_data(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(include_str!("../seeds/dev_demo_data.sql"))
        .execute(pool)
        .await?;
    Ok(())
}

/// Seed development accounts with valid Argon2id hashes generated at runtime.
/// Default dev password for all demo accounts: `demo1234` (documented in README; change immediately for production!).
pub async fn seed_dev_users(pool: &PgPool) -> Result<(), sqlx::Error> {
    let outlet_id = Uuid::parse_str(DEFAULT_OUTLET_ID).expect("valid default outlet uuid");
    let demo_users: Vec<(&str, &str, &str, &str, &str)> = vec![
        ("admin", "admin@kopisenja.local", "Budi Admin", "SUPER_ADMIN", "EMP-001"),
        ("owner", "owner@kopisenja.local", "Siti Owner", "OWNER", "EMP-002"),
        ("manager", "manager@kopisenja.local", "Deni Manager", "MANAGER", "EMP-003"),
        ("kasir", "kasir@kopisenja.local", "Nadia Kasir", "CASHIER", "EMP-004"),
        ("waiter", "waiter@kopisenja.local", "Rizky Pelayan", "WAITER", "EMP-005"),
        ("kitchen", "kitchen@kopisenja.local", "Chef Hendra", "KITCHEN", "EMP-006"),
        ("bar", "bar@kopisenja.local", "Tama Barista", "BAR", "EMP-007"),
        ("inventory", "inventory@kopisenja.local", "Lina Gudang", "INVENTORY", "EMP-008"),
    ];

    for (username, email, full_name, role_code, emp_code) in demo_users {
        let existing: Option<Uuid> = sqlx::query_scalar("SELECT id FROM users WHERE username = $1")
            .bind(username)
            .fetch_optional(pool)
            .await?;

        let user_id = if let Some(id) = existing {
            id
        } else {
            let pw_hash = hash_password("demo1234").expect("argon2 hash");
            let id: Uuid = sqlx::query_scalar(
                r#"
                INSERT INTO users (outlet_id, username, email, full_name, password_hash)
                VALUES ($1, $2, $3, $4, $5)
                RETURNING id
                "#,
            )
            .bind(outlet_id)
            .bind(username)
            .bind(email)
            .bind(full_name)
            .bind(pw_hash)
            .fetch_one(pool)
            .await?;
            id
        };

        let role_id: Option<Uuid> = sqlx::query_scalar("SELECT id FROM roles WHERE code = $1")
            .bind(role_code)
            .fetch_optional(pool)
            .await?;

        if let Some(rid) = role_id {
            sqlx::query(
                "INSERT INTO user_roles (user_id, role_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            )
            .bind(user_id)
            .bind(rid)
            .execute(pool)
            .await?;
        }

        sqlx::query(
            r#"
            INSERT INTO employees (outlet_id, user_id, employee_code, full_name, position)
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (employee_code) DO NOTHING
            "#,
        )
        .bind(outlet_id)
        .bind(user_id)
        .bind(emp_code)
        .bind(full_name)
        .bind(role_code)
        .execute(pool)
        .await?;
    }

    Ok(())
}
