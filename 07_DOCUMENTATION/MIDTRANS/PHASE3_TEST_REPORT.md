# PHASE 3 — Midtrans QRIS Test Report

**Catatan Kejujuran Audit:** Seluruh pengujian di bawah adalah **Unit Test** & **Isolated Integration Test** (bukan transaksi live ke server Midtrans Sandbox resmi karena credential Sandbox belum dipasang).

## 1. Ringkasan Suite
| Suite | Perintah / Lingkup | Hasil | Status |
|---|---|---|---|
| **POS Rust Unit Tests** | `cargo test --lib --locked && cargo check --bins --locked` | **`41 passed; 0 failed; 0 ignored`** (`58s`) | **PASS** |
| **Frontend TypeScript & Vite Build** | `npm run build` (`tsc && vite build`) | `dist/index.html`, CSS `26.14 kB`, JS `299.11 kB` | **PASS** |
| **Docker Image Build** | `docker build -t pos-backend:phase3-test` | `sha256:1716044766f15b3c3ac5be9dfaaf6c7bde9...` (`50s`) | **PASS** |
| **Isolated Integration Tests (16 kasus)** | `pos-backend:phase3-test` + restored `pos_pre_phase3.dump` + GOWA offline | **`16/16 PASS`** (`SET_STATUS=SUCCEEDED`, `EXP_STATUS=EXPIRED`, `RECEIPTS_FOR_SET=1`) | **PASS** |
| **Live Midtrans Sandbox API Test** | Membutuhkan `MIDTRANS_SANDBOX_SERVER_KEY` & persetujuan operator | — | **BLOCKED** |

## 2. Rincian 16/16 Isolated Integration Tests
1. `idempotency_replay_qris` → `200 idempotent_replay:true` (**PASS**)
2. `provider_unavailable_fails_closed` → `400`, tanpa false `SUCCEEDED` (**PASS**)
3. `cross_outlet_get_denied` → `404` (**PASS**)
4. `cross_outlet_check_denied` → `404` (**PASS**)
5. `cross_outlet_expire_denied` → `404` (**PASS**)
6. `cross_outlet_initiate_denied` → `404` (**PASS**)
7. `invalid_midtrans_signature_401` → `401` (**PASS**)
8. `wrong_order_id_404` → `404` (**PASS**)
9. `wrong_amount_rejected_400` → `400` (**PASS**)
10. `concurrent_webhook_single_settlement` → 1 settle (`200`), 1 `duplicate_ignored:true` (`200`) (**PASS**)
11. `duplicate_webhook_ignored` → `200 duplicate_ignored:true` (**PASS**)
12. `no_regression_after_succeeded` → `200 reconciliation_required:true` (**PASS**)
13. `late_settlement_flags_reconcile` → `200 reconciliation_required:true` (**PASS**)
14. `cash_payment_regression` → `200 SUCCEEDED`, `change_amount: 5000.00` (**PASS**)
15. `cross_outlet_refund_denied` → `404` (**PASS**)
16. `refund_succeeded` → `200 REFUNDED` (**PASS**)

*Catatan minor:* Pada test #7 (`OUTBOX_FOR_SET=0`), order uji yang di-seed tidak menyertakan `customer_id`/nomor telepon pelanggan sehingga tidak memicu `enqueue_notification_tx` (sesuai logika existing).
