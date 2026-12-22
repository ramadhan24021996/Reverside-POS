# GOWA Audit 10 — Message Outbox Audit

**Tanggal Audit:** 2026-12-20  
**Mode:** READ-ONLY (tidak mengirim pesan WhatsApp tanpa persetujuan operator)

## 1. Verifikasi Alur Outbox

| Tahap / Properti | Bukti Source Code / DB | Status |
|---|---|---|
| Atomic transactional enqueue (5 event) | `pos_hub.rs:178, 362, 619, 636`, `inventory.rs:128` semuanya menerima `tx: &mut Transaction<'_, Postgres>` dan dipanggil sebelum commit | **IMPLEMENTED** |
| Stable `event_id` & UNIQUE constraint | `ORDER_CREATED:{order_id}`, `ORDER_READY:{order_id}`, `PAYMENT_SUCCESS:{payment_id}`, `RECEIPT_ISSUED:{receipt_id}`, `LOW_STOCK:{ingredient_id}:{YYYYMMDD}`; DB UNIQUE `event_id` (`0` duplikat) | **VERIFIED (skema)** / **IMPLEMENTED** |
| Outbox claiming & concurrency lock | `gowa.rs:587-613` (`FOR UPDATE OF n SKIP LOCKED` → `PROCESSING` + `locked_at = NOW()`) | **IMPLEMENTED** |
| Sandbox whitelist & disabled guard | `gowa.rs:640-663` (menolak `DISABLED` atau non-whitelisted ke `DEAD_LETTER` + `SKIPPED`) | **PARTIALLY VERIFIED** (terlihat 4 baris `DEAD_LETTER`/`DISABLED` di DB) |
| Exponential backoff + equal jitter & dead-letter | `gowa.rs:145-164`; unit test Rust `test_backoff_and_dead_letter` PASS | **VERIFIED (unit)** |
| Stable `Idempotency-Key` ke GOWA | `gowa.rs:674` mengirim `&event_id` pada setiap retry | **IMPLEMENTED** |
| Strict `results.message_id` check | `gowa.rs:230-241, 484-489`; unit test `test_parse_gowa_send_response_requires_message_id` PASS | **VERIFIED (unit)** |
| Atomic `SENT` / `FAILED` / `SKIPPED` persistence | `gowa.rs:533-578, 1035-1132` (`tx.begin` → `notification_outbox` + `notification_logs` → `tx.commit`) | **IMPLEMENTED** |
| Receipt status update (`DELIVERED` monotonic) | `gowa.rs:876-998` (status tidak pernah turun ke `SENT`) | **PARTIALLY VERIFIED** |
| Pengiriman nyata ke WhatsApp test number | Membutuhkan pairing device GOWA & persetujuan operator | **BLOCKED** |

## 2. State Outbox Aktual (Redacted)
- `whatsapp_device_configs`: `enabled = false`, `sandbox_mode = true`.
- `notification_outbox`:
  - `1` baris `ORDER_CREATED` status `DELIVERED` (`attempts=1`, `has_msg_id=t` di `notification_logs`, data uji historis pre-`0005`).
  - `4` baris status `DEAD_LETTER` (`last_error=DISABLED`: `ORDER_CREATED`, `ORDER_READY`, `PAYMENT_SUCCESS`, `RECEIPT_ISSUED`).
- Stale `PROCESSING` locks: `0`.

## 3. Catatan Perbaikan Kecil
- `pos_hub.rs:190, 374, 631, 649` dan `inventory.rs:142` meng-hardcode `max_attempts = 5` alih-alih membaca `config.gowa_max_attempts`.
- Risiko ekstrem: jika GOWA sukses mengirim (`200` + `message_id`) namun transaksi `persist_sent_atomic` ke PostgreSQL gagal, worker mencatat log `CRITICAL` dan menjadwalkan retry dengan `event_id` sama sehingga GOWA dapat membalas dari cache/DB idempotency tanpa kirim ganda — **namun skenario ini belum diuji live**.
