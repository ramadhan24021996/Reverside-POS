# DEV PHASE 2 — CONTROLLED TEST EXECUTION

## Project
`/home/rama/Documents/POS`

## Prerequisite
DEV Phase 1 telah selesai dengan status `PASS WITH CONDITIONS`.

Laporan acuan:
- `07_DOCUMENTATION/DEV/DEV_PHASE1_ENVIRONMENT_AUDIT.md`
- `07_DOCUMENTATION/DEV/DEV_PHASE1_TEST_MATRIX.md`
- `07_DOCUMENTATION/DEV/DEV_PHASE1_RISK_REGISTER.md`

## OBJECTIVE

Melaksanakan pengujian Development secara terkontrol menggunakan database terisolasi:

`pos_dev_test`

Tujuan utama:
- Memvalidasi backend Rust.
- Memvalidasi PostgreSQL dan migrasi.
- Memvalidasi frontend.
- Memvalidasi business logic POS.
- Memvalidasi keamanan dan isolasi outlet.
- Menjalankan regression test.

## NON-NEGOTIABLE RULES

1. Jangan menggunakan database `pos_cafe_resto` untuk pengujian.
2. Jangan mengubah atau menghapus data sandbox yang sudah ada.
3. Jangan menggunakan credential Midtrans Production.
4. Jangan melakukan transaksi pembayaran eksternal.
5. Jangan melakukan pairing atau pengiriman pesan WhatsApp.
6. Jangan menghapus container, volume, network, maupun data.
7. Jangan melakukan destructive migration.
8. Jangan mengubah business logic hanya untuk membuat test PASS.
9. Jangan mengarang hasil pengujian.
10. Jangan melakukan commit otomatis.
11. Jangan mengubah source code sebelum hasil test dan kebutuhan perbaikannya dilaporkan.
12. Jangan menjalankan test yang berpotensi mengakses database aktif sebelum isolasinya terbukti.

## TASK 1 — DATABASE ISOLATION PREFLIGHT

Periksa:
- Database `pos_dev_test`.
- Database host dan port.
- Backend connection string.
- Docker network.
- PostgreSQL container.
- Database permissions.
- Migration history.

Pastikan:
- Backend DEV menggunakan `pos_dev_test`.
- Tidak ada koneksi DEV ke `pos_cafe_resto`.
- Database sandbox tetap tidak berubah.

Jika database `pos_dev_test` belum tersedia:
- Jangan membuatnya secara otomatis.
- Laporkan kebutuhan pembuatan database.
- STOP dan tunggu persetujuan operator.

Jangan menampilkan password atau connection string yang mengandung secret.

## TASK 2 — BACKEND TESTING

Jalankan test yang relevan:
- Rust unit tests.
- Integration tests.
- API tests.
- Authentication.
- Authorization.
- Input validation.
- Error handling.
- Payment validation.
- Outlet isolation.

Catat:
- Command yang dijalankan.
- Jumlah test.
- PASS.
- FAIL.
- SKIPPED.
- Error detail.
- Evidence.

Jangan mengklaim seluruh backend PASS jika ada test yang belum dijalankan.

## TASK 3 — DATABASE TESTING

Uji pada `pos_dev_test`:
- Migration compatibility.
- Foreign key integrity.
- Unique constraints.
- Index availability.
- Transaction commit.
- Transaction rollback.
- Duplicate request handling.
- Data consistency.
- Order-payment relationship.
- Inventory consistency.

Jangan melakukan pengujian destruktif pada database aktif.

## TASK 4 — FRONTEND TESTING

Periksa:
- TypeScript validation.
- Production build.
- React component structure.
- Routing.
- API integration.
- Form validation.
- Error handling.
- Loading states.
- Responsive layout.
- User interaction.

Inventarisasi kebutuhan:
- Frontend unit test.
- Component test.
- Browser E2E test.

Jangan membuat hasil test palsu apabila framework pengujian belum tersedia.

## TASK 5 — BUSINESS LOGIC TESTING

Uji:
- Product management.
- Category management.
- Order creation.
- Cashier workflow.
- Inventory deduction.
- Payment state.
- Receipt generation.
- Refund validation.
- Notification workflow.

Gunakan data uji hanya pada `pos_dev_test`.

Setiap test harus memiliki:
- Test ID.
- Objective.
- Preconditions.
- Procedure.
- Expected result.
- Actual result.
- Evidence.
- Status.

## TASK 6 — SECURITY TESTING

Uji:
- Authentication.
- RBAC.
- Outlet isolation.
- Unauthorized access.
- Invalid input.
- SQL injection resistance.
- XSS resistance.
- CSRF protection.
- Sensitive information exposure.
- Payment authorization.

Jangan melakukan pengujian terhadap sistem eksternal atau production.

## TASK 7 — REGRESSION TESTING

Pastikan:
- Fitur lama tetap berjalan.
- Phase 1–3.5 tidak mengalami regresi.
- Migration 0006 dan 0007 kompatibel.
- UI baru tidak merusak navigasi.
- API contract tetap konsisten.
- Integrasi GOWA tetap aman dalam kondisi nonaktif.

## TASK 8 — DOCUMENTATION

Buat:

`07_DOCUMENTATION/DEV/DEV_PHASE2_BACKEND_TEST_REPORT.md`

`07_DOCUMENTATION/DEV/DEV_PHASE2_DATABASE_TEST_REPORT.md`

`07_DOCUMENTATION/DEV/DEV_PHASE2_FRONTEND_TEST_REPORT.md`

`07_DOCUMENTATION/DEV/DEV_PHASE2_BUSINESS_LOGIC_REPORT.md`

`07_DOCUMENTATION/DEV/DEV_PHASE2_SECURITY_REPORT.md`

`07_DOCUMENTATION/DEV/DEV_PHASE2_REGRESSION_REPORT.md`

`07_DOCUMENTATION/DEV/DEV_PHASE2_EXECUTIVE_SUMMARY.md`

## FINAL STATUS

Gunakan salah satu:
- PASS
- PASS WITH CONDITIONS
- FAIL
- BLOCKED

Semua kesimpulan wajib didukung evidence.

## STOP CONDITIONS

STOP apabila:
- Database DEV ternyata menggunakan database sandbox.
- Ada indikasi perubahan data di database aktif.
- Ada credential Production.
- Test menyebabkan perubahan pada environment di luar DEV.
- Ditemukan migration yang berpotensi merusak data.
- Test memerlukan pairing WhatsApp atau transaksi eksternal.

## FINAL INSTRUCTION

Laksanakan pengujian hanya setelah database isolation terbukti.

Jangan melakukan perubahan source code, migrasi tambahan, deployment, pairing WhatsApp, maupun transaksi eksternal tanpa persetujuan operator.

Setelah seluruh test selesai, buat laporan dan STOP untuk meminta persetujuan DEV Phase 3.