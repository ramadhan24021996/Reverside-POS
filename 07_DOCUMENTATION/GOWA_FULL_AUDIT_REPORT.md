# GOWA FULL AUDIT REPORT — POS Cafe WhatsApp Integration

**Project:** POS Cafe & Resto  
**Integration:** POS Backend (Rust/Axum/PostgreSQL 16) ↔ GOWA v10.7.0 (`go-whatsapp-web-multidevice`)  
**Audit Date:** 2026-12-20  
**Audit Mode:** READ-ONLY FIRST + Non-Destructive Probes + Isolated Container Unit Tests  
**POS Git HEAD:** `c95c674` (perubahan lokal pengguna pada `docker-compose.yml` & `docker-compose.gowa.sandbox.yml` dipertahankan utuh)  

---

## A. Executive Summary

- **Project Overview:** Integrasi sandbox WhatsApp Gateway terisolasi berbasis outbox transaksional PostgreSQL, worker asinkron dengan `SKIP LOCKED`, dual-HMAC webhook receiver dengan durable inbox, dan antarmuka Atomic Design React/TypeScript ber-RBAC (`integration.view` / `integration.manage`).
- **Audit Scope:** 16 fase penuh mencakup struktur proyek, infrastruktur Docker, source code & `GOWA-001`..`019`, database PostgreSQL & SQLite, Go unit test (`go test -count=1 ./...`), Rust unit test (`cargo test --lib --locked`), konektivitas jaringan internal, kontrak API, webhook E2E, outbox, WhatsApp device, observabilitas, failure recovery, keamanan, dan penilaian kesiapan produksi.
- **Overall Readiness:** **`PARTIALLY READY`**
- **Score:** **`76 / 100`**
- **Critical Findings:** **0 `CRITICAL`**, **0 `HIGH`**
- **Major Findings (`MEDIUM`):**
  1. `Config::validate()` belum fail-closed terhadap `GOWA_WEBHOOK_SECRET` / `GOWA_BASIC_AUTH` di `APP_ENV=production` ketika `GOWA_BASE_URL` dikonfigurasi (`backend/src/config.rs:38-71`).
  2. Variabel environment `GOWA_BASE_URL`, `GOWA_BASIC_AUTH`, `GOWA_WEBHOOK_SECRET` di `pos-backend` tidak dipersistenkan pada file `.env` — berisiko kosong saat redeploy tanpa export manual.
  3. Kontrak event `device.*` (`event_device.go:165` vs `integrations.rs:595`): GOWA tidak mengirim `device_jid` saat JID kosong, sedangkan POS mewajibkan `device_jid` dan menolak HTTP `400`.
- **Key Blockers:**
  - `pos-gowa-sandbox` memiliki **0 device terdaftar/paired** (`auto-connect skipped: no devices available`), sehingga pengiriman pesan nyata, webhook receipt asli dari WhatsApp, dan reconnect E2E berstatus **`BLOCKED`** menunggu persetujuan operator dan nomor test resmi.
- **Core Recommendations:** Persist env GOWA ke `.env` (`chmod 600`), tambahkan validasi production secret GOWA di `Config::validate()`, tangani `SIGTERM` + `await` worker handle, buat integration test DB/HTTP terisolasi (`backend/tests/`) + unit test Go untuk `GOWA-014`/`GOWA-015`, dan lakukan uji E2E terkontrol dengan device test setelah persetujuan operator.

---

## B. Verification Matrix

| ID | Component | Implemented | Tested | Result | Evidence |
|---|---|---|---|---|---|
| 01 | Project Structure & Dependency Map | YES | YES | **VERIFIED** | [GOWA_AUDIT_01_PROJECT_STRUCTURE.md](file:///home/rama/Documents/POS/07_DOCUMENTATION/GOWA_AUDIT_01_PROJECT_STRUCTURE.md) |
| 02 | Docker Infrastructure & Isolation | YES | YES | **VERIFIED** | 4/4 healthy, `pos_gowa_internal` `Internal=true`, GOWA no host port ([GOWA_AUDIT_02](file:///home/rama/Documents/POS/07_DOCUMENTATION/GOWA_AUDIT_02_DOCKER_INFRASTRUCTURE.md)) |
| 03 | Source Code & `GOWA-001`..`019` | YES | PARTIAL | **PARTIALLY VERIFIED** | Semua patch `GOWA-001`..`019` (termasuk `014` & `015`) ada di source & image lebih baru (`12:27:45` > `12:19:04`) ([GOWA_AUDIT_03](file:///home/rama/Documents/POS/07_DOCUMENTATION/GOWA_AUDIT_03_SECURITY_RELIABILITY.md)) |
| 04 | PostgreSQL & SQLite Database | YES | YES | **VERIFIED** | Migrasi `0001`–`0005` `t`, unique/FK aktif, 0 duplikat, 0 stale lock ([GOWA_AUDIT_04](file:///home/rama/Documents/POS/07_DOCUMENTATION/GOWA_AUDIT_04_DATABASE.md)) |
| 05 | GOWA Go Unit Tests | YES | YES | **PARTIALLY VERIFIED** | 21 PASS, 1 ENV-FAIL (`pkg/utils` `:ro` mount), 15 no-test ([GOWA_AUDIT_05](file:///home/rama/Documents/POS/07_DOCUMENTATION/GOWA_AUDIT_05_GO_TEST.md)) |
| 06 | POS Rust Backend Unit Tests | YES | YES | **VERIFIED** (unit) | `22 passed; 0 failed` (`backend/tests/` integration suite belum ada) ([GOWA_AUDIT_06](file:///home/rama/Documents/POS/07_DOCUMENTATION/GOWA_AUDIT_06_POS_BACKEND_TEST.md)) |
| 07 | Docker Network Connectivity | YES | YES | **VERIFIED** | DNS `192.168.32.3`, `/health` 200 dua arah, `/devices` 401/200, `/statics` 401 ([GOWA_AUDIT_07](file:///home/rama/Documents/POS/07_DOCUMENTATION/GOWA_AUDIT_07_NETWORK_CONNECTIVITY.md)) |
| 08 | API Contract Alignment | YES | PARTIAL | **PARTIALLY VERIFIED** | Cocok kecuali gap `device.*` tanpa `device_jid` & live send blocked ([GOWA_AUDIT_08](file:///home/rama/Documents/POS/07_DOCUMENTATION/GOWA_AUDIT_08_API_CONTRACT.md)) |
| 09 | Webhook E2E | YES | PARTIAL | **PARTIALLY VERIFIED / BLOCKED** | Live `401` (missing header) & `413` (>256 KB); real GOWA webhook `BLOCKED` ([GOWA_AUDIT_09](file:///home/rama/Documents/POS/07_DOCUMENTATION/GOWA_AUDIT_09_WEBHOOK_E2E.md)) |
| 10 | Message Outbox | YES | PARTIAL | **PARTIALLY VERIFIED / BLOCKED** | Skema & unit test PASS; live WhatsApp send `BLOCKED` ([GOWA_AUDIT_10](file:///home/rama/Documents/POS/07_DOCUMENTATION/GOWA_AUDIT_10_OUTBOX.md)) |
| 11 | WhatsApp Device & Pairing | YES | BLOCKED | **BLOCKED** | `0 device records`, `auto-connect skipped` (normal sebelum pairing) ([GOWA_AUDIT_11](file:///home/rama/Documents/POS/07_DOCUMENTATION/GOWA_AUDIT_11_WHATSAPP_DEVICE.md)) |
| 12 | Observability & Metrics | YES | YES | **VERIFIED** (partial scope) | `/metrics` live `401` unauth, 0 secret leaks di log ([GOWA_AUDIT_12](file:///home/rama/Documents/POS/07_DOCUMENTATION/GOWA_AUDIT_12_OBSERVABILITY.md)) |
| 13 | Failure Recovery (12 Skenario) | YES | NOT VERIFIED | **NOT VERIFIED / BLOCKED** | Uji disruptif tidak dijalankan tanpa persetujuan operator ([GOWA_AUDIT_13](file:///home/rama/Documents/POS/07_DOCUMENTATION/GOWA_AUDIT_13_RECOVERY.md)) |
| 14 | Security Controls | YES | PARTIAL | **VERIFIED** (no Crit/High) | `.env.gowa` `600`, paritas secret MATCH, 0 SQLi, `APP_STATICS_REQUIRE_AUTH=true` ([GOWA_AUDIT_14](file:///home/rama/Documents/POS/07_DOCUMENTATION/GOWA_AUDIT_14_SECURITY.md)) |

---

## C. Test Summary

| Test | Total | Passed | Failed | Blocked | Not Tested |
|---|---:|---:|---:|---:|---:|
| GOWA Go Test Packages (`go test -count=1 ./...`) | 37 | 21 | 1 *(env `:ro`)* | 0 | 15 *(no test files)* |
| POS Rust Unit Tests (`cargo test --lib --locked`) | 22 | 22 | 0 | 0 | 0 |
| POS Automated DB/HTTP Integration Tests | 0 | 0 | 0 | 0 | *(belum tersedia)* |
| Network, Auth & Statics Live Probes | 8 | 8 | 0 | 0 | 0 |
| Webhook Negative Live Probes (unauth, >256 KB) | 2 | 2 | 0 | 0 | 0 |
| Real WhatsApp Pairing / Send / Receipt E2E | 3 | 0 | 0 | 3 | 0 |
| Disruptive Failure Recovery Scenarios (1–3, 9–12) | 7 | 0 | 0 | 1 | 6 |

---

## D. Security Findings

- **CRITICAL:** *Tidak ada.*
- **HIGH:** *Tidak ada.*
- **MEDIUM:**
  - `M-01`: `Config::validate()` belum memvalidasi `GOWA_WEBHOOK_SECRET` & `GOWA_BASIC_AUTH` di production mode (`backend/src/config.rs:38-71`).
  - `M-02`: Env `GOWA_*` untuk `pos-backend` belum dipersistenkan pada file `.env` (risiko boot kosong saat redeploy).
  - `M-03`: Event `device.*` tanpa `device_jid` ditolak HTTP `400` (`event_device.go:165` vs `integrations.rs:595`).
- **LOW:**
  - `L-01`: `device_id` diinterpolasi ke URL `/devices/{device_id}/status` tanpa allowlist regex (`integrations.rs:164`, `gowa.rs:401`).
  - `L-02`: `cap_drop: [ALL]`, `no-new-privileges:true`, `pids_limit`, `read_only` belum diterapkan pada container.
  - `L-03`: `pos-postgres` masih bind `127.0.0.1:5432` pada `docker-compose.yml`.
  - `L-04`: `low_stock_recipient` invalid diabaikan diam-diam (`integrations.rs:132-136`).
  - `L-05`: `receipt_type` / `last_receipt_type` dapat tertimpa dari `'played'` ke `'read'` bila receipt terlambat (`gowa.rs:901, 966`).
  - `L-06`: `max_attempts` di-hardcode `5` di `pos_hub.rs` & `inventory.rs` (seharusnya dari config).
  - `L-07`: `main.rs:128` hanya menangkap `ctrl_c()`, belum `SIGTERM` dan belum `await` `JoinHandle` worker.
- **INFORMATIONAL:**
  - `I-01`: `pos-gowa-sandbox` PID 1 terverifikasi `gowauser` (root hanya untuk `entrypoint.sh` `chown`).
  - `I-02`: `APP_ENV=development`, `ENABLE_DEV_SEED=true`, `COOKIE_SECURE=false` aktif sesuai mode sandbox lokal.

---

## E. Data Integrity

- **Database:** PostgreSQL 16 (`0001`–`0005` `success=t`), terpisah penuh dari SQLite GOWA (`whatsapp.db`, `chatstorage.db` mode `600`).
- **Inbox:** Durable state machine (`RECEIVED`, `PROCESSING`, `PROCESSED`, `RETRY`, `DEAD_LETTER`) dengan UNIQUE `request_id` dan partial UNIQUE `event_fingerprint`; 2 baris legacy `PROCESSED` (`has_fp=f`).
- **Outbox:** Enqueue transaksional untuk 5 event; UNIQUE `event_id`; 1 `DELIVERED` (historis pre-`0005`), 4 `DEAD_LETTER` (`DISABLED`); 0 stale lock.
- **Notification Logs:** Atomic persist bersama `notification_outbox`; `SENT` dipisahkan tegas dari `DELIVERED`.
- **Device Mapping:** 1 row (`pos-sandbox-1`, `enabled=false`, `sandbox_mode=true`, `device_jid=NULL`); UNIQUE `outlet_id`, `device_id`, partial UNIQUE `device_jid`.
- **Idempotency:** POS mengirim `event_id` sebagai `Idempotency-Key`; GOWA menolak mismatch penerima pada cache maupun DB (`send_idempotency.go:150`).

---

## F. Infrastructure

- **Containers:** `pos-gowa-sandbox`, `pos-backend`, `pos-frontend`, `pos-postgres` — semua `Up (healthy)`, `Privileged=false`, rotasi log `json-file` (`10m` x `5`).
- **Images:** Semua Dockerfile (`backend`, `frontend`, `gowa`) memakai digest SHA-256 pinned. Image `pos-gowa_sandbox` dibuat `2026-12-20T12:27:45+07:00` (setelah patch `GOWA-014`/`015` `12:19+07:00`).
- **Networks:** `pos_gowa_internal` (`Internal=true`, `192.168.32.0/20`) hanya menghubungkan `pos-backend` dan `pos-gowa-sandbox`; GOWA terisolasi dari `pos_pos_internal` (Postgres).
- **Persistent Storage:** `pos_gowa_sandbox_storages`, `pos_gowa_sandbox_statics`, `pos_postgres_data`.
- **Environment:** `.env.gowa` mode `600` (di `.gitignore`); paritas secret **MATCH** 4/4 tanpa kebocoran.

---

## G. Remaining Risks

1. Pengiriman WhatsApp nyata, webhook receipt asli dari WhatsApp, dan reconnect belum teruji karena device belum di-pairing.
2. Isolasi multi-outlet lintas 2 outlet nyata belum teruji secara otomatis/live (baru 1 outlet aktif).
3. Risiko env drift saat redeploy `pos-backend` karena `.env` POS belum dibuat.
4. Skenario recovery disruptif (restart GOWA/POS, DB outage, stale lock, network cut) belum dieksekusi di sandbox.
5. Ketiadaan automated DB/HTTP integration test di POS `backend/tests/` dan unit test khusus `GOWA-014`/`GOWA-015`.

---

## H. Remediation Plan

| Priority | Item | Action |
|---|---|---|
| **P0 — Critical** | *(tidak ada)* | Tidak ditemukan blocker keamanan critical/high |
| **P1 — High** | Env persistence (`M-02`) | Simpan `GOWA_BASE_URL`, `GOWA_BASIC_AUTH`, `GOWA_WEBHOOK_SECRET` di `.env` (`chmod 600`) atau secret manager |
| **P1 — High** | Production fail-closed (`M-01`) | Perbarui `Config::validate()` untuk menolak secret GOWA kosong/lemah saat `APP_ENV=production` & `GOWA_BASE_URL` aktif |
| **P1 — High** | Pairing & E2E sandbox | Dengan persetujuan operator, daftarkan slot `pos-sandbox-1`, pairing nomor test resmi, bind `device_jid`, dan jalankan E2E send→ACK→read receipt |
| **P2 — Medium** | Automated tests | Tambahkan `backend/tests/` (DB test terisolasi) untuk outbox/inbox/recovery/2-outlet + unit test Go untuk `GOWA-014` & `GOWA-015` + retest `pkg/utils` di writable copy |
| **P2 — Medium** | `device.*` contract (`M-03`) | Definisikan kebijakan event `device.paired`/`disconnected`/`logged_out` tanpa `device_jid` (resolve via `device_id` unik atau sinkronisasi status) |
| **P2 — Medium** | Disruptive recovery test | Jalankan skenario 1, 2, 3, 9, 10, 11 pada window sandbox terencana |
| **P3 — Low** | Hardening & polish (`L-01`..`L-07`) | Allowlist regex `device_id`, `cap_drop`/`no-new-privileges`/`pids_limit`, hapus bind `5432` prod, validasi `low_stock_recipient`, guard `played`→`read`, baca `gowa_max_attempts` dari config, tangani `SIGTERM` & await `JoinHandle` |

---

## I. Final Decision

# **`SANDBOX ONLY`**

Integrasi POS Cafe ↔ GOWA v10.7.0 memiliki arsitektur terisolasi yang kuat, keamanan dasar yang baik (0 `CRITICAL`, 0 `HIGH`), database & migrasi bersih, serta unit test Rust `22/22 PASS` dan Go `21/21` package (non-`:ro`). Namun **tidak dapat disetujui untuk produksi** saat ini karena skor objektif `76/100` (`PARTIALLY READY`), WhatsApp device belum di-pairing (E2E send/receipt `BLOCKED`), integration test DB/HTTP & multi-outlet 2-tenant belum tersedia, dan skenario recovery disruptif belum diverifikasi langsung.
