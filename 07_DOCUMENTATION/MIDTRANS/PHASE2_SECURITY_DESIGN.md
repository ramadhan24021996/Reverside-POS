# PHASE 2 — Midtrans QRIS Security & Outlet Isolation Design

**Project:** POS Cafe & Resto  
**Scope:** TASK 5 (Security Design) & TASK 6 (Outlet Isolation)

---

## 1. Kontrol Keamanan Utama (TASK 5)

1. **Isolasi Credential:** `MIDTRANS_*_SERVER_KEY` hanya dibaca backend; tidak pernah dikirim ke frontend, DB, atau log. `Client Key` hanya dipakai bila dibutuhkan frontend.
2. **Pemisahan Sandbox vs Production:** Fail-closed di `Config::validate()`; `PRODUCTION` tidak bisa memakai credential sandbox dan tidak ada fallback otomatis antar-environment.
3. **Verifikasi Signature Resmi Midtrans:**
   - Rumus: `hex_lower(SHA512(order_id + status_code + gross_amount + ServerKey))` dibandingkan secara **constant-time** (`subtle::ConstantTimeEq`) dengan `signature_key`.
   - Webhook gagal verifikasi dicatat ke `payment_webhook_events` (`signature_valid = false`) + `audit_logs` (`DENIED`) dan ditolak HTTP `401` tanpa mengubah status `payments`.
4. **Anti-Tampering Amount & Identity:**
   - Backend menghitung nominal dari `orders.total_amount` saat `create_qris`.
   - Saat webhook/inquiry masuk, `gross_amount` (dikonversi ke `Decimal`) **wajib sama persis** dengan `payments.amount` (`currency == 'IDR'`). Jika berbeda → tolak finalisasi, catat ke `payment_reconciliation_logs` (`AMOUNT_MISMATCH`), dan tandai untuk investigasi.
5. **Frontend Zero-Trust:** Frontend tidak memiliki endpoint untuk menandai `SUCCEEDED` tanpa bukti webhook/inquiry valid dari Midtrans.
6. **Concurrency & Race Condition (Webhook vs Inquiry vs Expire vs Refund):**
   - Seluruh jalur mutasi (`webhook`, `check`, `expire`, `refund`) wajib membuka transaksi DB dan mengunci baris `SELECT ... FROM payments WHERE id = $1 FOR UPDATE` sebelum mengevaluasi transisi state.
   - Urutan lock konsisten: `payment_webhook_events` (dedup) → `payments FOR UPDATE` → `orders FOR UPDATE` → `finalize_verified_payment_tx`.
7. **Idempotency & Anti-Duplikasi:**
   - `initiate` / `create_qris` mengecek `idempotency_key` terlebih dahulu (sama seperti `pay_cash`).
   - `receipts.payment_id` `UNIQUE` & `notification_outbox.event_id` `UNIQUE` mencegah receipt dan notifikasi GOWA ganda.
8. **Log Hygiene:** Dilarang mencatat `ServerKey`, header `Authorization`, `signature_key` mentah, atau payload PII ke log aplikasi.

---

## 2. Outlet Isolation Plan (TASK 6)

Perbaikan wajib pada seluruh query pembayaran di Phase 3:
- `initiate_electronic` / `create_qris`: `SELECT ... FROM orders WHERE id = $1 AND outlet_id = $2 FOR UPDATE`.
- `get_payment_status` & `check_payment_status` & `expire_payment`: `WHERE id = $1 AND outlet_id = $2`.
- `sandbox_simulate_callback`: `WHERE id = $1 AND outlet_id = $2`.
- `refund_payment`: `WHERE p.id = $1 AND p.outlet_id = $2 FOR UPDATE OF p`.
- `receipts` lookup: selalu verifikasi `outlet_id = auth.outlet_id`.
- `webhook` Midtrans: menyelesaikan `payment_id` & `outlet_id` dari `provider_order_id` (`payments`) secara deterministik di server — request dari outlet A tidak pernah dapat melihat atau mengubah transaksi outlet B.
