# GOWA Audit 14 — Security Audit

**Tanggal Audit:** 2026-12-20  
**Mode:** READ-ONLY (tidak ada secret, token, password, atau PII dicetak)

## 1. Hasil Kontrol Keamanan Utama

| Kontrol | Bukti Aktual | Status |
|---|---|---|
| File permission `.env.gowa` | `stat -c '%a %U:%G %n'` → **`600 rama:rama /home/rama/Documents/POS/.env.gowa`** | **VERIFIED (PASS)** |
| Git hygiene (`.gitignore`) | `.env`, `.env.gowa`, `*.dump`, `*.bak`, `*.sql.gz` dikecualikan | **VERIFIED (PASS)** |
| Basic Auth GOWA | Unauth `/devices` → `401`; Auth → `200`; `APP_BASIC_AUTH` MATCH antara `.env.gowa`, GOWA, dan `pos-backend` | **VERIFIED (PASS)** |
| Static/media auth GOWA | `APP_STATICS_REQUIRE_AUTH=true`; unauth `/statics/qrcode/test.png` → **`401`** | **VERIFIED (PASS)** |
| Dual HMAC webhook | `X-Webhook-Signature-256` & `X-Hub-Signature-256` wajib, constant-time (`mac.verify_slice`), secret MATCH | **PARTIALLY VERIFIED** |
| Network isolation | `pos_gowa_internal` (`Internal=true`); `pos-gowa-sandbox` tidak terhubung ke `pos_pos_internal` | **VERIFIED (PASS)** |
| Unpublished internal ports | `pos-gowa-sandbox` `Ports=map[] PortBindings=map[]` | **VERIFIED (PASS)** |
| Request body limit | Webhook `256 KB + 10 B` → **HTTP `413`** | **VERIFIED (PASS)** |
| Input validation | Phone, JID, `request_id`, `ids <= 100`, `event_type` tervalidasi; **gap minor:** `device_id` & `low_stock_recipient` | **PARTIALLY VERIFIED** |
| SQL injection exposure | `0` dynamic `sqlx::query` / `format!` di `backend/src/` | **VERIFIED (PASS)** |
| Replay & duplicate defense | Timestamp `abs_diff` + UNIQUE `request_id` + partial UNIQUE `event_fingerprint` + GOWA `Idempotency-Key` | **PARTIALLY VERIFIED** |
| IDOR / Multi-outlet auth | Semua route user scoped `auth.outlet_id`; webhook ACK scoped `outlet_id + device_id`; RBAC `integration.view`/`integration.manage` | **PARTIALLY VERIFIED** (uji 2-outlet belum ada) |
| Sensitive logging | `0` secret/token/`Basic` ditemukan di log `pos-backend` & `pos-gowa-sandbox`; UI tidak menampilkan secret | **VERIFIED (PASS)** |
| Container privilege | `Privileged=false` semua container; `pos-backend` `USER appuser`; `pos-gowa-sandbox` drop ke `gowauser` via `su-exec`. **Belum ada:** `cap_drop`, `no-new-privileges`, `pids_limit`, `read_only` | **PARTIALLY VERIFIED** |
| Image security | Semua Dockerfile (`backend`, `frontend`, `gowa`) memakai digest SHA-256 pinned | **VERIFIED (PASS)** |

## 2. Daftar Temuan Keamanan (Severity)

- **CRITICAL:** *Tidak ditemukan.*
- **HIGH:** *Tidak ditemukan.*
- **MEDIUM:**
  1. `Config::validate()` (`backend/src/config.rs:38-71`) belum fail-closed terhadap `GOWA_WEBHOOK_SECRET` / `GOWA_BASIC_AUTH` kosong/lemah saat `APP_ENV=production` dan `GOWA_BASE_URL` diaktifkan.
  2. Konfigurasi env GOWA di `pos-backend` tidak dipersistenkan pada file `.env` — rawan drift/boot kosong pada deploy ulang tanpa export manual.
  3. Event `device.*` tanpa `device_jid` (`event_device.go:165`) ditolak HTTP `400` oleh POS (`integrations.rs:595`).
- **LOW:**
  1. `device_id` di `integrations.rs:164` belum dibatasi regex allowlist sebelum diinterpolasi ke path URL `gowa.rs:401`.
  2. Hardening Linux container (`cap_drop: [ALL]`, `no-new-privileges:true`, `pids_limit`) belum dikonfigurasi.
  3. `pos-postgres` masih bind ke `127.0.0.1:5432` pada compose utama.
  4. `low_stock_recipient` invalid diabaikan diam-diam alih-alih mengembalikan `400`.
  5. `receipt_type` / `last_receipt_type` dapat tertimpa dari `'played'` ke `'read'` bila receipt terlambat.
- **INFORMATIONAL:**
  1. `pos-gowa-sandbox` `APP_UI_ENABLED=false`, `APP_UI_AUTO_UPDATE=false`, `APP_ALLOW_UNAUTHENTICATED=false`, `APP_DEBUG=false`.
  2. `pos-gowa-sandbox` PID 1 terverifikasi berjalan sebagai `gowauser` meskipun `docker inspect` menampilkan `User=root` untuk `/entrypoint.sh`.
  3. `APP_ENV` aktif masih `development` dengan `ENABLE_DEV_SEED=true` dan `COOKIE_SECURE=false` (sesuai sandbox lokal, wajib diubah sebelum production).
