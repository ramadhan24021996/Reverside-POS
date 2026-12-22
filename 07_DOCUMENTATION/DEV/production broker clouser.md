# POS CAFE & RESTO — PHASE 31–35
## PRODUCTION BLOCKER CLOSURE

Project: `/home/rama/Documents/POS`

Dokumentasi:
`07_DOCUMENTATION/PRODUCTION_READINESS/`

Referensi:
`FINAL_BLOCKER_REGISTER.md`
`FINAL_EXECUTIVE_SUMMARY.md`
`PHASE26_STABILITY_SOAK_TEST.md`
`PHASE27_GOWA_LIFECYCLE.md`
`PHASE28_MIDTRANS_READINESS.md`
`PHASE29_STAGING_INFRASTRUCTURE.md`
`PHASE30_FINAL_BLOCKER_AUDIT.md`

### ATURAN UTAMA

- Jangan mengulang Phase 13–30 yang sudah PASS.
- Verifikasi Git dan dokumentasi sebelum perubahan.
- Jangan menyentuh database aktif `pos_cafe_resto`.
- Gunakan `pos_dev_test` untuk pengujian database.
- Jangan menggunakan Production credentials.
- Jangan melakukan transaksi eksternal, pairing WhatsApp, atau deployment tanpa persetujuan.
- Jangan mengubah business logic, schema, migration, API, maupun Docker service names tanpa kebutuhan terbukti.
- Setiap perubahan wajib memiliki backup/checkpoint, test