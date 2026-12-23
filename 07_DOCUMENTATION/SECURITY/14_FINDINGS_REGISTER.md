# 14 — SECURITY FINDINGS REGISTER (POST SEC-1)

| ID | Severity | Status | Component | Ringkasan |
|---|---|---|---|---|
| `POS-SEC-001` | **MEDIUM** | **`FIXED & VERIFIED (SEC-3)`** | `pos-postgres`, `db.rs` | Runtime backend dipindahkan ke role `pos_app` (`rolsuper=f`, `rolcreaterole=f`, `rolcreatedb=f`, `rolbypassrls=f`) + role migrasi terpisah `pos_migrator` (`--migrate-only`, `RUN_MIGRATIONS_ON_STARTUP=false`). Bootstrap `pos_user` tidak lagi dipakai aplikasi. |
| `POS-SEC-002` | **MEDIUM** | **`FIXED & VERIFIED (SEC-3)`** | `pos-gowa-sandbox` | Hardened dengan `read_only: true`, `tmpfs: [/tmp]`, `pids_limit: 128`, `no-new-privileges:true`, `cap_drop: [ALL]` + `cap_add` minimal (`CHOWN`, `DAC_OVERRIDE`, `FOWNER`, `SETUID`, `SETGID`). `Health=healthy`, `Restarts=0`. |
| `POS-SEC-003` | **MEDIUM** | **`FIXED & VERIFIED (SEC-3)`** | `payments.rs`, `ws.rs` | Rate limiter diterapkan pada `pay_cash`, `create_qris_payment`, `initiate_electronic`, `expire_payment`, `refund_payment` (`30/60s`), `get_payment_status`, `check_payment_status` (`120/60s`), `midtrans_webhook`, `payment_webhook` (`120/60s`), dan `POST /events/ticket` (`20/60s`, terverifikasi `429` + `Retry-After`). |
| `POS-SEC-004` | **LOW** | **`FIXED & VERIFIED (SEC-3)`** | `pos-frontend` | Hardened dengan `read_only: true`, `tmpfs` (`/tmp`, `/var/cache/nginx`, `/var/run`), `pids_limit: 64`, `no-new-privileges:true`, `cap_drop: [ALL]` + `cap_add` minimal (`NET_BIND_SERVICE`, `CHOWN`, `SETGID`, `SETUID`). `Health=healthy`, `Restarts=0`. |
| `POS-SEC-005` | **CRITICAL (External)** | **`FIXED / REVOKED`** | GitHub PAT | Operator mengonfirmasi token lama sudah di-revoke (tidak ada di Git history). *Catatan verifikasi operator:* pastikan token lama diuji mengembalikan `401` & audit log GitHub bersih (jangan tampilkan token). |
| `POS-SEC-006` | **MEDIUM** | **`FIXED & VERIFIED`** | `frontend` devDeps | `vite@8.4.5`, `@vitejs/plugin-react@6.4.0`, `vitest@5.1.2`, `jsdom@31.3.0` di-upgrade: `npm audit` **`0` vulnerability**, `tsc` & `npm test` (`11/11`) PASS, `docker compose build frontend` PASS. |
| `POS-SEC-007` | **HIGH** | **`FIXED & RETESTED (PASS)`** | `printers.rs` | `6/6` SSRF probes ditolak **`400`**, valid LAN `192.168.1.50:9100` diterima **`200`**. |
| `POS-SEC-008` | **HIGH** | **`FIXED (921b9b4)`** | `tauri.conf.json` | CSP ketat & GitHub Releases updater endpoint terpasang. |
