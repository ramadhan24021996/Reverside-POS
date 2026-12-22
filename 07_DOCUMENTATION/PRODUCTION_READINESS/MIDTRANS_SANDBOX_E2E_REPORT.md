# MIDTRANS SANDBOX E2E REPORT (PHASE 5)

- **Objective:** Memvalidasi transaksi QRIS resmi terhadap `api.sandbox.midtrans.com` dan webhook SHA-512.
- **Environment:** `.env.midtrans` (mode `600`, gitignored), `PAYMENT_PROVIDER=midtrans`, `PAYMENT_ENV=sandbox`.
- **Preconditions:** `MIDTRANS_SANDBOX_SERVER_KEY` harus tersedia & tunnel HTTPS aktif untuk webhook.
- **Command Executed:** Cek boolean keberadaan key (`grep -qE '^MIDTRANS_SANDBOX_SERVER_KEY=.+' .env.midtrans`).
- **Actual Result & Evidence:** `MIDTRANS_SANDBOX_SERVER_KEY_SET=false` (`cloudflared`/`ngrok` juga belum terpasang).
- **Cakupan Internal yang Sudah PASS (sebelumnya):**
  - Unit test Midtrans SHA-512 constant-time, status mapping, dan reject invalid sig (`3/3 PASS`).
  - Live sandbox negative probe `POST /api/v1/webhooks/midtrans` (invalid sig) → HTTP `401`.
  - Sandbox Adapter E2E (`PENDING → SUCCEEDED`, 1 receipt, idempotency) → **`PASS`**.
- **Status:** **`BLOCKED`** *(external Midtrans Sandbox live call belum dapat dilakukan tanpa key).*
- **Risk Level:** HIGH (untuk go-live pembayaran QRIS).
- **Recommendation:** Isi `MIDTRANS_SANDBOX_SERVER_KEY` lokal di `.env.midtrans`, jalankan Cloudflare Quick Tunnel (`trycloudflare.com`), lalu eksekusi uji siklus penuh `PENDING → SETTLEMENT → EXPIRE → REFUND`.
