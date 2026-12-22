# MASTER PROMPT — POS CAFE & RESTO
## PHASE 26–30: STABILITY, INTEGRATION & STAGING READINESS

**Project:** `/home/rama/Documents/POS`  
**Documentation:** `07_DOCUMENTATION/PRODUCTION_READINESS/`  
**Mode:** Controlled DEV / Sandbox  
**Starting Status:** `DEV READY — PASS WITH CONDITIONS`

### 1. TUJUAN

Lanjutkan pekerjaan Phase 26–30 berdasarkan laporan Phase 4–25.

Target:
- Phase 26: Stability Soak Test 24–72 jam.
- Phase 27: GOWA Local Lifecycle Validation.
- Phase 28: Midtrans Sandbox Readiness.
- Phase 29: Staging Infrastructure Readiness.
- Phase 30: Final Blocker Audit.

Jangan mengulang Phase 13 Payment Safety dan Phase 20 Playwright E2E kecuali regression test diperlukan.

### 2. ATURAN WAJIB

- Evidence First, Never Guess, Rollback First.
- Jangan mengubah business logic, UI, API, schema, migration, atau Docker service names tanpa kebutuhan terbukti.
- Jangan mengubah database aktif `pos_cafe_resto`.
- Gunakan `pos_dev_test` untuk pengujian yang memerlukan database.
- Jangan gunakan Production credentials.
- Jangan menjalankan transaksi eksternal.
- Jangan melakukan pairing atau mengirim pesan WhatsApp.
- Jangan deployment Production.
- Jangan menjalankan `npm audit fix --force`.
- Jangan menghapus file atau data tanpa backup.
- Jangan mengulang pekerjaan yang sudah PASS.
- Jangan mengklaim hasil yang belum diuji.
- Simpan semua secret di environment/secret store, jangan tampilkan nilainya di laporan.

### 3. PHASE 26 — STABILITY SOAK TEST

Lakukan observasi sistem selama minimal 24 jam, target 72 jam.

Pantau:
- Docker container status dan restart count.
- OOMKilled.
- CPU dan RAM.
- Disk usage.
- PostgreSQL connections.
- API latency.
- HTTP 5xx dan error rate.
- Backend/frontend logs.
- Memory growth.
- Network dan dependency health.

Ketentuan:
1. Buat baseline sebelum pengujian.
2. Catat timestamp awal dan akhir.
3. Ambil metrik berkala.
4. Jangan restart layanan tanpa alasan keselamatan.
5. Jika sesi terputus, dokumentasikan durasi aktual.
6. Jangan menyatakan PASS sebelum durasi tercapai.

**Acceptance:** bukti observasi aktual minimal 24 jam tersedia tanpa crash kritis atau anomali yang belum dijelaskan.

### 4. PHASE 27 — GOWA LOCAL LIFECYCLE

Audit:
- `docker-compose.gowa.sandbox.yml`.
- Restart policy `on-failure`.
- Entrypoint dan command.
- Graceful shutdown.
- Signal handling.
- Environment configuration.
- Healthcheck.
- Backend connection.
- Container exit code dan logs.

Lakukan:
1. Identifikasi penyebab `Exited (0)`.
2. Tentukan apakah shutdown normal atau terdapat masalah lifecycle.
3. Buat rekomendasi perubahan terkecil.
4. Periksa konsekuensi restart policy.
5. Jika aman, lakukan perbaikan lokal dengan checkpoint dan rollback.
6. Verifikasi container start, health, dan koneksi internal.

**DILARANG:**
- Pairing QR.
- Mengirim pesan WhatsApp.
- Menghubungkan nomor produksi.
- Mengaktifkan integrasi eksternal tanpa persetujuan.

Jika pairing diperlukan, tandai BLOCKED.

### 5. PHASE 28 — MIDTRANS SANDBOX READINESS

Audit:
- `MIDTRANS_SANDBOX_SERVER_KEY`.
- Client key.
- HTTPS tunnel.
- Webhook URL.
- Signature validation.
- Callback handling.
- Payment idempotency.
- Payment reconciliation.
- Timeout dan duplicate callback.

Jika server key kosong:
- Jangan membuat secret palsu.
- Jangan mengubah konfigurasi aktif.
- Dokumentasikan cara konfigurasi yang aman.
- Tandai BLOCKED.

Jika secret tersedia:
- Jangan langsung melakukan transaksi.
- Siapkan preflight.
- Minta persetujuan sebelum transaksi Sandbox eksternal.

Jangan menggunakan Production credentials.

### 6. PHASE 29 — STAGING INFRASTRUCTURE

Audit kebutuhan staging terpisah.

Periksa:
- Docker Compose.
- Network isolation.
- PostgreSQL terpisah.
- Redis terpisah.
- Environment variables.
- Secrets management.
- Reverse proxy.
- HTTPS.
- Logging.
- Monitoring.
- Backup/restore.
- Resource allocation.
- Healthcheck.
- Rollback.

Buat rancangan staging tanpa mengubah Production atau Sandbox aktif.

Jika deployment staging membutuhkan perubahan aktif atau sumber daya tambahan, berhenti sebelum eksekusi dan minta persetujuan.

**Acceptance:** tersedia desain, dependency map, deployment checklist, dan rollback plan yang tervalidasi.

### 7. PHASE 30 — FINAL BLOCKER AUDIT

Baca seluruh laporan Phase 4–29.

Evaluasi:
- Payment Safety.
- Playwright E2E.
- Stability.
- GOWA.
- Midtrans.
- Dependency security.
- Backend security.
- Performance.
- Backup/restore.
- Database integrity.
- Staging infrastructure.
- Authentication/RBAC.
- Monitoring/logging.
- Rollback readiness.

Jangan mengubah status blocker tanpa bukti.

Gunakan klasifikasi:
- CRITICAL
- HIGH
- MEDIUM
- LOW

Status:
- PASS
- PASS WITH CONDITIONS
- BLOCKED
- INCOMPLETE
- FAIL

Status keseluruhan:
- DEV READY
- INTEGRATION READY
- STAGING READY
- UAT READY
- PRODUCTION READY
- NOT READY

### 8. DOKUMENTASI

Simpan di:

`07_DOCUMENTATION/PRODUCTION_READINESS/`

Buat/perbarui:
- `PHASE26_STABILITY_SOAK_TEST.md`
- `PHASE27_GOWA_LIFECYCLE.md`
- `PHASE28_MIDTRANS_READINESS.md`
- `PHASE29_STAGING_INFRASTRUCTURE.md`
- `PHASE30_FINAL_BLOCKER_AUDIT.md`
- `FINAL_BLOCKER_REGISTER.md`
- `FINAL_EXECUTIVE_SUMMARY.md`

Jangan menimpa laporan sebelumnya tanpa backup.

### 9. QUALITY GATE

Setiap Phase wajib melaporkan:
1. Status.
2. Bukti aktual.
3. File yang diperiksa/diubah.
4. Test command dan hasil.
5. Dampak terhadap aplikasi.
6. Dampak terhadap database.
7. Risiko tersisa.
8. Rollback.
9. Dokumentasi.

Jika suatu Phase BLOCKED karena kredensial atau persetujuan, lanjutkan Phase lain yang independen.

### 10. INSTRUKSI EKSEKUSI

Mulai dengan:
1. Baca laporan Phase 4–25.
2. Verifikasi Git branch, HEAD, dan working tree.
3. Pastikan database `pos_cafe_resto` tidak berubah.
4. Verifikasi `pos_dev_test`.
5. Identifikasi container dan service aktif.
6. Buat checkpoint sebelum perubahan.

Kerjakan seluruh audit READ-ONLY dan perbaikan DEV yang aman secara otomatis.

Jalankan soak test bersamaan dengan pekerjaan lain yang tidak mengganggu kestabilan observasi.

Jangan menunggu Phase 26 selesai untuk mengerjakan audit independen.

### 11. STOP CONDITION

STOP sebelum:
- Pairing WhatsApp.
- Pengiriman pesan eksternal.
- Transaksi Midtrans.
- Penggunaan Production credentials.
- Deployment staging yang mengubah konfigurasi aktif.
- Deployment Production.
- Perubahan database aktif.
- Tindakan berisiko kehilangan data.

Tampilkan kebutuhan dan dampaknya, lalu tunggu persetujuan operator.

### FINAL RULE

Jangan mengklaim Production Ready hanya karena DEV dan unit test PASS.

Production Readiness memerlukan integrasi nyata yang tervalidasi, stabilitas terukur, staging yang siap, backup/restore, keamanan, UAT, serta persetujuan deployment.

**Selesaikan Phase 26–30, hasilkan laporan final, lalu STOP. Tidak ada Production Deployment.**