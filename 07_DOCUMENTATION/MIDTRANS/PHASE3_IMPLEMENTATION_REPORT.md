# PHASE 3 — Midtrans QRIS Implementation Report

**Project:** POS Cafe & Resto  
**Workspace:** `/home/rama/Documents/POS`  
**Environment:** **SANDBOX ONLY** (belum di-deploy ke container aktif)  
**Git Baseline:** `c95c674`  
**Tanggal:** 2026-12-20  
**Test Image:** `pos-backend:phase3-test` (`sha256:1716044766f15b3c3ac5be9dfaaf6c7bde9...`)

## 1. File Baru & File yang Diubah

### Baru
- [backend/migrations/0006_midtrans_qris.sql](file:///home/rama/Documents/POS/backend/migrations/0006_midtrans_qris.sql) — migrasi additive & non-destruktif (`EXPIRED`, kolom PSP, `payment_webhook_events`, `payment_reconciliation_logs`).
- [backend/src/services/payments/mod.rs](file:///home/rama/Documents/POS/backend/src/services/payments/mod.rs) — trait `PaymentProvider`, `InternalPaymentStatus`, `build_payment_provider()`, `constant_time_eq()`.
- [backend/src/services/payments/sandbox_adapter.rs](file:///home/rama/Documents/POS/backend/src/services/payments/sandbox_adapter.rs) — `SandboxAdapter` untuk kompatibilitas backward `DEBIT_CARD`, `CREDIT_CARD`, dan fallback `QRIS`.
- [backend/src/services/payments/midtrans.rs](file:///home/rama/Documents/POS/backend/src/services/payments/midtrans.rs) — `MidtransProvider` (Core API v2: `POST /v2/charge`, `GET /v2/{order_id}/status`, `POST /v2/{order_id}/expire`, `POST /v2/{order_id}/refund`, verifikasi `SHA512` `signature_key`, pemetaan status resmi + 3 unit test).

### Diubah
- [backend/src/config.rs](file:///home/rama/Documents/POS/backend/src/config.rs) — env `PAYMENT_PROVIDER`, `PAYMENT_ENV`, `MIDTRANS_*`, validasi fail-closed tanpa fallback lintas environment + unit test `test_midtrans_config_fail_closed`.
- [backend/src/services/mod.rs](file:///home/rama/Documents/POS/backend/src/services/mod.rs) — export modul `payments`.
- [backend/src/routes/payments.rs](file:///home/rama/Documents/POS/backend/src/routes/payments.rs) — route baru `POST /payments/qris`, `GET /payments/:id`, `POST /payments/:id/check`, `POST /payments/:id/expire`, `POST /webhooks/midtrans`; cek `idempotency_key` sebelum `INSERT`; filter `AND outlet_id = auth.outlet_id` pada `initiate`, `get`, `check`, `expire`, `sandbox_simulate`, `refund`; mempertahankan `pay_cash` & `finalize_verified_payment_tx`.
- [frontend/package.json](file:///home/rama/Documents/POS/frontend/package.json) & [package-lock.json](file:///home/rama/Documents/POS/frontend/package-lock.json) — tambah `qrcode.react`.
- [frontend/src/components/pages/POSPage.tsx](file:///home/rama/Documents/POS/frontend/src/components/pages/POSPage.tsx) — render QR Code SVG (`QRCodeSVG` / `qr_code_url`), countdown `expires_at`, tombol `Cek Status` & `Batalkan QR`, dan menyembunyikan tombol simulasi saat `provider === 'midtrans'`.
- [.env.example](file:///home/rama/Documents/POS/.env.example) — dokumentasi variabel env `PAYMENT_PROVIDER`, `PAYMENT_ENV`, `MIDTRANS_*`.

## 2. Konfigurasi Sandbox (TASK 9 — Tanpa Secret)
Tambahkan ke file `.env` lokal (`chmod 600`, gitignored) saat operator menyetujui deployment sandbox:
```env
PAYMENT_PROVIDER=midtrans
PAYMENT_ENV=sandbox
MIDTRANS_SANDBOX_SERVER_KEY=<isi_lokal_sandbox_server_key>
MIDTRANS_SANDBOX_CLIENT_KEY=<isi_lokal_sandbox_client_key>
MIDTRANS_HTTP_TIMEOUT_SECONDS=15
MIDTRANS_PAYMENT_EXPIRY_MINUTES=15
```
Jangan menempelkan Server Key ke chat atau commit ke Git.
