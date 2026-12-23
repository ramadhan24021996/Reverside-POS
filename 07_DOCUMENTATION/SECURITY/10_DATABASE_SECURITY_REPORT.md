# 10 — DATABASE SECURITY REPORT (SEC-1, READ-ONLY)

- **Active DB / User:** `pos_cafe_resto` / `pos_user` (`MAX_MIG=8`, `TABLES=58`)
- **Role Privileges:** `pos_user | super=true | createrole=true | createdb=true | bypassrls=true` (`4` koneksi aktif).
- **Finding `POS-SEC-001` (`MEDIUM` — `CONFIRMED`):** Runtime backend berjalan menggunakan role `SUPERUSER`.
- **Integrity Check (Post-SEC-1):** `orders=8|payments=7|receipts=6|outbox=5` (identik dengan pre-test baseline).
- **Rekomendasi:** Pada staging/production, pisahkan `pos_migrator` (DDL) dari `pos_app` (`NOSUPERUSER NOCREATEDB NOCREATEROLE NOBYPASSRLS`, DML minimum).
