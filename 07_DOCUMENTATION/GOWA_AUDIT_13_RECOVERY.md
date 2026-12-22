# GOWA Audit 13 — Failure Recovery Audit

**Tanggal Audit:** 2026-12-20  
**Mode:** READ-ONLY (tidak menghentikan service POS aktif tanpa persetujuan operator)

| # | Skenario | Evaluasi Kode / Log / Bukti | Status |
|---:|---|---|---|
| 1 | GOWA restart | Session SQLite di volume persisten `pos_gowa_sandbox_storages`; restart tidak memengaruhi transaksi POS | **IMPLEMENTED / NOT VERIFIED** (tidak di-restart pada audit read-only ini) |
| 2 | POS backend restart | Outbox & inbox persisten di PostgreSQL; worker startup langsung melakukan recovery stale lock (`last_recovery = now - 60s`). **Gap minor:** `main.rs:128` hanya menangkap `ctrl_c()`, belum `SIGTERM`, dan tidak `await` `JoinHandle` worker | **PARTIALLY VERIFIED** (service sebelumnya sudah restart bersih; 0 stale lock) |
| 3 | PostgreSQL temporarily unavailable | Endpoint `/ready` mengembalikan `503`; worker menelan error batch (`warn!`) dan mencoba lagi di tick berikutnya tanpa crash proses | **IMPLEMENTED / NOT VERIFIED** |
| 4 | Webhook duplicate | Ditolak oleh UNIQUE `request_id` dan partial UNIQUE `event_fingerprint` (`ON CONFLICT DO NOTHING`) | **PARTIALLY VERIFIED** (terkonfirmasi di skema DB + log `c95c674`) |
| 5 | Invalid signature | Dual HMAC constant-time (`integrations.rs:505-556`); ditolak HTTP `401` + audit log `DENIED` | **PARTIALLY VERIFIED** (unit test PASS + missing header live `401`) |
| 6 | Expired timestamp | Overflow-safe `abs_diff` (`gowa.rs:176-187`); ditolak HTTP `401` | **VERIFIED (unit)** / **NOT VERIFIED (live)** |
| 7 | Missing message ID | `parse_gowa_send_response` mengembalikan `MISSING_MESSAGE_ID` (`retryable: false` → `DEAD_LETTER`) | **VERIFIED (unit)** / **NOT VERIFIED (live)** |
| 8 | Empty receipt `MessageIDs` | Patch `GOWA-015` di `event_handler.go:392-396` sudah ada di source dan image `pos-gowa_sandbox` (`12:27:45`) | **IMPLEMENTED / NOT VERIFIED** (belum ada unit test Go khusus) |
| 9 | Worker interruption | Baris tetap di status `PROCESSING` dengan `locked_at` lalu dipulihkan oleh `recover_stale_processing_locks` | **IMPLEMENTED / NOT VERIFIED** |
| 10 | Stale `PROCESSING` lock | Recovery periodik tiap 30s (threshold `> 2 minutes`) untuk **outbox & inbox** (`gowa.rs:499-530, 1161-1170`) | **IMPLEMENTED / NOT VERIFIED** |
| 11 | Network interruption | `reqwest` timeout 10s (`TIMEOUT_UNCERTAIN` / `NETWORK_ERROR`, `retryable: true`) + backoff equal jitter; GOWA retry webhook 5x dengan `X-Webhook-Request-Id` tetap | **IMPLEMENTED / NOT VERIFIED** |
| 12 | WhatsApp device disconnect | GOWA menangani `Disconnected`/`LoggedOut`/`StreamReplaced`/`TemporaryBan` (`event_handler.go`), namun POS belum memproses event `device.*` tanpa `device_jid` | **BLOCKED** (belum ada device paired) |

## Catatan Risiko
- Pengujian destruktif/disruptif (stop container, putus jaringan, kill Postgres, injeksi stale lock) sengaja **tidak dijalankan** karena aturan audit read-only melarang gangguan terhadap service POS aktif tanpa persetujuan operator.
