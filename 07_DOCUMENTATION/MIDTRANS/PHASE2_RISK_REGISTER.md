# PHASE 2 — Midtrans QRIS Risk Register

| ID | Risiko | Severity | Mitigasi dalam Rancangan | Status |
|---|---|---|---|---|
| `MR-01` | Double-charge saat `POST /v2/charge` timeout | **HIGH** | Jangan retry `POST /v2/charge` secara otomatis; selalu cek `GET /v2/{order_id}/status` terlebih dahulu | Resolved by design |
| `MR-02` | Spoofed webhook menandai order `PAID` tanpa bayar | **CRITICAL** | Verifikasi `SHA512(order_id+status_code+gross_amount+ServerKey)` constant-time + cek `gross_amount == payments.amount` | Resolved by design |
| `MR-03` | Cross-outlet payment access (`initiate`, `simulate`, `refund`) | **HIGH** | Wajibkan filter `AND outlet_id = auth.outlet_id` di seluruh query SQL | Resolved by design |
| `MR-04` | Race condition webhook bersamaan dengan `check` / `expire` | **MEDIUM** | `SELECT ... FROM payments WHERE id = $1 FOR UPDATE` + `payment_webhook_events` UNIQUE constraint | Resolved by design |
| `MR-05` | Late settlement setelah QR `EXPIRED` | **MEDIUM** | Jangan auto-mark `SUCCEEDED` atau diam-diam abaikan; verifikasi ke Midtrans + catat `payment_reconciliation_logs` | Resolved by design |
| `MR-06` | Webhook Midtrans Sandbox tidak bisa menjangkau `localhost` lokal | **MEDIUM** | Sediakan `POST /api/v1/payments/:id/check` (`GET /v2/{id}/status`) & dokumentasikan kebutuhan tunnel HTTPS terkontrol jika menguji webhook langsung | Requires operator review |
| `MR-07` | Kebocoran `ServerKey` di frontend/log/Git | **HIGH** | `ServerKey` backend-only via `.env` (`600`, gitignored), fail-closed `Config::validate()`, redaksi log | Resolved by design |
| `MR-08` | Kegagalan GOWA memblokir pembayaran sukses | **MEDIUM** | Tetap gunakan `enqueue_notification_tx` asynchronous di dalam `finalize_verified_payment_tx` | Resolved by design |
