# GOWA Phase 2 — Hardening & Regression Verification Report

**Project:** POS Cafe & Resto ↔ GOWA v10.7.0  
**Tanggal:** 2026-12-20  
**Working Directory:** `/home/rama/Documents/POS`  
**Git Baseline:** `c95c674` (perubahan Phase 1 & Phase 2 belum di-commit; perubahan lokal pengguna dipertahankan)  
**Test Image (sementara):** `pos-backend:phase2-test` (`sha256:147cf32de410b68c1a12d142b420b5003ae478f454449827a08444010258b200`)  
**Backup Terverifikasi:** `/home/rama/backups/pos-phase2` (mode `700`, `pos_pre_phase2.dump` `172106 B` / `334` TOC entries, `pos-backend.active`, `files/`, `gowa-files/`)

---

## 1. Status Tracking Aktual (Sesuai `GOWA_PHASE2_HARDENING_PLAN.md`)

| ID | Pekerjaan | Status | Evidence / Catatan |
|---|---|---|---|
| `PRE-01` | Baseline audit | **PASS** | `c95c674`, 4/4 container `healthy`, `Restarts=0`, DB `orders=7, payments=6, outbox=5, logs=9, inbox=2` |
| `PRE-02` | Backup verified | **PASS** | `/home/rama/backups/pos-phase2` (`700`), `pg_dump -Fc` + `pg_restore -l` (`334` TOC entries), `pos-backend.active` + SHA-256, source & Compose backups |
| `H-01` | `GOWA-014` ChatJID mismatch pasca-eviction | **PASS** | Fail-closed pada cache-hit & DB lookup kosong/mismatch (`send_idempotency.go:133, 150`); 3 test Go baru PASS |
| `H-02` | `GOWA-015` empty `MessageIDs` | **PASS** | `validReceiptMessageIDs()` & guard di `event_receipt.go`/`event_handler.go`; `extract_valid_ack_ids()` di POS `gowa.rs`/`integrations.rs`; Go test & E2E `400` PASS |
| `H-03` | Receipt monotonicity (`played` > `read` > `read-self` > `delivered`) | **PASS** | `ReceiptType::rank()` + SQL conditional `CASE` di `gowa.rs`; 9-step E2E test pada stack terisolasi **9/9 PASS** |
| `H-04` | Validasi `device_id`, `low_stock_recipient`, `allowed_test_recipients`, `events_enabled` | **PASS** | Satu aturan kanonis `validate_device_id()`, tolak nomor malformed/key unknown/non-boolean `400`; `CASHIER` `403`, unauth `401`, valid `200` |
| `H-05` | Konsistensi `gowa_max_attempts` | **PASS** | `DEFAULT_GOWA_MAX_ATTEMPTS=5`, `MIN=1`, `MAX=20`, `configure_max_attempts()` di `main.rs`, dipakai `pos_hub.rs` & `inventory.rs` |
| `H-06` | Graceful shutdown `SIGTERM` & worker `JoinHandle` | **PASS** | `shutdown_signal()` menangkap `SIGINT`/`SIGTERM`, sinyal ke kedua worker, bounded `await` `10s`; uji `docker stop -t 15` → **`ExitCode=0`** |
| `H-07` | Container hardening (`backend`) | **PASS** | `cap_drop: [ALL]`, `no-new-privileges:true`, `pids_limit: 128`, `read_only: true`, `tmpfs: [/tmp]`, `stop_grace_period: 15s`; diuji live pada stack terisolasi |
| `H-08` | Review & penutupan eksposur port PostgreSQL | **PASS** | `pg_stat_activity` hanya koneksi internal `192.168.16.3`; blok `ports:` `127.0.0.1:5432:5432` dihapus dari `docker-compose.yml` (akses admin via `docker exec pos-postgres`) |
| `H-09` | Regression suite (Rust, Go, Compose, isolated E2E) | **PASS** | Seluruh pengujian di bawah lulus; database & container aktif **tidak tersentuh** |
| `DEPLOY-SBX` | Deploy backend-only ke SANDBOX | **PENDING** | Menunggu persetujuan eksplisit operator |
| `G3` | Sandbox verification pasca-deploy | **PENDING** | Menunggu `DEPLOY-SBX` |
| `G4` | WhatsApp Live E2E | **BLOCKED** | Menunggu nomor WhatsApp test & persetujuan pairing |
| `G5` | POS Transaction E2E | **BLOCKED** | Menunggu `G4` |
| `G6` | Recovery readiness | **PARTIALLY VERIFIED** | `SIGTERM` + stale-lock recovery teruji; rollback penuh & GOWA live restart menunggu `G3`/`G4` |
| `G7` | Security review | **PASS (Phase 2 scope)** | 0 `CRITICAL`, 0 `HIGH`, 0 secret exposure |
| `G8` | Operator approval Production | **BLOCKED** | Production tetap terkunci |

---

## 2. File yang Diubah

### POS (`/home/rama/Documents/POS`)
- [backend/src/config.rs](file:///home/rama/Documents/POS/backend/src/config.rs) — `DEFAULT_GOWA_MAX_ATTEMPTS`, `MIN/MAX`, `clamp_gowa_max_attempts()`, validasi `gowa_max_attempts` di `Config::validate()` + unit test (`H-05`).
- [backend/src/services/gowa.rs](file:///home/rama/Documents/POS/backend/src/services/gowa.rs) — `configure_max_attempts()`/`configured_max_attempts()` (`H-05`), `extract_valid_ack_ids()` (`H-02`), `ReceiptType::rank()`/`can_advance_from()` + SQL `CASE` monotonic update (`H-03`) + 3 unit test baru.
- [backend/src/routes/integrations.rs](file:///home/rama/Documents/POS/backend/src/routes/integrations.rs) — validasi ketat `device_id`, `allowed_test_recipients`, `low_stock_recipient`, `events_enabled` di `update_config` (`H-04`), dan validasi awal `extract_valid_ack_ids()` di webhook (`H-02`).
- [backend/src/services/pos_hub.rs](file:///home/rama/Documents/POS/backend/src/services/pos_hub.rs) & [backend/src/services/inventory.rs](file:///home/rama/Documents/POS/backend/src/services/inventory.rs) — mengganti literal `5` dengan `configured_max_attempts()` (`H-05`).
- [backend/src/services/audit.rs](file:///home/rama/Documents/POS/backend/src/services/audit.rs) — `run_outbox_dispatcher_with_shutdown()` (`H-06`).
- [backend/src/main.rs](file:///home/rama/Documents/POS/backend/src/main.rs) — memanggil `configure_max_attempts()`, mengelola `JoinHandle` `outbox_handle` & `notif_handle`, `shutdown_signal()` untuk `SIGINT`/`SIGTERM`, dan bounded `timeout(10s)` await (`H-05`, `H-06`).
- [docker-compose.yml](file:///home/rama/Documents/POS/docker-compose.yml) — hardening `backend` (`cap_drop: [ALL]`, `no-new-privileges:true`, `pids_limit: 128`, `read_only: true`, `tmpfs: [/tmp]`, `stop_grace_period: 15s`) (`H-07`) dan menghapus publikasi port host `pos-postgres` (`H-08`).

### GOWA (`/home/rama/Documents/GOWA/go-whatsapp-web-multidevice-main`)
- `src/usecase/send_idempotency.go` — fail-closed bila `rec.recipient == ""` atau `stored.ChatJID == ""` atau mismatch (`H-01`).
- `src/usecase/send_idempotency_test.go` — menambah `TestIdempotencyKeyReusedAfterCacheEvictionDifferentRecipient`, `TestIdempotencyKeyEmptyStoredChatJIDFailsClosed`, dan `TestIdempotencyKeyCrossDeviceIsolated` (`H-01`).
- `src/infrastructure/whatsapp/event_receipt.go` — helper `validReceiptMessageIDs()` (strip kosong/whitespace, tanpa ID sintetis) (`H-02`).
- `src/infrastructure/whatsapp/event_handler.go` — menolak forward `delivered`/`read`/`read-self`/`played` tanpa `MessageID` valid (`H-02`).
- `src/infrastructure/whatsapp/event_receipt_test.go` — menambah `TestValidReceiptMessageIDsAndEmptyGuard` (`H-02`).

---

## 3. Bukti Pengujian Aktual (`H-09`)

| Suite | Perintah / Lingkup | Hasil Aktual | Durasi | Status |
|---|---|---|---:|---|
| **Compose Config Assertions** | Clean-env `docker compose -f docker-compose.yml config --format json` | `cap_drop=['ALL']`, `no-new-privileges:true`, `pids_limit=128`, `read_only=True`, `tmpfs=['/tmp']`, `stop_grace_period='15s'`, `POSTGRES_PORTS=[]`, `GOWA_*` MATCH | `<1s` | **PASS** |
| **POS Rust Tests & Bin Check** | `cargo test --lib --locked && cargo check --bins --locked` | **`37 passed; 0 failed; 0 ignored`** + `cargo check` OK | `66s` | **PASS** |
| **GOWA Go Targeted Tests (`CGO_ENABLED=1`)** | `go test -count=1 -v -run "TestIdempotency\|TestValidReceiptMessageIDsAndEmptyGuard" ./usecase ./infrastructure/whatsapp` | Semua 6 test idempotency + 6 subtest `ValidReceiptMessageIDs` + `handleReceipt` guard **PASS** | `0.1s` | **PASS** |
| **GOWA Go Full Package Tests (`CGO_ENABLED=1`)** | `go test -count=1 ./usecase ./infrastructure/whatsapp` | `usecase` **PASS (`66.558s`)**, `infrastructure/whatsapp` **PASS (`152.435s`)** | `233s` | **PASS** |
| **Isolated Hardened E2E (`H-02`, `H-03`, `H-04`, `H-07`)** | `pos-backend:phase2-test` dengan `--cap-drop ALL`, `--read-only`, `--tmpfs /tmp`, `--pids-limit 128` | `H07_ROOTFS_READONLY=PASS`, `H07_TMPFS_WRITABLE=PASS`, `H-02` 3/3 `400`, `H-03` 9/9 monotonic (`delivered`→`read-self`→`read`→`played`→late events tetap `played`), `H-04` unauth `401`, validation 7/7 `400`, valid `200` *(tanpa secret)* | `60s` | **PASS (21/21 + retest RBAC)** |
| **Isolated RBAC `CASHIER` & `SIGTERM` (`H-04`, `H-06`)** | `PUT /integrations/whatsapp/config` sebagai `CASHIER` + `docker stop -t 15` | `CASHIER` → **`HTTP 403`**; `SIGTERM` → **`ExitCode=0`**, kedua worker berhenti bersih & di-`await` | `52s` | **PASS** |

*Catatan:* Pada eksekusi pertama `H-04` `CASHIER`, test fixture memakai `WHERE r.code = 'KASIR'` sehingga `0` session terbuat (`401`). Diuji ulang dengan role aktual database `CASHIER` dan mengembalikan **`HTTP 403`**.

---

## 4. Verifikasi Integritas Lingkungan Aktif

- **Container aktif (tidak ada yang di-restart):** `pos-backend`, `pos-postgres`, `pos-frontend`, `pos-gowa-sandbox` seluruhnya `running (healthy)`, `Restarts=0`.
- **Database aktif `pos_cafe_resto` (identik dengan `PRE-01`):** `orders=7`, `payments=6`, `notification_outbox=5`, `notification_logs=9`, `whatsapp_webhook_inbox=2`.

---

## 5. Git Diff Summary

```text
 backend/src/config.rs              | 161 ++++++++++++++++++-
 backend/src/main.rs                |  86 ++++++++--
 backend/src/routes/integrations.rs | 171 +++++++++++++++-----
 backend/src/services/audit.rs      |  21 ++-
 backend/src/services/gowa.rs       | 321 +++++++++++++++++++++++++++++++++++--
 backend/src/services/inventory.rs  |   4 +-
 backend/src/services/pos_hub.rs    |  10 +-
 docker-compose.gowa.sandbox.yml    |   2 +-
 docker-compose.yml                 |  25 ++-
 9 files changed, 713 insertions(+), 88 deletions(-)
```

---

## 6. Sisa Risiko & Approval Checkpoint `DEPLOY-SBX`

- **Belum dieksekusi (membutuhkan persetujuan terpisah):**
  1. `DEPLOY-SBX`: Deploy backend hardening Phase 2 ke SANDBOX (`docker compose -f docker-compose.yml up -d --no-deps --build backend`) dan opsional recreate `pos-postgres` (hanya jika port host `5432` ingin langsung ditutup pada container aktif) serta rebuild `pos-gowa-sandbox` (untuk memuat patch `H-01`/`H-02`).
  2. `G4` / `G5`: Pairing nomor WhatsApp test resmi, pengiriman pesan uji nyata, ACK asli dari WhatsApp, dan POS Transaction E2E.
  3. `G8`: Keputusan aktivasi Production (tetap **`NOT APPROVED`** sampai seluruh gate `G1`–`G8` PASS).
- **Keterbatasan diketahui:** `pos-gowa-sandbox` aktif saat ini masih memakai image build `12:27:45+07:00` (sebelum patch tambahan `H-01`/`H-02` Phase 2). Rebuild `pos-gowa-sandbox` aman dilakukan terpisah tanpa menghapus volume `pos_gowa_sandbox_storages`.

> **STOP — Menunggu persetujuan operator** untuk melanjutkan ke `DEPLOY-SBX` (dan rebuild `pos-gowa-sandbox` bila disetujui).
