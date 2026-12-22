# GOWA REMEDIATION PHASE 1 REPORT

**Project:** POS Cafe & Resto ↔ GOWA v10.7.0  
**Tanggal:** 2026-12-20  
**Git Baseline:** `c95c674`  
**Referensi:** [GOWA_FULL_AUDIT_REPORT.md](file:///home/rama/Documents/POS/07_DOCUMENTATION/GOWA_FULL_AUDIT_REPORT.md)  
**Scope:** Remediasi P1 (`M-01`, `M-02`, `M-03`, dan rekonsiliasi versi `v3.8.0` vs `v10.7.0`) tanpa mengubah konfigurasi produksi, tanpa pairing WhatsApp, tanpa mengirim pesan WhatsApp, dan tanpa menghapus container/volume/database.

---

## 1. Temuan Awal & Root Cause

| Item | Temuan Awal | Root Cause |
|---|---|---|
| **Version Discrepancy (`v3.8.0` vs `v10.7.0`)** | Banner log startup `pos-gowa-sandbox` menampilkan `v3.8.0` sementara target audit `v10.7.0` | **Bukan mismatch versi GOWA.** `v3.8.0` adalah banner framework HTTP **GoFiber** (`github.com/gofiber/fiber/v3 v3.8.0` di `src/go.mod`). Source (`src/config/settings.go:10`), binary (`/app/whatsapp version`), dan HTTP runtime (`GET /app/info`) seluruhnya mengonfirmasi **`v10.7.0`**. |
| **M-01 — Production Fail-Closed** | `Config::validate()` di `backend/src/config.rs` tidak memeriksa `GOWA_BASE_URL`, `GOWA_WEBHOOK_SECRET`, maupun `GOWA_BASIC_AUTH` ketika `APP_ENV=production` | Validasi awal dari `44e4aed` hanya mencakup `ENABLE_DEV_SEED`, `DATABASE_URL`, `PAYMENT_WEBHOOK_SECRET`, dan `ALLOW_LEGACY_SSE_QUERY_TOKEN`. |
| **M-02 — Env Persistence** | Tidak ada file `.env` untuk stack POS; `docker-compose.yml` meng-override `GOWA_BASE_URL`, `GOWA_BASIC_AUTH`, dan `GOWA_WEBHOOK_SECRET` dengan default kosong `${VAR:-}` | Pada deploy sebelumnya, variabel GOWA diinjeksi lewat shell env. Redeploy biasa (`docker compose up -d`) berisiko membuat `pos-backend` boot dengan konfigurasi GOWA kosong. |
| **M-03 — Device Event Contract** | `receive_gowa_webhook` mewajibkan `device_jid` untuk semua event, sedangkan `event_device.go:165-167` hanya menyertakan `device_jid` jika `instance.JID() != ""` | Event `device.disconnected`, `device.paired` (sebelum JID tersimpan), dan `device.logged_out` dapat hanya membawa `device_id` sehingga ditolak HTTP `400` oleh POS. |

---

## 2. Bukti Rekonsiliasi Versi (TASK 1)

| Sumber | Hasil Aktual |
|---|---|
| GOWA Source (`src/config/settings.go:10`) | `AppVersion = "v10.7.0"` |
| `src/go.mod` | `module github.com/aldinokemal/go-whatsapp-web-multidevice`, `go 1.27.5`, `github.com/gofiber/fiber/v3 v3.8.0` |
| Binary (`docker exec pos-gowa-sandbox /app/whatsapp version`) | `10.7.0` |
| Runtime HTTP (`GET http://pos-gowa-sandbox:3000/app/info`) | `"version":"v10.7.0"`, `"statics_require_auth":true` |
| Running Container Image Digest | `pos-gowa_sandbox@sha256:efd6a17b5e031ce21025ddb556fe91f889e1f36664660e6fcdc049e2cd5e8142` (dibuat `2026-12-20T12:27:45+07:00`) |
| Startup Banner Log | ASCII art **Fiber** `v3.8.0` |

**Keputusan:** Tidak ada perubahan versi GOWA yang dilakukan.

---

## 3. Backup yang Dibuat

Disimpan di luar repository:
`/home/rama/.gemini/antigravity/brain/673843bb-25cf-4a08-99ce-f535192de914/scratch/backups/phase1-20261220_130144/`
- `config.rs`
- `integrations.rs`
- `gowa.rs`
- `docker-compose.yml`
- `docker-compose.gowa.sandbox.yml`

---

## 4. File yang Diubah & Ringkasan Perbaikan

1. **[backend/src/config.rs](file:///home/rama/Documents/POS/backend/src/config.rs)** (`M-01`):
   - Menambah `Config::is_gowa_active()` (`!gowa_base_url.trim().is_empty() || notification_worker_enabled`) dan helper `is_weak_secret()`.
   - Pada `APP_ENV=production` saat GOWA aktif: menolak `GOWA_BASE_URL` kosong, menolak `GOWA_WEBHOOK_SECRET` kosong / `<24` char / marker lemah, dan menolak `GOWA_BASIC_AUTH` kosong / tanpa `:` / username kosong / password `<12` char / marker lemah.
   - Mode `development`/sandbox tetap berjalan normal tanpa error.
   - Menambah **7 unit test baru** untuk seluruh skenario fail-closed & development.
2. **[docker-compose.yml](file:///home/rama/Documents/POS/docker-compose.yml)** (`M-02`):
   - Memakai ulang `.env.gowa` yang sudah ada (mode `600`, masuk `.gitignore`, tanpa membuat file secret baru/duplikat) melalui `env_file: [{ path: .env.gowa, required: true }]` pada `services.backend`.
   - Menghapus override kosong `GOWA_BASIC_AUTH: ${GOWA_BASIC_AUTH:-}` dan `GOWA_WEBHOOK_SECRET: ${GOWA_WEBHOOK_SECRET:-}` agar tidak menimpa nilai dari `env_file`.
   - Menetapkan default non-secret `GOWA_BASE_URL: ${GOWA_BASE_URL:-http://pos-gowa-sandbox:3000}`.
   - Perubahan lokal pengguna pada `pos_gowa_internal` (`external: true`) di `docker-compose.yml` dan `docker-compose.gowa.sandbox.yml` **dipertahankan utuh**.
   - Catatan minor: `GOWA_SRC_DIR` dari `.env.gowa` ikut terinjeksi ke environment `pos-backend` namun tidak digunakan oleh Rust dan bukan secret.
3. **[backend/src/services/gowa.rs](file:///home/rama/Documents/POS/backend/src/services/gowa.rs)** & **[backend/src/routes/integrations.rs](file:///home/rama/Documents/POS/backend/src/routes/integrations.rs)** (`M-03`):
   - Menambah `DEVICE_LIFECYCLE_EVENTS` (`device.connected`, `device.disconnected`, `device.paired`, `device.logged_out`, `device.temporary_ban`), `is_device_lifecycle_event()`, `validate_device_id()` (regex-equivalent allowlist, tolak `..`, `/`, whitespace, >80 char), `WebhookDeviceIdentity`, dan `resolve_webhook_device_identity()`.
   - Jika `device_jid` tersedia: resolusi deterministik via `WHERE device_jid = $1` (tanpa `LIMIT 1`, tanpa wildcard) + **cross-check `device_id`** bila ikut dikirim (mismatch → `409 Conflict` + audit log `integration.whatsapp.device_mismatch`).
   - Jika `device_jid` kosong/absen: **hanya** untuk event `device.*` yang terdaftar, resolusi deterministik via UNIQUE `device_id` (`WHERE device_id = $1`). Event tanpa `device_id` valid → `400`; tidak terdaftar → `403`; ambigu `>1` → `409`.
   - Event non-device (seperti `message.ack`, `message`) **tetap wajib** menyertakan `device_jid` (tidak ada pelonggaran terhadap `GOWA-001`..`003`).
   - Replay fingerprint menggunakan `device_jid` atau `device_id:<id>` agar terpisah tegas dan deterministik.
   - `apply_inbox_event_tx` mencatat structured log `INFO` untuk event lifecycle `device.*`.
   - Menambah **4 unit test baru** untuk seluruh skenario kontrak device event.
   - *Source GOWA (`event_device.go`) tidak diubah karena sudah sesuai kontrak upstream v10.7.0.*

---

## 5. Hasil Pengujian Aktual (TASK 5)

| Test Suite | Perintah / Lingkup | Hasil | Durasi | Status |
|---|---|---|---:|---|
| **POS Rust Unit Tests** | `cargo test --lib --locked` (Docker `rust:bookworm` pinned digest) | **33 passed, 0 failed, 0 ignored** (termasuk 7 test M-01 & 4 test M-03) | `35s` | **PASS** |
| **GOWA Go Unit Tests (`CGO_ENABLED=1`)** | `go test -count=1 ./config ./infrastructure/whatsapp ./usecase ./validations ./pkg/utils` *(salinan writable `/tmp/ws`, `/src` tetap `:ro`)* | `config` (`0.003s`), `infrastructure/whatsapp` (`124.647s`), `usecase` (`65.974s`), `validations` (`0.140s`), `pkg/utils` (`23.325s`) | `206s` | **PASS (5/5)** |
| **Compose Config Validation (clean env)** | `docker compose -f docker-compose.yml config --format json` (tanpa shell exports) | `GOWA_BASE_URL='http://pos-gowa-sandbox:3000'`, `GOWA_BASIC_AUTH` **MATCH** (`LEN=34`), `GOWA_WEBHOOK_SECRET` **MATCH** (`LEN=43`), `.env.gowa` mode `0o600`, `.gitignore:3:.env.gowa` | `<1s` | **PASS** |
| **GOWA Compose Parity** | `docker compose -f docker-compose.gowa.sandbox.yml --env-file .env.gowa config --format json` | `APP_BASIC_AUTH == POS.GOWA_BASIC_AUTH` **MATCH**, `WHATSAPP_WEBHOOK_SECRET == POS.GOWA_WEBHOOK_SECRET` **MATCH** | `<1s` | **PASS** |

*Catatan:* `pkg/utils` yang sebelumnya gagal saat audit `:ro` kini **PASS (`23.325s`)** pada salinan writable `/tmp/ws`, membuktikan 100% bahwa kegagalan sebelumnya murni environmental.

---

## 6. Git Diff Summary

```text
 backend/src/config.rs              | 127 ++++++++++++++++++++++-
 backend/src/routes/integrations.rs |  88 +++++++++++-----
 backend/src/services/gowa.rs       | 200 +++++++++++++++++++++++++++++++++++++
 docker-compose.gowa.sandbox.yml    |   2 +-   (perubahan lokal pengguna, dipertahankan)
 docker-compose.yml                 |  12 ++-  (pos_gowa_internal pengguna + M-02)
 5 files changed, 400 insertions(+), 29 deletions(-)
```

---

## 7. Risiko yang Tersisa & Langkah Berikutnya

1. **Rebuild/redeploy `pos-backend` belum dijalankan** pada Phase 1 ini (agar container aktif tidak diganggu tanpa persetujuan). Untuk mengaktifkan kode `M-01`, `M-02`, dan `M-03` pada container `pos-backend` yang berjalan, jalankan `docker compose up -d --build backend` pada window terkontrol.
2. **Pairing WhatsApp & E2E nyata tetap `BLOCKED`:** `pos-gowa-sandbox` masih memiliki `0 device records` (sesuai aturan: tidak dilakukan pairing/pengiriman pesan).
3. **Sisa item P2/P3** (di luar scope Phase 1): automated DB/HTTP integration tests di `backend/tests/` (isolasi 2 outlet), unit test Go khusus `GOWA-014`/`GOWA-015`, uji recovery disruptif, hardening container (`cap_drop`/`no-new-privileges`/`pids_limit`), `SIGTERM` graceful shutdown, dan validasi `device_id`/`low_stock_recipient` di `update_config`.
