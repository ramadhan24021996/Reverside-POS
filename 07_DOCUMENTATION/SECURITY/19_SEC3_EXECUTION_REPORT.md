# 19 — PHASE SEC-3 EXECUTION REPORT

**Tanggal:** `2026-12-23`  
**Backup & Rollback:** `/home/rama/backups/pos-sec3-20261223_092448/` (`pos_pre_sec3.dump`, `sha256`, `pg_roles_pre_sec3.txt`, compose `.bak`, tag `pos-backend:pre-sec3` & `pos-frontend:pre-sec3`).  
**Integritas `pos_cafe_resto`:** Identik (`orders=8 | payments=7 | receipts=6 | outbox=5`).

---

## Ringkasan Implementasi

1. **`POS-SEC-001` — Pemisahan Role Database (`pos_app` & `pos_migrator`)**
   - PostgreSQL 16 melarang pencabutan atribut `SUPERUSER` dari bootstrap user (`pos_user`, `oid=10`). Solusi bersih yang diterapkan:
     - **`pos_app`** (`LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS`) sebagai role runtime backend (`DATABASE_URL` di `.env` mode `600`).
     - **`pos_migrator`** (`LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS`) sebagai role khusus migrasi (`MIGRATION_DATABASE_URL` + flag `--migrate-only`).
     - `RUN_MIGRATIONS_ON_STARTUP=false` di runtime container.
   - **Verifikasi:**
     - Uji isolasi di `pos_sec3_migtest` + aktif `pos_cafe_resto`: `CREATE TABLE` & `DELETE FROM _sqlx_migrations` oleh `pos_app` ditolak (`permission denied`).
     - `pg_stat_activity`: koneksi backend berjalan sebagai `pos_app|3`.
     - `docker exec pos-backend /app/pos-backend --migrate-only` sukses keluar dengan kode `0`.

2. **`POS-SEC-003` — Rate Limiting (`payments.rs` & `ws.rs`)**
   - Ditambahkan 4 limiter di `AppState` (`config.rs`, `lib.rs`, `main.rs`) menggunakan `RateLimiter` internal (tanpa dependency baru):
     - `payment_write_limiter` (`30/60s` per `outlet_id:user_id`): `pay_cash`, `create_qris_payment`, `initiate_electronic`, `expire_payment`, `refund_payment`.
     - `payment_read_limiter` (`120/60s` per `outlet_id:user_id`): `get_payment_status`, `check_payment_status`.
     - `sse_ticket_limiter` (`20/60s` per `outlet_id:user_id`): `POST /api/v1/events/ticket`.
     - `webhook_limiter` (`120/60s` per `client_ip`): `midtrans_webhook`, `payment_webhook`.
   - **Verifikasi:** `POST /api/v1/events/ticket` 21x → `20× HTTP 200`, ke-21 → **`HTTP 429`** dengan header **`Retry-After: 59`**.
   - **Rust Unit Tests:** `cargo test --lib --locked` → **`43 passed; 0 failed`**, `cargo check --bins --locked` → Exit `0`.

3. **`POS-SEC-002` & `POS-SEC-004` — Hardening Container (`pos-gowa-sandbox` & `pos-frontend`)**
   - **`pos-gowa-sandbox`** (`docker-compose.gowa.sandbox.yml`): `read_only: true`, `tmpfs: [/tmp]`, `pids_limit: 128`, `no-new-privileges:true`, `cap_drop: [ALL]`, `cap_add` minimal (`CHOWN`, `DAC_OVERRIDE`, `FOWNER`, `SETUID`, `SETGID`).
   - **`pos-frontend`** (`docker-compose.yml`): `read_only: true`, `tmpfs: [/tmp, /var/cache/nginx, /var/run]`, `pids_limit: 64`, `no-new-privileges:true`, `cap_drop: [ALL]`, `cap_add` minimal (`NET_BIND_SERVICE`, `CHOWN`, `SETGID`, `SETUID`).
   - **Verifikasi `docker inspect`:** seluruh container (`pos-backend`, `pos-frontend`, `pos-gowa-sandbox`, `pos-postgres`) berstatus **`healthy`**, **`Restarts=0`**.

---

## Status Temuan Pasca SEC-3
- **Ditutup pada SEC-3:** `POS-SEC-001`, `POS-SEC-002`, `POS-SEC-003`, `POS-SEC-004` (`FIXED & VERIFIED`).
- **Sudah ditutup sebelumnya:** `POS-SEC-005`, `POS-SEC-007`, `POS-SEC-008`.
- **Tersisa (Deferred):** `POS-SEC-006` (`8` devDependencies advisory `vite`/`vitest`/`jsdom`; runtime `0` vuln).
