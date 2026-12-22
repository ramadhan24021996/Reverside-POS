# G5 — QRIS Payment Architecture Audit

**Tanggal/Waktu:** 2026-12-20 14:48 WIB  
**Environment:** Sandbox (`APP_ENV=development`)  
**Git Baseline:** `c95c674`  
**Mode:** **READ-ONLY** (tidak membuat transaksi atau mengubah implementasi)

---

## 1. Inventaris Implementasi Payment POS Aktual (`C1`)

| Area | Lokasi File | Implementasi Aktual | Status |
|---|---|---|---|
| **Payment Routes** | [backend/src/routes/payments.rs](file:///home/rama/Documents/POS/backend/src/routes/payments.rs) | `GET /payments`, `POST /payments/cash`, `POST /payments/initiate`, `POST /payments/:id/sandbox-simulate`, `POST /payments/webhook`, `POST /payments/:id/refund` | **IMPLEMENTED** |
| **Database Schema** | `backend/migrations/0001_initial_schema.sql:409-443` | `payments` (`method IN ('CASH','QRIS','DEBIT_CARD','CREDIT_CARD')`, `provider`, `provider_mode IN ('INTERNAL','SANDBOX','LIVE')`, `provider_ref`, `status`, `idempotency_key UNIQUE`, `verified_at`), `payment_attempts`, `refunds` | **IMPLEMENTED** |
| **Payment Finalization & Receipt** | `backend/src/services/pos_hub.rs:399` (`finalize_verified_payment_tx`) | Mengunci order, menandai `PAID`, mengurangi stok (sesuai `stock_deduction_trigger='PAYMENT_SUCCEEDED'`), menghitung loyalty, menerbitkan `receipts`, dan enqueue `PAYMENT_SUCCESS` + `RECEIPT_ISSUED` ke `notification_outbox` dalam 1 transaksi DB | **IMPLEMENTED** |
| **Webhook Verification** | `payments.rs:348-355, 402-505` | Verifikasi HMAC-SHA256 (`X-Signature`) dengan `PAYMENT_WEBHOOK_SECRET`, constant-time `mac.verify_slice()`, idempotent jika `cur_status == 'SUCCEEDED'` (`duplicate_ignored: true`), tidak bisa regresi ke `PENDING` | **IMPLEMENTED** |
| **Sandbox Simulator** | `payments.rs:364-392` | `POST /payments/:id/sandbox-simulate` menandatangani payload dengan `PAYMENT_WEBHOOK_SECRET` dan memanggil `process_webhook_inner` (ditolak `403` jika `provider_mode != 'SANDBOX'`) | **IMPLEMENTED (Sandbox only)** |
| **Audit Logs** | `payments.rs:620`, `pos_hub.rs` | Perubahan status & refund tercatat pada `audit_logs` dan `payment_attempts` | **IMPLEMENTED** |
| **Frontend Payment UI** | [POSPage.tsx](file:///home/rama/Documents/POS/frontend/src/components/pages/POSPage.tsx), [OrdersPage.tsx](file:///home/rama/Documents/POS/frontend/src/components/pages/OrdersPage.tsx), [PaymentsPage.tsx](file:///home/rama/Documents/POS/frontend/src/components/pages/PaymentsPage.tsx) | Pilihan `CASH | QRIS | DEBIT_CARD | CREDIT_CARD`; menampilkan `qr_payload` teks dan tombol simulasi webhook sandbox; **tidak** menentukan sukses sendiri dari frontend | **IMPLEMENTED (Sandbox UI)** |

---

## 2. Identifikasi Payment Provider & Fitur QRIS (`C2`)

- **Provider Aktual di Kode:** `provider = 'SANDBOX_ADAPTER'`, `provider_mode = 'SANDBOX'` (`payments.rs:304`).
- **Payload QRIS Aktual:** String sintetis `"SANDBOX-QRIS:{provider_ref}:{total_amount}"` (`payments.rs:338`), bukan QRIS EMVCo dinamis dari Payment Service Provider (PSP) resmi.
- **Provider Eksternal (Midtrans / Xendit / DOKU / dll.):** **BELUM DITENTUKAN & BELUM TERINTEGRASI.**
- **Kemampuan Provider Eksternal yang Belum Tersedia:**
  - Sandbox environment PSP resmi & dynamic QRIS string/image dari PSP
  - Payment expiration (`expires_at`) dari PSP
  - Payment status inquiry API ke PSP (`GET /payments/:id/status`)
  - Signed webhook dengan format header resmi PSP pilihan (berbeda-beda tiap PSP)

**Kesimpulan C2:** Sesuai aturan `audit2.md` §C2 (*"Jika provider belum ditentukan: STOP dan laporkan kebutuhan provider. Jangan mengklaim QRIS live integration PASS"*), integrasi **QRIS PSP eksternal belum tersedia** dan hanya bisa diuji dalam batas **Sandbox Adapter internal** sampai provider resmi ditentukan oleh operator.

---

## 3. Gap Teknis pada Implementasi Payment Saat Ini (Temuan Audit Read-Only)

1. **`[HIGH — C3/C5]` `initiate_electronic` Tidak Memeriksa `idempotency_key` Sebelum `INSERT` (`payments.rs:271-328`):**
   - Berbeda dari `pay_cash` (`L132-149`), `initiate_electronic` langsung melakukan `INSERT` sehingga request ulang dengan `Idempotency-Key` sama akan memicu error unique constraint (`idempotency_key`), bukan mengembalikan transaksi `PENDING` yang sudah ada.
2. **`[HIGH — Isolation]` Query Payment Kurang Filter `outlet_id` (`payments.rs:278, 371, 532`):**
   - `initiate_electronic` (`orders WHERE id = $1`), `sandbox_simulate_callback` (`payments WHERE id = $1`), dan `refund_payment` (`payments p WHERE p.id = $1`) belum menyertakan `AND outlet_id = $2` (`auth.outlet_id`).
3. **`[MEDIUM — C3]` Tidak Ada `expires_at` / Status `EXPIRED` & Inquiry Endpoint:**
   - Tabel `payments` (`0001_initial_schema.sql:424-425`) belum memiliki kolom `expires_at` maupun status `EXPIRED` pada `CHECK` constraint, dan belum ada endpoint cek status / kedaluwarsa (`Expired QR tidak boleh dianggap berhasil`).
4. **`[MEDIUM — C4]` Frontend QRIS Display:**
   - Frontend menampilkan `qr_payload` sebagai teks; belum ada visual QR Code SVG/canvas, countdown masa berlaku, maupun tombol pemeriksaan ulang status pembayaran.

---

## 4. Checkpoint Keputusan Operator untuk G5 (`STOP`)

1. **Penentuan Payment Provider (`C2`):** Apakah operator ingin:
   - **Opsi A:** Tetap menggunakan **Sandbox Adapter internal** (`SANDBOX_ADAPTER` + HMAC webhook) untuk uji G5 POS Transaction E2E terlebih dahulu (sambil menutup gap idempotency, `outlet_id` scope, `expires_at`, dan UI QR/countdown)?
   - **Opsi B:** Mengintegrasikan **PSP Sandbox resmi** (sebutkan provider: mis. Midtrans / Xendit / lainnya) dengan credential sandbox dari operator?
2. Perubahan kode untuk gap di atas baru akan dikerjakan setelah G4 selesai dan operator mengonfirmasi pilihan provider G5.
