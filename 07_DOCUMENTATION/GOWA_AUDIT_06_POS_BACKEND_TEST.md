# GOWA Audit 06 — POS Backend Test Report

**Tanggal Audit:** 2026-12-20  
**Perintah:** `cargo test --lib --locked` (Docker `rust:bookworm@sha256:ee8a3230f0354f37138a93947f3e75893448215e160623e125340aa2da114b1d`)  
**Cleanup:** `backend/target` dihapus otomatis via `alpine:3.20` setelah test selesai  
**Database Aktif:** **Tidak disentuh** oleh test unit ini

## 1. Ringkasan Eksekusi

| Metrik | Nilai |
|---|---|
| Exit Code | `0` |
| Compile Time | `31.93s` |
| Test Execution Time | `0.00s` |
| Total Durasi (termasuk pull & cleanup) | `75s` |
| Total Tests | **22** |
| Passed | **22** |
| Failed | **0** |
| Ignored | **0** |

## 2. Daftar Test yang Lulus

- **Config (`4/4`):** `test_prod_rejects_dev_db_password`, `test_prod_rejects_dev_webhook_secret`, `test_prod_rejects_dev_seed`, `test_prod_valid_config_passes`
- **Domain (`7/7`):** `test_cash_reconciliation`, `test_loyalty_points`, `test_order_state_machine`, `test_order_totals_with_tax_and_service`, `test_order_totals_zero_tax`, `test_prep_item_state_machine`, `test_unit_conversion`
- **Security/Realtime (`2/2`):** `test_rate_limiter_enforces_limit_and_isolates_keys`, `test_sse_ticket_is_single_use`
- **GOWA Integration (`9/9`):** `test_backoff_and_dead_letter`, `test_gowa_v10_signatures`, `test_normalize_device_jid`, `test_normalize_phone_id`, `test_parse_gowa_send_response_requires_message_id`, `test_receipt_type_classification`, `test_render_message_templates`, `test_timestamp_overflow_safe`, `test_validate_request_id`

## 3. Gap Cakupan Pengujian POS Backend

- **Unit test murni:** **VERIFIED (`22/22 PASS`)**.
- **Automated DB/Integration tests (`backend/tests/`):** **NOT VERIFIED / BELUM TERSEDIA**. Belum ada integration test suite terisolasi berbasis database test khusus untuk:
  - Transaksi outbox atomik (`persist_sent_atomic` / `mark_delivery_failed`).
  - Durable webhook inbox (`RECEIVED` → `PROCESSING` → `RETRY` → `DEAD_LETTER`).
  - Stale lock recovery (`recover_stale_processing_locks`).
  - Multi-outlet isolation (2 outlet berbeda secara simultan).
  - Endpoint HTTP webhook end-to-end otomatis (`cargo test`).
- **SQLx compatibility:** Kompilasi `--locked` memakai runtime parameterized query `sqlx::query` (bukan compile-time `query!` macro). Kompatibel terhadap skema `0001`–`0005`.
- **Catatan `Config::validate()`:** Belum ada unit test maupun aturan yang menolak `GOWA_WEBHOOK_SECRET` kosong/lemah di `APP_ENV=production` ketika `GOWA_BASE_URL` diaktifkan.
