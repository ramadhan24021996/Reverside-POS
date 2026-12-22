# PHASE 28 — MIDTRANS SANDBOX READINESS

- **Status:** **`BLOCKED`**
- **Bukti:** `MIDTRANS_SANDBOX_SERVER_KEY_SET=false` pada `.env.midtrans` (mode `600`, gitignored).
- **Komponen Internal yang Sudah Siap:**
  - `MidtransProvider` Core API v2 (`POST /v2/charge`, `GET /v2/{id}/status`, `POST /v2/{id}/expire`, `POST /v2/{id}/refund`).
  - Verifikasi webhook `SHA512(order_id + status_code + gross_amount + ServerKey)` constant-time (`3/3` unit test PASS, probe invalid sig → HTTP `401`).
  - `payment_webhook_events` & `payment_reconciliation_logs` (migrasi `0006`) aktif.
  - `0` `.unwrap()` tersisa pada `backend/src/routes/payments.rs` (P13).
- **Prosedur Aman Saat Siap Menguji:**
  1. Isi `MIDTRANS_SANDBOX_SERVER_KEY` (format `SB-Mid-server-...`) langsung di `.env.midtrans` lokal — jangan kirim di chat / Git.
  2. Gunakan Cloudflare Quick Tunnel (`cloudflared tunnel --url http://127.0.0.1:8080`) tanpa sertifikat SSL sendiri; arahkan dashboard Midtrans Sandbox ke `https://<subdomain>.trycloudflare.com/api/v1/webhooks/midtrans`.
  3. Minta persetujuan operator sebelum menjalankan transaksi Sandbox eksternal (`PENDING → SETTLEMENT → EXPIRE → REFUND`).
- **Dampak Aplikasi / DB:** Tidak ada perubahan aktif dilakukan.
