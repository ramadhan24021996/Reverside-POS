# PHASE 3.5 — CONTROLLED SANDBOX DEPLOYMENT

Project: POS Cafe & Resto

Workspace:
`/home/rama/Documents/POS`

Dokumentasi:
`07_DOCUMENTATION/MIDTRANS/`

Status:
- PHASE 1: PASS
- PHASE 2: PASS
- PHASE 3: PASS
- PHASE 3.5: CONTROLLED DEPLOYMENT

## 1. OBJECTIVE

Melakukan deployment implementasi Midtrans QRIS ke lingkungan sandbox POS.

Target:
- pos-backend
- pos-frontend
- PostgreSQL migration 0006

Tidak boleh mengaktifkan Production.

## 2. MANDATORY SAFETY RULES

- Jangan menghapus volume PostgreSQL.
- Jangan menjalankan docker compose down -v.
- Jangan menjalankan docker system prune.
- Jangan menggunakan --remove-orphans.
- Jangan menghapus container GOWA.
- Jangan melakukan pairing WhatsApp.
- Jangan mengirim pesan WhatsApp.
- Jangan membuat transaksi Midtrans live.
- Jangan mengubah data transaksi lama.
- Jangan menampilkan credential.
- Jangan mengubah nama service, container, atau Docker network.
- Jangan mengaktifkan Production.

## 3. TASK A — PRE-DEPLOYMENT AUDIT

Catat:

- Git status.
- Current backend image ID.
- Current frontend image ID.
- Current container health.
- Current database migration version.
- Current row count:
  - orders
  - payments
  - receipts
  - notification_outbox
  - payment_webhook_events (jika sudah ada)
  - payment_reconciliation_logs (jika sudah ada)

Verifikasi image:
`pos-backend:phase3-test`

Catat digest SHA-256 lengkap.

Jangan menampilkan isi `.env`.

## 4. TASK B — BACKUP

Buat backup baru dengan timestamp:

`/home/rama/backups/pos-phase3-deployment/`

Permission directory:
`700`

Backup wajib:
- PostgreSQL custom-format dump.
- Backend image reference.
- Frontend image reference.
- Compose configuration snapshot.
- Environment variable names only (never values).
- Migration version.
- Changed source files.

Verifikasi:
- File dump tersedia.
- `pg_restore -l` berhasil.
- Backup dapat dibaca.
- Backup tidak kosong.

Jika gagal, STOP.

## 5. TASK C — MIGRATION PREFLIGHT

Sebelum migration:

1. Pastikan database masih pada migration 5.
2. Periksa migration 0006.
3. Periksa CHECK constraint status payments.
4. Pastikan data lama tetap kompatibel.
5. Pastikan UNIQUE constraint tidak bertentangan dengan data lama.
6. Pastikan foreign key dan index benar.
7. Pastikan migration tidak menghapus atau mengubah nominal transaksi lama.
8. Pastikan backup terbaru valid.

Jika ditemukan masalah, STOP dan laporkan.

## 6. TASK D — SANDBOX DEPLOYMENT

Deployment hanya boleh menggunakan image PHASE 3 yang telah diuji.

Pertahankan:
- pos-postgres
- pos-gowa-sandbox
- seluruh volume
- seluruh Docker network
- existing POS business logic.

Jangan melakukan rebuild dengan source yang berbeda dari hasil pengujian tanpa mengulang test.

Deployment backend dan frontend harus terkontrol.

Migration 0006 hanya dijalankan setelah hasil TASK A-C PASS dan operator menyetujui penerapannya pada database sandbox aktif.

## 7. TASK E — POST-DEPLOYMENT VALIDATION

Periksa:

- pos-backend healthy.
- pos-frontend healthy.
- pos-postgres healthy.
- pos-gowa-sandbox tetap healthy.
- Backend `/health` HTTP 200.
- Backend `/ready` HTTP 200.
- Frontend HTTP 200.
- Database migration version 6.
- Tidak ada panic.
- Tidak ada SQL error.
- Tidak ada secret leakage.

Verifikasi ulang row count tabel lama.

Pastikan tidak ada perubahan tak terduga pada:
- orders
- payments
- receipts
- notification_outbox.

## 8. TASK F — PAYMENT REGRESSION

Lakukan pengujian lokal tanpa transaksi Midtrans sungguhan:

- CASH payment.
- Existing sandbox payment flow.
- Idempotency.
- Outlet isolation.
- Receipt uniqueness.
- Notification outbox uniqueness.
- Payment status inquiry.
- Invalid webhook signature.
- Duplicate webhook.

Jangan mengklaim Midtrans Sandbox resmi berhasil jika belum ada transaksi melalui provider resmi.

## 9. TASK G — ROLLBACK READINESS

Verifikasi:

- Previous backend image tersedia.
- Previous frontend image tersedia.
- PostgreSQL backup tersedia.
- Rollback binary/image tidak memerlukan DROP TABLE.
- Migration 0006 tetap dipertahankan jika sudah berisi data.
- Backend lama dapat berjalan dengan skema baru.

Jangan menjalankan rollback tanpa persetujuan operator.

## 10. REQUIRED REPORTS

Buat:

1. PHASE35_DEPLOYMENT_REPORT.md
2. PHASE35_DATABASE_VALIDATION.md
3. PHASE35_REGRESSION_REPORT.md
4. PHASE35_ROLLBACK_READINESS.md
5. PHASE35_EXECUTIVE_SUMMARY.md

## 11. STOP CONDITION

Setelah deployment dan seluruh validasi selesai:

STOP.

Jangan:
- Membuat transaksi Midtrans.
- Mengirim pesan WhatsApp.
- Melakukan pairing GOWA.
- Mengaktifkan Production.
- Mengubah konfigurasi Production.

Tunggu persetujuan operator untuk PHASE 4 — Official Midtrans Sandbox Live Test.