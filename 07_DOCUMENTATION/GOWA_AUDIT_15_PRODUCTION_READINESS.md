# GOWA Audit 15 — Production Readiness Assessment

**Tanggal Audit:** 2026-12-20  
**Metode:** Penilaian objektif berbasis bukti aktual (tanpa menggelembungkan nilai untuk item `NOT VERIFIED` / `BLOCKED`)

## 1. Tabel Skor Tertimbang

| Category | Weight | Score | Justifikasi Berbasis Bukti |
|---|---:|---:|---|
| Architecture | 10 | **9** | Pemisahan bersih POS→Outbox→Worker→GOWA→Webhook→Inbox, DB terpisah, Atomic Design UI (-1: integrasi event `device.*` belum lengkap) |
| Docker Infrastructure | 10 | **8** | 4/4 container `healthy`, `pos_gowa_internal` `Internal=true`, tanpa host port GOWA, digest SHA-256 pinned, rotasi log & resource limit (-1: env `GOWA_*` POS belum dipersistenkan di `.env`; -1: belum ada `cap_drop`/`no-new-privileges`/`pids_limit` & Postgres bind `127.0.0.1:5432`) |
| Database Integrity | 10 | **9** | Migrasi `0001`–`0005` bersih, constraint/FK/unique index terverifikasi, 0 duplikat, 0 stale lock, 0 SQLi (-1: row historis pre-`0005` tanpa metadata backfill & minor overwrite `played`→`read` pada `receipt_type`) |
| API Contract | 10 | **8** | `/health`, `/devices/:id/status`, `/send/message`, header dual HMAC cocok 100% dengan GOWA v10.7.0 (-1: `device.*` tanpa `device_jid` ditolak `400`; -1: `device_id` URL interpolation belum regex-validated & live send blocked) |
| Webhook Security | 15 | **13** | Dual HMAC constant-time, timestamp `abs_diff`, bounded `request_id`, ACK `ids <= 100`, live `401` (unauth webhook & statics) dan live `413` (>256 KB) (-2: belum ada webhook asli dari GOWA & belum ada automated HTTP test suite invalid sig/replay/expired ts) |
| Outbox Reliability | 15 | **12** | Atomic enqueue 5 event, `SKIP LOCKED`, `event_id` sebagai `Idempotency-Key`, strict `results.message_id`, backoff+jitter+`DEAD_LETTER`, periodic 30s stale-lock recovery (-3: live send blocked, belum ada automated DB integration test, hardcoded `max_attempts=5` di caller) |
| Unit and Integration Tests | 10 | **7** | Rust `22/22 PASS`, Go `21 PASS / 1 ENV-FAIL (:ro) / 15 no-test` tanpa compile/SQLite error (-3: belum ada integration test DB/HTTP di `backend/tests/`, belum ada unit test khusus `GOWA-014` mismatch & `GOWA-015` empty `MessageIDs`) |
| WhatsApp Device Reliability | 5 | **1** | Implementasi source & volume SQLite (`600`) baik, **tetapi 0 device terdaftar/paired** — pairing, auto-connect, reconnect, send & receipt nyata berstatus `BLOCKED` |
| Observability | 5 | **4** | `/metrics` RBAC-protected (`401` unauth), structured log, 0 secret leak (-1: counter `runtime.*` reset saat restart & global per-proses, tanpa heartbeat worker & histogram latency) |
| Recovery and Resilience | 10 | **5** | Mekanisme recovery ada di kode (30s sweep, retry, equal jitter, `DEAD_LETTER`, SIGINT) (-5: uji disruptif 1,2,3,9,10,11 belum dijalankan pada sandbox; belum handle `SIGTERM` & await `JoinHandle`; skenario 12 blocked) |
| **TOTAL** | **100** | **76** | **`76 / 100`** |

## 2. Klasifikasi Kesiapan

- Rentang `60–79`: **`PARTIALLY READY`**
- Tidak ditemukan temuan keamanan `CRITICAL` maupun `HIGH` (sehingga tidak jatuh ke `CRITICAL / NOT READY`).
- **Keputusan Akhir:** **`SANDBOX ONLY`** — belum boleh diaktifkan untuk WhatsApp production hingga seluruh item `BLOCKED` (pairing test device + E2E send/receipt + reconnect) dan prasyarat P1/P2 selesai dan diverifikasi ulang.
