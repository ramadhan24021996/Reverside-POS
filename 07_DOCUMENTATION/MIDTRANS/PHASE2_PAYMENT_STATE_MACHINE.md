# PHASE 2 — Payment State Machine (Midtrans QRIS)

## 1. Pemetaan Status Midtrans → Internal POS

| `transaction_status` Midtrans | `fraud_status` | `provider_status` | Status Internal POS | Aksi POS |
|---|---|---|---|---|
| `pending` | — | `pending` | `PENDING` | Menunggu pembayaran; tampilkan QR |
| `settlement` | `accept` / kosong | `settlement` | `SUCCEEDED` | Panggil `finalize_verified_payment_tx` (receipt + outbox) |
| `capture` | `accept` | `capture` | `SUCCEEDED` | Panggil `finalize_verified_payment_tx` |
| `capture` | `challenge` | `capture` | `PENDING` | Tandai perlu review (`payment_reconciliation_logs`), belum `SUCCEEDED` |
| `expire` | — | `expire` | `EXPIRED` | QR hangus; order tetap belum lunas |
| `cancel` | — | `cancel` | `CANCELLED` | Dibatalkan oleh merchant/kasir |
| `deny` | — | `deny` | `FAILED` | Ditolak provider/FDS |
| `refund` | — | `refund` | `REFUNDED` | Rekonsiliasi / refund penuh |
| `partial_refund` | — | `partial_refund` | `PARTIALLY_REFUNDED` | Rekonsiliasi / refund parsial |
| *(status tak dikenal)* | — | raw | *(tidak diubah)* | Tolak transisi ke `SUCCEEDED`; catat untuk rekonsiliasi |

## 2. Aturan Transisi & Race Condition

| Current POS Status | Incoming Status | Diizinkan? | Penanganan |
|---|---|---|---|
| `INITIATED` | `PENDING` | **YES** | Simpan `provider_transaction_id`, `qr_code_url`/`qr_string`, `expires_at` |
| `PENDING` | `SUCCEEDED` | **YES** | Atomik: update `SUCCEEDED`, `paid_at=NOW()`, `verified_at=NOW()`, `finalize_verified_payment_tx` |
| `PENDING` | `EXPIRED` / `FAILED` / `CANCELLED` | **YES** | Update status & `failure_reason` |
| `SUCCEEDED` | `PENDING` / `EXPIRED` / `FAILED` / `CANCELLED` | **NO** | Tolak regresi; catat ke `payment_reconciliation_logs` (`TERMINAL_CONFLICT`) |
| `SUCCEEDED` | `SUCCEEDED` (duplikat) | **IDEMPOTENT** | Return `200 duplicate_ignored: true`, tanpa receipt/outbox baru |
| `EXPIRED` / `FAILED` | `SUCCEEDED` (late settlement!) | **RECONCILE** | Jangan langsung ubah; verifikasi via `GET /v2/{order_id}/status` dan catat `payment_reconciliation_logs` untuk rekonsiliasi manual terkontrol |
| `SUCCEEDED` | `PARTIALLY_REFUNDED` / `REFUNDED` | **YES** | Hanya lewat alur refund terotorisasi + audit log |
