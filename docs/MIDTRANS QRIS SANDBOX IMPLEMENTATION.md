# PHASE 3 — MIDTRANS QRIS SANDBOX IMPLEMENTATION

Workspace: `/home/rama/Documents/POS`

Dokumentasi acuan:
`07_DOCUMENTATION/MIDTRANS/`

Status:
- PHASE 1 Audit: PASS
- PHASE 2 Design: PASS
- PHASE 3: APPROVED WITH CONDITIONS
- Environment: SANDBOX ONLY

## OBJECTIVE

Implementasikan integrasi Midtrans QRIS Core API v2 berdasarkan seluruh dokumen PHASE 2.

## MANDATORY RULES

1. Sandbox only.
2. Jangan menggunakan credential Production.
3. Jangan menampilkan secret di terminal, log, report, atau chat.
4. Jangan mengirim credential melalui Git.
5. Jangan melakukan transaksi sungguhan.
6. Jangan mengaktifkan GOWA atau mengirim WhatsApp.
7. Jangan menghapus data pembayaran.
8. Jangan menjalankan destructive database operation.
9. Pertahankan seluruh business logic POS yang tidak terkait.
10. Jangan mengubah nama service/container/network Docker.
11. Jangan menjalankan deployment sebelum ada laporan implementasi dan persetujuan operator.

## IMPLEMENTATION ORDER

### TASK 1 — Pre-Implementation Baseline

- Periksa Git status.
- Identifikasi perubahan pengguna yang belum di-commit.
- Backup source code dan database sesuai prosedur PHASE 2.
- Catat image ID dan binary hash backend aktif.
- Catat row count tabel pembayaran, order, receipt, dan notification outbox.
- Jangan menimpa backup sebelumnya.

STOP jika baseline atau backup gagal.

### TASK 2 — Database Migration

Implementasikan migration `0006_midtrans_qris.sql`.

Ketentuan:
- Additive migration.
- Pertahankan data lama.
- Periksa constraint status yang sudah ada.
- Pastikan status EXPIRED kompatibel dengan data lama.
- Tambahkan webhook event deduplication.
- Tambahkan reconciliation logs.
- Pastikan index mendukung outlet isolation.
- Migration harus dapat diuji pada database terisolasi.

Jangan jalankan migration terhadap database aktif sebelum persetujuan deployment.

### TASK 3 — Payment Provider

Implementasikan:
- PaymentProvider trait.
- Existing SandboxAdapter.
- MidtransProvider.
- Environment-aware provider selection.
- Fail-closed configuration.
- HTTP timeout.
- Safe retry.
- Idempotency.
- Error mapping.

Jangan mengganti atau merusak jalur pembayaran CASH.

### TASK 4 — Midtrans Core API

Implementasikan:
- QRIS charge.
- Transaction inquiry.
- Transaction expiration/cancel sesuai dukungan API.
- Refund sesuai ketentuan provider.

Validasi request dan response berdasarkan dokumentasi resmi.

### TASK 5 — Webhook

Implementasikan:
- Signature verification SHA512.
- Constant-time comparison.
- Gross amount validation.
- Order ID validation.
- Outlet validation.
- Currency validation.
- Duplicate notification protection.
- Transaction locking.
- Safe event processing.

Jangan mengubah status menjadi SETTLEMENT sebelum seluruh verifikasi berhasil.

### TASK 6 — POS Integration

Implementasikan:
- QRIS initiation.
- QR visual.
- Countdown.
- Payment status.
- Inquiry button.
- Expiration handling.
- Error handling.

Jangan menampilkan raw internal data atau credential ke frontend.

### TASK 7 — Receipt and GOWA

Pertahankan `finalize_verified_payment_tx`.

Pastikan:
- Satu pembayaran sukses menghasilkan satu receipt.
- Outbox tidak menerima event duplikat.
- GOWA tetap asynchronous.
- GOWA tidak perlu aktif untuk membuktikan pembayaran sukses.

Jangan mengirim WhatsApp.

### TASK 8 — Tests

Jalankan unit test dan isolated integration test.

Minimal:
- Idempotency.
- Duplicate webhook.
- Invalid signature.
- Wrong amount.
- Wrong order ID.
- Wrong outlet.
- Expired transaction.
- Late settlement.
- Concurrent webhook.
- Duplicate receipt.
- Duplicate outbox.
- Provider timeout.
- Refund.
- CASH regression.

Semua hasil harus berdasarkan test aktual.

### TASK 9 — Sandbox Configuration

Siapkan dokumentasi konfigurasi environment.

Gunakan:
- `PAYMENT_PROVIDER=midtrans`
- `PAYMENT_ENV=sandbox`

Server Key dan Client Key harus disimpan lokal dengan permission terbatas.

Jangan meminta operator menempelkan credential ke chat.

Jangan mengaktifkan Sandbox live transaction sampai operator menyetujui tahap pengujian berikutnya.

## REQUIRED OUTPUT

Buat:
1. `PHASE3_IMPLEMENTATION_REPORT.md`
2. `PHASE3_MIGRATION_REPORT.md`
3. `PHASE3_TEST_REPORT.md`
4. `PHASE3_SECURITY_REPORT.md`
5. `PHASE3_ROLLBACK_VALIDATION.md`
6. `PHASE3_EXECUTIVE_SUMMARY.md`

## STOP CONDITION

Setelah implementasi kode dan pengujian terisolasi selesai:

STOP.

Jangan:
- Menjalankan migration pada database aktif.
- Mengubah container aktif.
- Build/deploy production image.
- Melakukan live Sandbox transaction.
- Mengirim WhatsApp.
- Mengaktifkan Production.

Tunggu persetujuan operator untuk deployment sandbox dan pengujian Midtrans resmi.