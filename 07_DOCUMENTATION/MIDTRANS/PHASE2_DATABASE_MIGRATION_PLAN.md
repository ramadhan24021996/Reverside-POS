# PHASE 2 — Midtrans QRIS Database Migration Design

**Project:** POS Cafe & Resto  
**Target Migration:** `backend/migrations/0006_midtrans_qris.sql` *(BELUM DIBUAT / BELUM DIJALANKAN)*  
**Prinsip:** Additive, non-destruktif, kompatibel dengan data `0001`–`0005`.

---

## 1. Migration UP (Rancangan `0006_midtrans_qris.sql`)

### A. Perluasan Tabel `payments`
Kolom yang **sudah ada** di `0001_initial_schema.sql:409-433` (TIDAK dibuat ulang): `id`, `outlet_id`, `order_id`, `shift_id`, `payment_ref`, `method`, `provider`, `provider_mode`, `provider_ref`, `amount`, `tendered_amount`, `change_amount`, `status`, `refunded_amount`, `idempotency_key`, `failure_reason`, `created_by`, `verified_at`, `created_at`, `updated_at`.

Perubahan additive pada `payments`:
- Perbarui `CHECK` constraint `status` agar mencakup `'EXPIRED'` (selain `'INITIATED','PENDING','SUCCEEDED','FAILED','CANCELLED','REFUND_PENDING','PARTIALLY_REFUNDED','REFUNDED'`).
- Tambah kolom:
  - `provider_order_id VARCHAR(120)` (unik per transaksi provider, mis. `payment_ref`)
  - `provider_transaction_id VARCHAR(120)` (ID transaksi dari Midtrans)
  - `provider_status VARCHAR(40)` (`pending`, `settlement`, `capture`, `expire`, `cancel`, `deny`, `refund`, `partial_refund`)
  - `environment VARCHAR(16) NOT NULL DEFAULT 'sandbox'` (`sandbox` | `production` | `internal`)
  - `currency VARCHAR(8) NOT NULL DEFAULT 'IDR'`
  - `qr_code_url TEXT`
  - `qr_string TEXT`
  - `expires_at TIMESTAMPTZ`
  - `paid_at TIMESTAMPTZ`
- Index baru:
  - `CREATE UNIQUE INDEX IF NOT EXISTS idx_payments_provider_order_id ON payments(provider_order_id) WHERE provider_order_id IS NOT NULL;`
  - `CREATE INDEX IF NOT EXISTS idx_payments_pending_expiry ON payments(status, expires_at) WHERE status = 'PENDING' AND expires_at IS NOT NULL;`

### B. Tabel Baru `payment_webhook_events`
- `id UUID PRIMARY KEY DEFAULT gen_random_uuid()`
- `provider VARCHAR(40) NOT NULL`
- `provider_event_ref VARCHAR(160) NOT NULL` (contoh: `midtrans:{transaction_id}:{transaction_status}:{status_code}`)
- `provider_order_id VARCHAR(120)`
- `payment_id UUID REFERENCES payments(id)`
- `outlet_id UUID REFERENCES outlets(id)`
- `payload_hash VARCHAR(64) NOT NULL` (SHA-256 raw body)
- `payload JSONB NOT NULL` (disanitasi tanpa secret/header auth)
- `signature_valid BOOLEAN NOT NULL`
- `processing_status VARCHAR(24) NOT NULL DEFAULT 'RECEIVED'` (`RECEIVED|PROCESSED|IGNORED|FAILED|RECONCILE`)
- `error_message TEXT`
- `received_at TIMESTAMPTZ NOT NULL DEFAULT NOW()`
- `processed_at TIMESTAMPTZ`
- Constraint deduplikasi: `UNIQUE (provider, provider_event_ref)` + `UNIQUE (provider, payload_hash)`.

### C. Tabel Baru `payment_reconciliation_logs`
- `id UUID PRIMARY KEY DEFAULT gen_random_uuid()`
- `outlet_id UUID NOT NULL REFERENCES outlets(id)`
- `payment_id UUID NOT NULL REFERENCES payments(id)`
- `provider VARCHAR(40) NOT NULL`
- `provider_transaction_id VARCHAR(120)`
- `local_status VARCHAR(24) NOT NULL`
- `provider_status VARCHAR(40) NOT NULL`
- `reconciliation_result VARCHAR(40) NOT NULL` (`MATCHED|UPDATED|AMOUNT_MISMATCH|TERMINAL_CONFLICT|ERROR`)
- `details TEXT`
- `actor_username VARCHAR(64)`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()`

---

## 2. Migration DOWN (Fail-Safe)
- Karena data `payments` transaksi nyata/sandbox tidak boleh dihapus diam-diam, `DOWN` **hanya** menonaktifkan fitur via rollback aplikasi (`PAYMENT_PROVIDER=sandbox`) tanpa menjalankan `DROP TABLE` atau `DROP COLUMN` pada data pembayaran yang sudah tercatat.
- Bila rollback skema benar-benar dibutuhkan di environment test kosong, tabel baru (`payment_reconciliation_logs`, `payment_webhook_events`) hanya boleh di-drop setelah verifikasi `0` baris.

## 3. Keselamatan Migrasi & Kompatibilitas
- **Data lama (`orders=7, payments=6`):** Semua kolom baru nullable atau ber-`DEFAULT` sehingga tidak memerlukan rewrite tabel besar dan tidak merusak baris `INTERNAL`/`SANDBOX_ADAPTER` lama.
- **Lock risk:** `ALTER TABLE payments` pada `6` baris selesai dalam `<10ms`. Tetap wajib didahului `pg_dump -Fc` dan `pg_restore -l`.
