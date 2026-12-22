# PHASE 3 — Database Migration Report (`0006_midtrans_qris.sql`)

**Status:** **TESTED ON ISOLATED COPY OF `pos_pre_phase3.dump` (NOT APPLIED TO ACTIVE DB)**

## 1. Perubahan Skema Additive
- `payments.status` `CHECK` constraint diperluas untuk mencakup `'EXPIRED'`.
- Kolom baru `payments`: `provider_order_id`, `provider_transaction_id`, `provider_status`, `environment` (`DEFAULT 'sandbox'`), `currency` (`DEFAULT 'IDR'`), `qr_code_url`, `qr_string`, `expires_at`, `paid_at`.
- Index baru: `idx_payments_provider_order_id` (partial UNIQUE), `idx_payments_outlet_order`, `idx_payments_pending_expiry`.
- Tabel baru: `payment_webhook_events` (deduplikasi `UNIQUE(provider, provider_event_ref)` & `UNIQUE(provider, payload_hash)`) dan `payment_reconciliation_logs` (`MATCHED|UPDATED|AMOUNT_MISMATCH|TERMINAL_CONFLICT|ERROR`).

## 2. Bukti Pengujian Terisolasi
Dieksekusi pada PostgreSQL 16 sementara yang dipulihkan dari `/home/rama/backups/pos-phase3/pos_pre_phase3.dump`:
```text
PRE_0006_ORDERS=1|PAYMENTS=6|RECEIPTS=4|OUTBOX=5
1:initial schema:true
2:seed dev:true
3:outbox reliability:true
4:gowa notifications:true
5:gowa review remediation:true
6:midtrans qris:true
POST_0006_ORDERS=1|PAYMENTS=6|RECEIPTS=4|OUTBOX=5
```
*(Database aktif `pos_cafe_resto` tetap di versi `5`: `LIVE_MAX_MIG=5|ORDERS=7|PAYMENTS=6|RECEIPTS=5|OUTBOX=5`.)*
