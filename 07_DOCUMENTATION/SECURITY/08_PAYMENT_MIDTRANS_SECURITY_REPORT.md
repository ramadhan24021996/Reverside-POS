# 08 — PAYMENT & MIDTRANS SECURITY REPORT (SEC-1)

| Test ID | Skenario | Expected | Actual | Status |
|---|---|---|---|---|
| `PAY-002` | Replay `POST /payments/cash` dengan `Idempotency-Key` sama | `payment_id` sama, `idempotent_replay=true` | `True`, `flag=True` | **`PASS`** |
| `PAY-003` | `POST /webhooks/midtrans` dengan `signature_key` salah | `401` | `401` | **`PASS`** |
| `PAY-011` | `kasir` mencoba `POST /payments/:id/refund` | `403` | `403` | **`PASS`** |
| Live Midtrans | Transaksi resmi Midtrans Sandbox | — | — | **`BLOCKED`** (`SERVER_KEY` kosong) |

**Catatan:** Simulasi/unit test tidak diklaim sebagai bukti integrasi resmi Midtrans.
