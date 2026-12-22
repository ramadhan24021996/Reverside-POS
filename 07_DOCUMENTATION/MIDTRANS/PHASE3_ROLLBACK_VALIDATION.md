# PHASE 3 — Rollback Validation Report

## 1. Artefak Backup Pre-Phase-3 (Terverifikasi)
- Direktori: `/home/rama/backups/pos-phase3/` (mode `700`)
- Database dump: `pos_pre_phase3.dump` (`172307 B`, `334` TOC entries, terverifikasi `pg_restore -l`)
- Binary aktif: `pos-backend.active` (`15.6 MB`, SHA-256 `ed72f0002b1caa78907cddb3253f32264431a7d1695bdc6ff1b18e74542e22c1`)
- File snapshot: `files/{config.rs, payments.rs, services/mod.rs, routes/mod.rs, package.json, package-lock.json, POSPage.tsx, .env.example}`

## 2. Validasi Kompatibilitas Rollback
- Backup `pos_pre_phase3.dump` berhasil di-restore pada PostgreSQL 16 terisolasi dan migrasi `0006` diterapkan di atasnya tanpa kehilangan baris.
- **Rollback Aplikasi Cepat (tanpa rebuild):** Set `PAYMENT_PROVIDER=sandbox` dan recreate `pos-backend` agar kembali ke `SANDBOX_ADAPTER` tanpa memengaruhi `CASH` atau transaksi lain.
- **Rollback Penuh:** Kembalikan image Phase 2 (`sha256:c014e1ffb5e7...`) tanpa menjalankan `DROP TABLE`/`DROP COLUMN` pada data pembayaran.
- **Container & DB Aktif Saat Ini:** Tidak diubah (`LIVE_MAX_MIG=5|ORDERS=7|PAYMENTS=6|RECEIPTS=5|OUTBOX=5`).
