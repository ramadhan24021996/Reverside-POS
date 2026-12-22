# PHASE 2 — MIDTRANS QRIS IMPLEMENTATION PLANNING

**Project:** POS Cafe & Resto  
**Workspace:** `/home/rama/Documents/POS`  
**Primary Audit:** `07_DOCUMENTATION/MIDTRANS/MIDTRANS_ARCHITECTURE_AUDIT.md`  
**Specification:** `07_DOCUMENTATION/MIDTRANS/MIDTRANS_QRIS_INTEGRATION.md`

## 1. OBJECTIVE

Lanjutkan pekerjaan integrasi Midtrans QRIS berdasarkan hasil PHASE 1 Read-Only Audit.

Target PHASE 2 adalah menghasilkan rancangan teknis yang lengkap, aman, dan siap direview sebelum implementasi kode.

Arsitektur harus mempertahankan kemampuan POS yang sudah berjalan, termasuk:
- Cash payment.
- Electronic payment.
- Multi-outlet.
- Receipt generation.
- Notification outbox.
- GOWA WhatsApp integration.
- Existing REST API.
- Existing database schema dan business logic yang tidak terkait.

## 2. NON-NEGOTIABLE RULES

1. Jangan melakukan destructive refactoring.
2. Jangan menghapus atau mengganti business logic yang sudah berjalan.
3. Jangan menggunakan mock, stub, dummy, hardcoded, atau simulated data sebagai bukti integrasi Midtrans.
4. Jangan menjalankan transaksi sungguhan.
5. Jangan mengirim pesan WhatsApp.
6. Jangan melakukan pairing GOWA.
7. Jangan mengubah konfigurasi Production.
8. Jangan menampilkan atau menyalin secret dari `.env`.
9. Jangan menjalankan migration pada database aktif.
10. Jangan restart, recreate, atau menghapus container.
11. Jangan menjalankan `docker compose down -v`, `docker system prune`, atau perintah destruktif lainnya.
12. Semua perubahan dokumentasi harus disimpan di `07_DOCUMENTATION/MIDTRANS/`.

**PHASE 2 adalah design dan implementation planning. Source code, database aktif, dan container harus tetap tidak berubah.**

## 3. TASK 1 — VERIFY AUDIT FINDINGS

Baca:
- `MIDTRANS_QRIS_INTEGRATION.md`
- `MIDTRANS_ARCHITECTURE_AUDIT.md`
- `G4_QR_PAIRING_PREFLIGHT.md`
- `G5_QRIS_ARCHITECTURE_AUDIT.md`

Verifikasi kembali temuan berikut terhadap source code aktual:

1. `initiate_electronic` belum memeriksa `idempotency_key`.
2. Query pembayaran belum konsisten membatasi `outlet_id`.
3. Belum ada status `EXPIRED` dan `expires_at`.
4. Belum ada endpoint inquiry status pembayaran.
5. Belum ada abstraction `PaymentProvider`.
6. Belum ada verifikasi signature resmi Midtrans.
7. Belum ada tabel webhook event dan reconciliation log.
8. Frontend belum menampilkan QR visual dan countdown.
9. `finalize_verified_payment_tx` sudah mengintegrasikan receipt dan notification outbox dalam transaksi database.

Jika kondisi source code berbeda dari audit, dokumentasikan perbedaannya. Jangan langsung memperbaikinya.

## 4. TASK 2 — PAYMENT PROVIDER ARCHITECTURE

Rancang abstraction provider yang memungkinkan perpindahan dari internal sandbox adapter ke Midtrans tanpa mengubah business logic POS.

Minimal mencakup:

- `PaymentProvider` interface/trait.
- `SandboxAdapter`.
- `MidtransProvider`.
- Provider selection berdasarkan konfigurasi environment.
- Provider reference dan order ID.
- QRIS payload dan QR image URL.
- Expiration timestamp.
- Inquiry status.
- Expiration handling.
- Refund capability.
- Error mapping.

Pastikan provider abstraction tidak membuat payment success hanya berdasarkan respons frontend.

## 5. TASK 3 — MIDTRANS API CONTRACT

Rancang kontrak integrasi berdasarkan dokumentasi resmi Midtrans.

Evaluasi endpoint yang diperlukan:

- Create QRIS charge.
- Check transaction status.
- Expire transaction.
- Handle payment notification.

Untuk setiap endpoint dokumentasikan:

- HTTP method.
- Request structure.
- Response structure.
- Authentication.
- Timeout.
- Retry behavior.
- Idempotency behavior.
- Error handling.
- Data yang harus disimpan.

Jangan menganggap struktur API dari asumsi. Cocokkan dengan dokumentasi resmi Midtrans.

## 6. TASK 4 — DATABASE MIGRATION DESIGN

Buat rancangan migration untuk kebutuhan:

### A. Payments

Evaluasi kebutuhan:
- `provider`
- `provider_order_id`
- `provider_transaction_id`
- `expires_at`
- `idempotency_key`
- `provider_status`
- `failure_reason`

Jangan menambahkan kolom yang sudah tersedia.

### B. Payment webhook events

Rancang tabel:
`payment_webhook_events`

Minimal:
- ID.
- Provider.
- Provider event/reference.
- Order ID.
- Event payload.
- Signature verification result.
- Processing status.
- Received timestamp.
- Processed timestamp.

Pastikan deduplication dan idempotency.

### C. Payment reconciliation logs

Rancang tabel:
`payment_reconciliation_logs`

Minimal:
- Payment ID.
- Provider.
- Local status.
- Provider status.
- Reconciliation result.
- Difference/error details.
- Timestamp.

### D. Migration safety

Dokumentasikan:
- Migration UP.
- Migration DOWN.
- Backup procedure.
- Rollback procedure.
- Compatibility dengan data lama.
- Risiko lock tabel.
- Strategi deployment.

Migration DOWN tidak boleh menghapus data pembayaran secara diam-diam. Jika rollback berisiko kehilangan data, dokumentasikan dan gunakan pendekatan fail-safe.

**Jangan menjalankan migration.**

## 7. TASK 5 — SECURITY DESIGN

Wajib merancang:

1. Server Key hanya tersedia di backend.
2. Client Key hanya digunakan sesuai kebutuhan frontend.
3. Production credential terpisah dari Sandbox.
4. Midtrans notification signature diverifikasi menggunakan mekanisme resmi.
5. Jangan mempercayai status pembayaran dari frontend.
6. Payment notification harus idempotent.
7. Validasi nominal, order ID, outlet ID, dan status.
8. Cegah cross-outlet payment access.
9. Cegah duplicate receipt.
10. Cegah duplicate notification outbox.
11. Log tidak boleh membocorkan credential atau data sensitif.
12. Webhook gagal diverifikasi harus ditolak dan tidak boleh mengubah status pembayaran.

Perhatikan juga race condition antara webhook, inquiry, expiration, dan refund.

## 8. TASK 6 — OUTLET ISOLATION

Semua operasi pembayaran harus memiliki scope outlet yang benar.

Audit dan rancang perbaikan pada:

- `initiate_electronic`
- `sandbox_simulate_callback`
- `refund_payment`
- Payment inquiry.
- Webhook processing.
- Receipt lookup.
- Payment reconciliation.

Pastikan request dari outlet A tidak dapat membaca atau mengubah pembayaran outlet B.

Jangan mengubah outlet ID atau data transaksi yang sudah ada.

## 9. TASK 7 — PAYMENT STATE MACHINE

Rancang state machine:

`PENDING`
`SETTLEMENT`
`CAPTURE`
`EXPIRED`
`CANCELLED`
`FAILED`
`REFUNDED`
`PARTIALLY_REFUNDED`

Tentukan:
- Transisi yang diperbolehkan.
- Transisi yang ditolak.
- Kondisi pembayaran dianggap sukses.
- Penanganan callback terlambat.
- Penanganan callback duplikat.
- Penanganan status provider yang berbeda dari database lokal.

Status internal POS harus tetap konsisten dengan status resmi provider.

## 10. TASK 8 — FRONTEND QRIS UX

Rancang UI pada `POSPage.tsx`.

Target UX:
- QR Code visual.
- Nominal pembayaran.
- Nama provider.
- Countdown expiration.
- Status pending.
- Status berhasil.
- Status expired.
- Tombol cek status.
- Tombol batalkan pembayaran.
- Instruksi pembayaran pelanggan.

QR harus berasal dari response provider yang valid, bukan string sintetis.

Jangan menampilkan:
- Server Key.
- Signature.
- Internal provider credential.
- Raw webhook payload.
- Database ID internal yang tidak diperlukan pengguna.

Jangan mengubah desain halaman POS yang tidak terkait.

## 11. TASK 9 — RECEIPT & GOWA INTEGRATION

Pertahankan `finalize_verified_payment_tx`.

Pastikan rancangan integrasi:
1. Payment success hanya setelah verifikasi provider.
2. Receipt diterbitkan satu kali.
3. `PAYMENT_SUCCESS` masuk notification outbox satu kali.
4. `RECEIPT_ISSUED` masuk notification outbox satu kali.
5. GOWA tetap asynchronous.
6. Kegagalan GOWA tidak membatalkan pembayaran.
7. Webhook duplikat tidak membuat receipt duplikat.

Jangan mengirim WhatsApp selama PHASE 2.

## 12. TASK 10 — TEST PLAN

Buat test plan untuk:

- Idempotency.
- Duplicate payment request.
- Duplicate webhook.
- Invalid signature.
- Wrong amount.
- Wrong order ID.
- Wrong outlet ID.
- Expired QR.
- Late settlement.
- Provider timeout.
- Provider unavailable.
- Inquiry recovery.
- Refund.
- Concurrent webhook.
- Duplicate receipt.
- Duplicate outbox event.
- GOWA unavailable.
- Database rollback.
- Multi-outlet isolation.

Pisahkan:
- Unit test.
- Integration test.
- Sandbox provider test.
- Security test.
- Recovery test.
- Regression test.

Jangan mengklaim test PASS jika belum benar-benar dijalankan.

## 13. REQUIRED DOCUMENTATION OUTPUT

Simpan hasil di:

`/home/rama/Documents/POS/07_DOCUMENTATION/MIDTRANS/`

Buat file:

1. `PHASE2_IMPLEMENTATION_DESIGN.md`
2. `PHASE2_DATABASE_MIGRATION_PLAN.md`
3. `PHASE2_API_CONTRACT.md`
4. `PHASE2_SECURITY_DESIGN.md`
5. `PHASE2_PAYMENT_STATE_MACHINE.md`
6. `PHASE2_FRONTEND_UX_SPEC.md`
7. `PHASE2_TEST_PLAN.md`
8. `PHASE2_ROLLBACK_PLAN.md`
9. `PHASE2_RISK_REGISTER.md`
10. `PHASE2_EXECUTIVE_SUMMARY.md`

## 14. FINAL VALIDATION

Sebelum menyelesaikan PHASE 2:

- Pastikan semua dokumen saling konsisten.
- Pastikan tidak ada asumsi API Midtrans yang belum diverifikasi.
- Pastikan migration tidak menghilangkan data lama.
- Pastikan multi-outlet isolation tercakup.
- Pastikan Sandbox dan Production terpisah.
- Pastikan GOWA tidak ikut diaktifkan.
- Pastikan seluruh temuan audit memiliki rencana penyelesaian.

Buat daftar:
- Resolved by design.
- Pending verification.
- Blocked by credentials.
- Requires operator approval.
- Risks requiring review.

## 15. STOP CONDITION

Setelah seluruh dokumentasi dibuat:

**STOP. Jangan mulai PHASE 3.**

Jangan:
- Mengedit source code.
- Menjalankan migration.
- Mengubah database.
- Build image.
- Restart container.
- Membuat transaksi Midtrans.
- Mengirim pesan WhatsApp.

Berikan laporan akhir berisi:

1. Daftar dokumen yang dibuat.
2. Ringkasan rancangan arsitektur.
3. Daftar migration yang direncanakan.
4. Daftar API contract.
5. Risiko keamanan.
6. Test plan.
7. Rollback strategy.
8. Pertanyaan yang membutuhkan keputusan operator.
9. Rekomendasi urutan PHASE 3.

**PHASE 2 hanya dinyatakan selesai setelah seluruh dokumen tersedia dan konsisten.**