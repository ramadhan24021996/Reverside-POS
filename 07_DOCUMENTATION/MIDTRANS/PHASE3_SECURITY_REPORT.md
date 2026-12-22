# PHASE 3 — Midtrans QRIS Security Report

| Kontrol Keamanan | Bukti Implementasi & Pengujian | Status |
|---|---|---|
| **Credential Separation & Fail-Closed** | `Config::validate()` menolak `PAYMENT_ENV` kosong/invalid, key kosong, `SB-` key di `production`, dan `PAYMENT_ENV=production` saat `APP_ENV!=production` (`test_midtrans_config_fail_closed` PASS) | **PASS** |
| **Server Key Backend-Only** | Tidak ada `MIDTRANS_*_SERVER_KEY` di frontend, DB, response API, maupun log | **PASS** |
| **Signature `SHA512` Constant-Time** | `MidtransProvider::verify_midtrans_signature()` memakai `Sha512(order_id+status_code+gross_amount+ServerKey)` + `constant_time_eq()`; invalid signature → `401` | **PASS** |
| **Gross Amount & Currency Validation** | Mismatch `gross_amount`/`currency` ditolak `400` dan dicatat `AMOUNT_MISMATCH` di `payment_reconciliation_logs` | **PASS** |
| **Cross-Outlet Isolation** | Seluruh endpoint payment (`initiate`, `qris`, `get`, `check`, `expire`, `sandbox-simulate`, `refund`) memfilter `outlet_id = auth.outlet_id`; uji Outlet B → `404` | **PASS** |
| **Concurrent / Duplicate Webhook Defense** | `payment_webhook_events` UNIQUE `(provider, provider_event_ref)` & `(provider, payload_hash)` + `SELECT ... FOR UPDATE`; concurrent test → 1 settle, 1 `duplicate_ignored` | **PASS** |
| **Anti-Regression & Late Settlement** | `SUCCEEDED` tidak pernah turun; late settlement setelah `EXPIRED` ditandai `reconciliation_required:true` | **PASS** |
| **Frontend Zero-Trust** | Countdown hanya UI; tombol simulasi disembunyikan bila `provider === 'midtrans'` | **PASS** |
