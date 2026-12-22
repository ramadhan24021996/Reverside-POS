# PHASE 2 — Midtrans QRIS Rollback Plan

## 1. Prasyarat Sebelum Deploy Phase 3
1. Backup binary/image `pos-backend` aktif (`docker cp` + SHA-256).
2. Backup database custom-format `pg_dump -Fc` + verifikasi `pg_restore -l`.
3. Catat Git commit hash sebelum & sesudah perubahan.

## 2. Skenario Rollback Aplikasi (Cepat & Non-Destruktif)
Jika ditemukan kegagalan pada integrasi Midtrans di Sandbox:
1. **Mitigasi instan (tanpa rebuild):** Set `PAYMENT_PROVIDER=sandbox` pada env backend dan recreate `pos-backend` (`docker compose -f docker-compose.yml up -d --no-deps backend`). Seluruh pembayaran kembali menggunakan `SANDBOX_ADAPTER` tanpa memutus `CASH` maupun layanan POS lain.
2. **Rollback biner/image penuh:** Kembalikan image `pos-backend` dari tag backup pre-Phase-3 dan jalankan `docker compose -f docker-compose.yml up -d --no-deps --no-build backend`.

## 3. Aturan Rollback Database (Fail-Safe)
- **Dilarang** menghapus data pembayaran (`payments`, `payment_webhook_events`, `payment_reconciliation_logs`) atau menjalankan `DROP TABLE`/`DROP COLUMN` secara otomatis saat rollback aplikasi.
- Karena `0006_midtrans_qris.sql` hanya menambahkan kolom nullable/default dan tabel baru, aplikasi versi sebelumnya tetap kompatibel membaca baris lama pada `payments`.
- Restore penuh dari `pg_dump` hanya dilakukan bila terjadi korupsi data dan **wajib** dengan persetujuan eksplisit operator.
