# PHASE 2 — Midtrans QRIS Implementation Design

**Project:** POS Cafe & Resto  
**Workspace:** `/home/rama/Documents/POS`  
**Status:** DESIGN ONLY (belum ada perubahan kode, migrasi, atau container)

---

## 1. Verifikasi Ulang 9 Temuan Audit (TASK 1)

Seluruh 9 temuan dari Phase 1 diverifikasi 100% cocok dengan source code aktual:
1. `initiate_electronic` ([payments.rs:271-328](file:///home/rama/Documents/POS/backend/src/routes/payments.rs#L271-L328)) belum mengecek `idempotency_key` sebelum `INSERT` (berbeda dari `pay_cash` L132-149).
2. `payments.rs:278`, `371`, `532` belum menyertakan `AND outlet_id = $...`.
3. `0001_initial_schema.sql:424-425` belum memiliki `EXPIRED` pada `CHECK (status ...)` maupun kolom `expires_at`.
4. `payments.rs:27-35` belum memiliki endpoint inquiry `GET /payments/:id` atau `POST /payments/:id/check`.
5. Belum ada trait `PaymentProvider` di `backend/src/services/`.
6. `payments.rs:348-355` hanya mendukung custom `X-Signature` HMAC-SHA256, belum mendukung `SHA512` `signature_key` resmi Midtrans.
7. Belum ada tabel `payment_webhook_events` dan `payment_reconciliation_logs`.
8. `POSPage.tsx:579-594` hanya menampilkan `provider_ref` & tombol simulasi sandbox; `frontend/package.json` belum memiliki library QR generator.
9. `finalize_verified_payment_tx` (`pos_hub.rs:399-660`) sudah atomik menerbitkan `receipts` dan enqueue `PAYMENT_SUCCESS` + `RECEIPT_ISSUED` ke `notification_outbox`.

---

## 2. Arsitektur `PaymentProvider` Abstraction (TASK 2)

Modul baru yang direncanakan di `backend/src/services/payments/`:
- `mod.rs`: `PaymentProvider` async trait, DTO request/response netral-provider, `PaymentProviderError` mapping, factory `build_payment_provider(&Config)`.
- `sandbox_adapter.rs`: `SandboxAdapter` (mempertahankan perilaku existing untuk `DEBIT_CARD`, `CREDIT_CARD`, dan fallback `QRIS` bila `PAYMENT_PROVIDER=sandbox`).
- `midtrans.rs`: `MidtransProvider` memakai `reqwest::Client` (`rustls`) dengan timeout terkonfigurasi.

```rust
#[async_trait]
pub trait PaymentProvider: Send + Sync {
    fn provider_name(&self) -> &'static str;
    fn environment_name(&self) -> &'static str;
    async fn create_qris(&self, req: CreateQrisRequest) -> Result<CreateQrisResponse, ProviderError>;
    async fn get_status(&self, provider_order_id: &str) -> Result<ProviderTxStatus, ProviderError>;
    async fn expire(&self, provider_order_id: &str) -> Result<ProviderTxStatus, ProviderError>;
    async fn refund(&self, req: ProviderRefundRequest) -> Result<ProviderRefundResponse, ProviderError>;
    fn verify_webhook(&self, raw_body: &str, headers: &HeaderMap) -> Result<VerifiedWebhookEvent, ProviderError>;
}
```

### Aturan Pemilihan Provider & Environment (`Config::validate()` Fail-Closed)
- `PAYMENT_PROVIDER`: `sandbox` | `midtrans` (default sandbox tetap aman untuk dev; tidak boleh fallback diam-diam).
- `PAYMENT_ENV`: `sandbox` (`https://api.sandbox.midtrans.com`) | `production` (`https://api.midtrans.com`).
- Jika `PAYMENT_PROVIDER=midtrans`:
  - `PAYMENT_ENV` wajib `sandbox` atau `production` (kosong/tidak dikenal → tolak startup).
  - `PAYMENT_ENV=sandbox` wajib `MIDTRANS_SANDBOX_SERVER_KEY` (tidak boleh kosong/placeholder).
  - `PAYMENT_ENV=production` wajib `APP_ENV=production` **dan** `MIDTRANS_PRODUCTION_SERVER_KEY` valid; dilarang fallback ke sandbox.
- `Server Key` **tidak pernah** dikirim ke frontend atau dicetak ke log.

---

## 3. Integrasi Receipt & GOWA Outbox (TASK 9)

- `finalize_verified_payment_tx` (`pos_hub.rs:399`) tetap menjadi satu-satunya jalur penyelesaian pembayaran sukses:
  1. Dipanggil hanya setelah `MidtransProvider::verify_webhook()` (atau `get_status()` inquiry terverifikasi) memastikan status `SETTLEMENT` / `CAPTURE` dan `gross_amount == payments.amount`.
  2. Mengunci row `orders` (`FOR UPDATE`), menandai `PAID`, konsumsi stok (bila `PAYMENT_SUCCEEDED`), loyalty, dan menerbitkan tepat 1 `receipts` (`UNIQUE payment_id`).
  3. Enqueue tepat 1 `PAYMENT_SUCCESS:{payment_id}` dan 1 `RECEIPT_ISSUED:{receipt_id}` ke `notification_outbox` (`ON CONFLICT (event_id) DO NOTHING`).
  4. `run_notification_worker` tetap asynchronous; GOWA mati tidak membatalkan pembayaran.
