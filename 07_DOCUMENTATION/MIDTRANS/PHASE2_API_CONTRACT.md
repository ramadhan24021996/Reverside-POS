# PHASE 2 — Midtrans & POS Payment API Contract

**Sumber Verifikasi Resmi:** Dokumentasi Midtrans Core API v2 (`docs.midtrans.com`).

---

## 1. Kontrak Upstream Midtrans Core API v2

Auth seluruh endpoint API Midtrans: `Authorization: Basic base64("<ServerKey>:")`, `Accept: application/json`, `Content-Type: application/json`. Timeout HTTP: `MIDTRANS_HTTP_TIMEOUT_SECONDS` (default `15s`).

| Operasi | Method & Path Midtrans | Request Utama | Response Utama | Retry / Idempotency |
|---|---|---|---|---|
| **Create QRIS** | `POST /v2/charge` | `{"payment_type":"qris","transaction_details":{"order_id":"<payment_ref>","gross_amount":50000},"custom_expiry":{"expiry_duration":15,"unit":"minute"}}` | `status_code:"201"`, `transaction_id`, `order_id`, `gross_amount:"50000.00"`, `transaction_status:"pending"`, `expiry_time`, `actions[{name:"generate-qr-code",url}]`, `qr_string` | **JANGAN retry create membabi-buta** saat timeout; lakukan `GET /v2/{order_id}/status` lebih dulu sebelum retry! |
| **Check Status** | `GET /v2/{order_id}/status` | *(path `provider_order_id`)* | `status_code`, `transaction_id`, `order_id`, `gross_amount`, `transaction_status`, `fraud_status` | Aman di-retry (idempotent `GET`) |
| **Expire QRIS** | `POST /v2/{order_id}/expire` | *(path `provider_order_id`)* | `transaction_status:"expire"` (atau error bila sudah terminal) | Idempotent di sisi POS via status lokal + inquiry |
| **Refund** | `POST /v2/{order_id}/refund` | `{"refund_key":"<refund_id>","amount":50000,"reason":"..."}` *(khusus `settlement`)* | `status_code`, `refund_key`, `transaction_status:"refund"|"partial_refund"` | Idempotent via `refund_key` unik |
| **Webhook Notification** | `POST /api/v1/webhooks/midtrans` *(ke POS)* | JSON Midtrans berisi `order_id`, `status_code`, `gross_amount`, `signature_key`, `transaction_id`, `transaction_status`, `fraud_status` | POS membalas `200 {"ok":true}` bila valid/duplikat, `401` bila signature invalid, `400` bila payload rusak | Idempotent via `payment_webhook_events` + `FOR UPDATE` |

---

## 2. Kontrak API POS Backend (`/api/v1`)

Mempertahankan route existing dan menambah endpoint terstandar:

| Endpoint POS | Permission | Keterangan |
|---|---|---|
| `POST /api/v1/payments/qris` | `payment.create` | Membuat transaksi QRIS Dynamic (menggunakan `Idempotency-Key` & `outlet_id`, nominal diambil 100% dari `orders.total_amount` di DB). Juga diselaraskan dengan `POST /api/v1/payments/initiate` (`method="QRIS"`). |
| `GET /api/v1/payments/:payment_id` | `payment.view` | Mengambil status pembayaran terbaru milik `auth.outlet_id` (beserta `expires_at`, `qr_code_url`/`qr_string`, `receipt_id`). |
| `POST /api/v1/payments/:payment_id/check` | `payment.view` / `payment.create` | Inquiry langsung ke Midtrans `GET /v2/{provider_order_id}/status`, melakukan rekonsiliasi atomik jika ada perubahan status valid, dan mengembalikan status terbaru. |
| `POST /api/v1/payments/:payment_id/expire` | `payment.create` | Membatalkan/menghanguskan QRIS `PENDING` milik `auth.outlet_id` melalui Midtrans `POST /v2/{id}/expire`. |
| `POST /api/v1/webhooks/midtrans` | Public (Signed) | Menerima HTTP notification dari Midtrans; **wajib** verifikasi `signature_key = SHA512(order_id + status_code + gross_amount + ServerKey)`. |

- `POST /api/v1/payments/:id/sandbox-simulate` tetap dibatasi hanya untuk `provider_mode = 'SANDBOX'` dan `provider = 'SANDBOX_ADAPTER'` (ditolak `403` untuk transaksi `midtrans`).
