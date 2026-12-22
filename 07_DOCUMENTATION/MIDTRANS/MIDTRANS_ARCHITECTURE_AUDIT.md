# MIDTRANS ARCHITECTURE AUDIT (PHASE 1 — READ-ONLY)

**Project:** POS Cafe & Resto ↔ Midtrans QRIS Dynamic  
**Tanggal/Waktu:** 2026-12-20 14:58 WIB  
**Working Directory:** `/home/rama/Documents/POS`  
**Git Baseline:** `c95c674` (Phase 2 GOWA aktif)  
**Mode:** **READ-ONLY** (tidak mengubah source code, database, maupun container)

---

## Ringkasan Jawaban 12 Pertanyaan Audit (§23)

### 1. Bagaimana payment architecture saat ini?
- Diimplementasikan pada [backend/src/routes/payments.rs](file:///home/rama/Documents/POS/backend/src/routes/payments.rs) (636 baris) dan [backend/src/services/pos_hub.rs](file:///home/rama/Documents/POS/backend/src/services/pos_hub.rs) (`finalize_verified_payment_tx`, L399–660).
- Endpoint yang tersedia di bawah `/api/v1`:
  - `GET /payments` (`payment.view`)
  - `POST /payments/cash` (`payment.create`) — tunai langsung `SUCCEEDED`
  - `POST /payments/initiate` (`payment.create`) — elektronik (`QRIS | DEBIT_CARD | CREDIT_CARD`), membuat record `PENDING` dengan `provider='SANDBOX_ADAPTER'`
  - `POST /payments/:id/sandbox-simulate` (`payment.create`) — menandatangani webhook internal dengan `PAYMENT_WEBHOOK_SECRET` khusus `provider_mode='SANDBOX'`
  - `POST /payments/webhook` — verifikasi HMAC-SHA256 (`X-Signature`), update `payments`, dan memanggil `finalize_verified_payment_tx`
  - `POST /payments/:id/refund` (`payment.refund`)
- **Belum ada trait abstraksi `PaymentProvider`** dan belum ada klien HTTP ke PSP eksternal (Midtrans).

### 2. Apakah QRIS sudah tersedia?
- **Baru tersedia sebagai `SANDBOX_ADAPTER` internal** (`payments.rs:267, 304, 338`), bukan Dynamic QRIS dari Midtrans.
- `POST /payments/initiate` mengembalikan `"qr_payload": "SANDBOX-QRIS:{provider_ref}:{total_amount}"` (string sintetis).
- Frontend ([POSPage.tsx](file:///home/rama/Documents/POS/frontend/src/components/pages/POSPage.tsx), [OrdersPage.tsx](file:///home/rama/Documents/POS/frontend/src/components/pages/OrdersPage.tsx), [PaymentsPage.tsx](file:///home/rama/Documents/POS/frontend/src/components/pages/PaymentsPage.tsx)) menampilkan tombol `QRIS`, menampilkan teks `qr_payload`, serta tombol simulasi sandbox; **belum** merender gambar QR Code/URL Midtrans maupun countdown masa berlaku.

### 3. Bagaimana struktur tabel `payments`?
Didefinisikan di `backend/migrations/0001_initial_schema.sql:409-443`:
- **`payments`:** `id` (UUID PK), `outlet_id` (FK `outlets`), `order_id` (FK `orders`), `shift_id` (FK `cashier_shifts`), `payment_ref` (`VARCHAR(64) UNIQUE`), `method` (`CASH|QRIS|DEBIT_CARD|CREDIT_CARD`), `provider` (`VARCHAR(40)`), `provider_mode` (`INTERNAL|SANDBOX|LIVE`), `provider_ref` (`VARCHAR(120)`), `amount` (`NUMERIC(14,2) > 0`), `tendered_amount`, `change_amount`, `status` (`INITIATED|PENDING|SUCCEEDED|FAILED|CANCELLED|REFUND_PENDING|PARTIALLY_REFUNDED|REFUNDED`), `refunded_amount`, `idempotency_key` (`VARCHAR(120) UNIQUE`), `failure_reason`, `created_by`, `verified_at`, `created_at`, `updated_at`.
- **`payment_attempts`:** `id`, `payment_id` (FK `payments`), `attempt_number`, `status`, `payload` (`JSONB`), `created_at`.
- **`refunds`:** `id`, `outlet_id`, `payment_id`, `order_id`, `amount`, `reason`, `created_by`, `created_at`.
- **Gap skema untuk Midtrans QRIS:** belum ada `EXPIRED` pada `CHECK (status ...)`, belum ada `expires_at`, `qr_code_url`/`qr_string`, `provider_transaction_id`, `currency`, `environment`, `paid_at`, serta tabel `payment_webhook_events` & `payment_reconciliation_logs` (atau kolom metadata setara).

### 4. Apakah sudah ada payment webhook?
- **Ya**, `POST /api/v1/payments/webhook` (`payments.rs:394-506`), tetapi saat ini memakai format custom `X-Signature = HMAC_SHA256(body, PAYMENT_WEBHOOK_SECRET)` dengan JSON `{provider_ref, status, reason}`.
- **Belum mendukung** format resmi webhook Midtrans (`signature_key = SHA512(order_id + status_code + gross_amount + ServerKey)`), validasi `gross_amount` vs `payments.amount`, maupun pemetaan status resmi Midtrans (`settlement`/`capture` vs `pending` vs `deny`/`cancel`/`expire`).

### 5. Apakah sudah ada idempotency?
- **`pay_cash` (`payments.rs:132-149`):** **Sudah** memeriksa `payments.idempotency_key` sebelum `INSERT`.
- **`payment_webhook` (`payments.rs:443-450`):** **Sudah** idempotent bila `cur_status == 'SUCCEEDED'` (`duplicate_ignored: true`).
- **Gap `initiate_electronic` (`payments.rs:271-328`):** **BELUM** memeriksa `idempotency_key` sebelum `INSERT`, sehingga request ulang dengan `Idempotency-Key` sama akan memicu error unique constraint DB, bukan mengembalikan transaksi `PENDING` yang sudah dibuat.

### 6. Apakah receipt terhubung dengan payment?
- **Ya.** `receipts` (`0001_initial_schema.sql:457-466`) memiliki `payment_id UUID NOT NULL UNIQUE REFERENCES payments(id)` dan `receipt_number VARCHAR(64) NOT NULL UNIQUE`.
- `finalize_verified_payment_tx` (`pos_hub.rs:399-660`) menerbitkan receipt secara idempotent (`ON CONFLICT` / cek existing) hanya ketika pembayaran terverifikasi `SUCCEEDED`.

### 7. Apakah GOWA outbox sudah asynchronous?
- **Ya.** `finalize_verified_payment_tx` (`pos_hub.rs:602-650`) hanya memasukkan event `PAYMENT_SUCCESS` dan `RECEIPT_ISSUED` ke `notification_outbox` dalam transaksi PostgreSQL yang sama (`enqueue_notification_tx`).
- Pengiriman ke GOWA dikerjakan terpisah oleh background worker `run_notification_worker` (`gowa.rs:1150`), sehingga kegagalan GOWA **tidak** memblokir atau membatalkan pembayaran yang sudah commit.

### 8. Perubahan apa saja yang diperlukan?
1. **Provider Abstraction & `MidtransProvider` (`backend/src/services/`):**
   - Trait `PaymentProvider` + implementasi resmi Midtrans Core API (`POST /v2/charge` dengan `payment_type: "qris"`, `GET /v2/{order_id}/status`, `POST /v2/{order_id}/expire`).
   - Pemisahan environment fail-closed (`PAYMENT_PROVIDER`, `PAYMENT_ENV=sandbox|production`, `MIDTRANS_SANDBOX_SERVER_KEY/CLIENT_KEY`, `MIDTRANS_PRODUCTION_SERVER_KEY/CLIENT_KEY`, tanpa fallback lintas env).
2. **Perbaikan `payments.rs`:**
   - Idempotency lookup sebelum `INSERT` pada pembuatan QRIS (`initiate_electronic` &/atau endpoint QRIS terpadu).
   - Tambahkan filter `AND outlet_id = $...` pada `initiate_electronic`, `sandbox_simulate_callback`, dan `refund_payment` (menutup celah cross-outlet).
   - Endpoint inquiry status (`GET /api/v1/payments/:id` & `POST /api/v1/payments/:id/check`) + endpoint webhook resmi Midtrans (`POST /api/v1/webhooks/midtrans`) dengan verifikasi `SHA512(order_id + status_code + gross_amount + ServerKey)`, validasi `gross_amount`, dan proteksi transisi mundur.
3. **Frontend QRIS UX (`frontend/src/`):**
   - Render QR Code visual dari response Midtrans (`actions` `generate-qr-code` URL / `qr_string`), countdown `expires_at`, status `PENDING`/`EXPIRED`/`FAILED`/`SUCCEEDED`, serta tombol periksa status (bukan tombol "simulate success" untuk mode Midtrans).

### 9. Apakah migration diperlukan?
- **Ya (additive & non-destruktif, `0006_midtrans_qris.sql`):**
  - Memperbarui `CHECK` constraint `payments.status` agar mencakup `EXPIRED` (dan `CREATED` bila dipakai) tanpa menghapus data existing.
  - Menambah kolom additive pada `payments`: `provider_transaction_id`, `provider_order_id`, `environment`, `currency`, `qr_code_url`, `qr_string`, `expires_at`, `paid_at`.
  - Menambah tabel `payment_webhook_events` (deduplikasi & `payload_hash` + `signature_valid`) dan `payment_reconciliation_logs` (atau kolom metadata setara), serta opsi `outlet_payment_configs` untuk multi-outlet merchant mapping di masa depan.

### 10. Apakah ada risiko pada transaksi POS existing?
- **Rendah bila additive:** `pay_cash` (`CASH`) dan `DEBIT_CARD`/`CREDIT_CARD` `SANDBOX_ADAPTER` tetap dipertahankan.
- **Risiko yang harus dijaga:** tidak boleh mengubah `finalize_verified_payment_tx` secara destruktif, tidak boleh mengizinkan status `SUCCESS` berubah mundur, dan wajib memastikan semua order existing tetap kompatibel dengan `payments` yang sudah ada (`7` orders, `6` payments).

### 11. Bagaimana strategi Sandbox ke Production?
- Konfigurasi terpisah per environment (`PAYMENT_ENV=sandbox` → `https://api.sandbox.midtrans.com`, `PAYMENT_ENV=production` → `https://api.midtrans.com`) dengan `Config::validate()` fail-closed (menolak credential kosong/placeholder atau fallback otomatis).
- `pos-backend` sudah terhubung ke `pos_pos_edge` (memiliki akses outbound HTTPS untuk memanggil API Midtrans) sambil tetap menjaga `pos_pos_internal` & `pos_gowa_internal` terisolasi.
- Aktivasi Production hanya setelah seluruh test case `MT-001`–`MT-015` di Sandbox Midtrans lulus dan mendapat persetujuan eksplisit operator.

### 12. Bagaimana dukungan multi-outlet?
- Setiap tabel payment (`payments`, `refunds`, `receipts`) sudah memiliki `outlet_id`.
- Perubahan di Phase 3 akan menambahkan filter `outlet_id` di seluruh query payment yang sempat terlewat (`initiate_electronic`, `sandbox_simulate_callback`, `refund_payment`), serta menyiapkan struktur merchant mapping per outlet agar kelak mendukung 1 merchant pusat maupun merchant berbeda per outlet.

---

## Checkpoint Persetujuan Operator (STOP Sebelum Phase 2)

Sesuai §21 & §23 `MIDTRANS QRIS INTEGRATION.md`, implementasi **belum dimulai**. Untuk melanjutkan ke **PHASE 2 (Implementation Plan)** dan **PHASE 3 (Sandbox Implementation)**:
1. Mohon konfirmasi persetujuan Anda terhadap hasil audit di atas untuk lanjut ke **PHASE 2 (Implementation, Migration, Rollback & Test Plan)**.
2. Untuk pengujian live di **PHASE 4 (Midtrans Sandbox)** nantinya, mohon siapkan (tanpa mengirimkannya di chat publik jika sensitif, atau berikan via `.env` lokal sesuai instruksi aman):
   - **Midtrans Sandbox Server Key** & **Client Key** (jangan pernah taruh di source code/Git).
   - Konfirmasi apakah URL webhook Midtrans Sandbox dapat menjangkau endpoint lokal (atau akan diuji via simulator resmi Midtrans Dashboard + inquiry `GET /v2/{order_id}/status`).
3. *(Pengingat G4)* Jika Anda masih ingin menyelesaikan **G4 WhatsApp QR Pairing**, beri tahu saya saat ingin men-generate ulang QR `pos-sandbox-1` (QR sebelumnya sudah kedaluwarsa setelah 30 detik).
