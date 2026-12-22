# GOWA Audit 04 — Database Audit

**Tanggal Audit:** 2026-12-20  
**Database Engine:** PostgreSQL 16 (`pos-postgres`, terpisah total dari SQLite GOWA)  
**Mode:** READ-ONLY (tidak ada `DELETE`, `TRUNCATE`, `DROP`, atau re-run migrasi)

## 1. Status `_sqlx_migrations`

| Version | Description | Success | Installed On |
|---:|---|---|---|
| 1 | `initial schema` | `t` | `2026-12-20 10:42:51+07` |
| 2 | `seed dev` | `t` | `2026-12-20 10:42:52+07` |
| 3 | `outbox reliability` | `t` | `2026-12-20 11:10:38+07` |
| 4 | `gowa notifications` | `t` | `2026-12-20 11:21:23+07` |
| 5 | `gowa review remediation` | `t` | `2026-12-20 12:20:50+07` |

- Tidak ada migrasi duplikat atau gagal.

## 2. Verifikasi Skema, Index, Unique Constraint & Foreign Key

### `whatsapp_device_configs`
- PK: `id` (UUID)
- UNIQUE: `outlet_id`, `idx_wa_device_configs_device_id_unique` (`device_id`), `idx_wa_device_configs_device_jid_unique` (`device_jid WHERE device_jid IS NOT NULL AND device_jid <> ''`)
- FK: `outlet_id -> outlets(id)`
- Secret plaintext: **TIDAK ADA** (hanya `config_ref='env:GOWA_SANDBOX'`)

### `notification_outbox`
- PK: `id` (UUID), UNIQUE: `event_id`
- FK: `outlet_id -> outlets(id)`
- CHECK: `event_type IN ('ORDER_CREATED','PAYMENT_SUCCESS','ORDER_READY','RECEIPT_ISSUED','LOW_STOCK')`
- CHECK: `status IN ('PENDING','PROCESSING','SENT','DELIVERED','FAILED','DEAD_LETTER')`
- Index: `idx_notif_outbox_due` partial `(status, next_attempt_at) WHERE status IN ('PENDING','FAILED')`, `idx_notif_outbox_outlet` `(outlet_id, created_at DESC)`
- Kolom tambahan `0005`: `device_id`, `last_receipt_type`, `delivered_at`, `read_at`, `played_at`

### `notification_logs`
- PK: `id` (UUID)
- FK: `outbox_id -> notification_outbox(id) ON DELETE CASCADE`, `outlet_id -> outlets(id)`
- CHECK: `delivery_status IN ('PENDING','SENT','DELIVERED','FAILED','SKIPPED')`
- Index: `idx_notif_logs_outlet`, `idx_notif_logs_provider_msg` (partial `WHERE provider_message_id IS NOT NULL`)
- Kolom tambahan `0005`: `device_id`, `receipt_type`, `delivered_at`, `read_at`, `played_at`

### `whatsapp_webhook_inbox`
- PK: `id` (UUID), UNIQUE: `request_id`
- Partial UNIQUE: `idx_wa_inbox_fingerprint_unique` (`event_fingerprint WHERE event_fingerprint IS NOT NULL AND event_fingerprint <> ''`)
- FK: `outlet_id -> outlets(id)`
- CHECK: `processing_status IN ('RECEIVED','PROCESSING','PROCESSED','RETRY','DEAD_LETTER')`
- Partial Index: `idx_wa_inbox_due` (`processing_status, next_attempt_at WHERE processing_status IN ('RECEIVED','RETRY')`)

## 3. State Data Aktual (Tanpa PII / Nomor Telepon)

| Pemeriksaan | Hasil |
|---|---|
| `whatsapp_device_configs` | 1 baris (`pos-sandbox-1`, `enabled=false`, `sandbox_mode=true`, `device_jid=NULL`) |
| `notification_outbox` | `DEAD_LETTER`: 4 (`last_error=DISABLED`), `DELIVERED`: 1 |
| `notification_logs` | `DELIVERED`: 1 (`has_msg_id=t`), `FAILED`: 4 (`SEND_ERROR`), `SKIPPED`: 4 (`DISABLED`) |
| `whatsapp_webhook_inbox` | `PROCESSED`: 2 (`event_name=message.ack`, `has_outlet=t`, `has_dev_id=t`, `has_processed_at=t`) |
| Duplicate `device_id` / `device_jid` | **0** / **0** |
| Duplicate `event_id` / `request_id` / `event_fingerprint` | **0** / **0** / **0** |
| Stale `PROCESSING` locks (outbox / inbox) | **0** / **0** |

**Catatan historis data uji sebelumnya:** Baris `DELIVERED` pada `notification_outbox` dan 2 baris `message.ack` pada `whatsapp_webhook_inbox` memiliki `has_fp=f`, `has_delivered_at=f`, `last_receipt_type=NULL` karena berasal dari pengujian sebelum/saat penerapan migrasi `0005` (migrasi `0005` menandai baris legacy sebagai `PROCESSED` tanpa backfill metadata).

## 4. Evaluasi RBAC Modul `integration`

| Role | Permissions |
|---|---|
| `SUPER_ADMIN` | `integration.view`, `integration.manage` |
| `OWNER` | `integration.view`, `integration.manage` |
| `MANAGER` | `integration.view` |
| Lainnya (Kasir/Waiter/Kitchen/Bar) | (tidak ada) |

## 5. Risiko Race Condition, Deadlock & Kebocoran Cross-Outlet

- **Race claim worker:** Aman — baik outbox maupun inbox menggunakan `SELECT ... FOR UPDATE [OF n] SKIP LOCKED` lalu langsung menandai `PROCESSING` dalam transaksi singkat sebelum memanggil HTTP.
- **Duplicate insert:** Dicegah oleh UNIQUE `event_id`, `request_id`, `event_fingerprint`, `device_id`, dan `device_jid` dengan `ON CONFLICT DO NOTHING`.
- **Lost update receipt:** Query ACK menggunakan `COALESCE(delivered_at, NOW())` / `COALESCE(read_at, NOW())` dan syarat `IN ('SENT','DELIVERED')` sehingga status tidak regresi ke `SENT`. Catatan minor: `receipt_type`/`last_receipt_type` dapat berubah dari `'played'` ke `'read'` jika event terlambat.
- **Cross-outlet leakage:** Semua endpoint pengguna dibatasi `auth.outlet_id` dan ACK webhook dibatasi `outlet_id + device_id`.
- **SQL Injection:** `grep` pada `backend/src/` mengonfirmasi `0` pemakaian `sqlx::query` dengan `format!` atau konkatenasi string dinamis.
- **Deadlock potential:** Urutan lock konsisten (`notification_logs` lalu `notification_outbox`, terakhir `whatsapp_webhook_inbox`). Risiko sangat rendah.
- **Foreign Key / Deletion note:** `notification_logs.outbox_id` memakai `ON DELETE CASCADE` (tidak destruktif kecuali baris outbox sengaja dihapus manual).

## 6. Database GOWA (SQLite Terisolasi)
- Terletak di volume `pos_gowa_sandbox_storages`:
  - `whatsapp.db` (`600 gowauser:gowa`, 4K + WAL 169K)
  - `chatstorage.db` (`600 gowauser:gowa`, 288K + WAL 0B)
- `sqlite3` CLI tidak terpasang di container runtime GOWA (praktik minimal image yang baik). Data registry terverifikasi via log startup GOWA (`0 device records`) dan endpoint `GET /devices` (`total: 0`).
