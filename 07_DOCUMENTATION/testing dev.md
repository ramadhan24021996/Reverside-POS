# POS CAFE & RESTO — DEVELOPMENT TESTING PHASE 1
## READ-ONLY DEVELOPMENT ENVIRONMENT AUDIT

### PROJECT
`/home/rama/Documents/POS`

### OBJECTIVE

Melakukan audit menyeluruh terhadap lingkungan DEVELOPMENT sebelum memulai pengujian fungsional POS Cafe & Resto.

Fokus utama adalah memastikan lingkungan DEV terisolasi dari SANDBOX dan PRODUCTION.

### NON-NEGOTIABLE RULES

1. Jangan mengubah source code.
2. Jangan menjalankan database migration.
3. Jangan menghapus container atau volume.
4. Jangan mengubah database aktif.
5. Jangan melakukan transaksi pembayaran.
6. Jangan melakukan WhatsApp pairing.
7. Jangan mengirim pesan WhatsApp.
8. Jangan menampilkan credential atau secret.
9. Jangan menggunakan mock data untuk mengklaim keberhasilan pengujian production.
10. Pertahankan seluruh business logic yang sudah ada.

### TASK 1 — SOURCE CODE AUDIT

Identifikasi:

- Backend Rust architecture.
- Frontend React architecture.
- API routes.
- Authentication.
- Authorization.
- Database models.
- Payment architecture.
- GOWA integration.
- Notification system.

### TASK 2 — DEVELOPMENT ENVIRONMENT

Periksa:

- `.env`
- Docker Compose.
- Docker networks.
- Container names.
- Port mappings.
- Database connections.
- GOWA configuration.

Tampilkan nama environment variable tanpa nilai secret.

### TASK 3 — DATABASE AUDIT

Identifikasi:

- Migration version.
- Tables.
- Foreign keys.
- Unique constraints.
- Indexes.
- Payment schema.
- Order schema.
- Inventory schema.
- Notification schema.

Hanya READ-ONLY.

### TASK 4 — TEST INFRASTRUCTURE

Identifikasi:

- Rust unit tests.
- Rust integration tests.
- Frontend tests.
- TypeScript checks.
- API tests.
- Security tests.
- E2E tests.
- Existing test coverage.

Jangan mengklaim pengujian PASS jika belum dieksekusi.

### TASK 5 — ENVIRONMENT ISOLATION

Pastikan:

- DEV tidak menggunakan database SANDBOX.
- DEV tidak menggunakan database PRODUCTION.
- DEV tidak menggunakan credential Midtrans Production.
- DEV tidak mengirim pesan WhatsApp ke pelanggan.
- DEV tidak memodifikasi data operasional.

### TASK 6 — DEVELOPMENT TEST PLAN

Buat daftar pengujian berdasarkan:

1. Backend.
2. Frontend.
3. Database.
4. POS Business Logic.
5. Payment.
6. GOWA.
7. Security.
8. Integration.
9. Performance.

Setiap test harus memiliki:

- Test ID.
- Objective.
- Preconditions.
- Test procedure.
- Expected result.
- Actual result.
- Evidence.
- Status.

### REQUIRED DOCUMENTATION

Buat:

`07_DOCUMENTATION/DEV/DEV_PHASE1_ENVIRONMENT_AUDIT.md`

`07_DOCUMENTATION/DEV/DEV_PHASE1_TEST_MATRIX.md`

`07_DOCUMENTATION/DEV/DEV_PHASE1_RISK_REGISTER.md`

### FINAL STATUS

Berikan salah satu:

- PASS
- PASS WITH CONDITIONS
- FAIL
- BLOCKED

### STOP CONDITION

Setelah audit selesai, STOP.

Jangan menjalankan perubahan konfigurasi, migration, deployment, pairing, atau transaksi.

Tunggu persetujuan operator untuk DEV Phase 2.