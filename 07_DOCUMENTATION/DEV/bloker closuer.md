# MASTER PROMPT — POS CAFE & RESTO
## PHASE 20–25: FINAL BLOCKER CLOSURE

**Project:** `/home/rama/Documents/POS`  
**Dokumentasi:** `07_DOCUMENTATION/PRODUCTION_READINESS/`  
**Referensi utama:** `FINAL_EXECUTIVE_SUMMARY.md`, `FINAL_BLOCKER_REGISTER.md`, `PHASE13_PAYMENT_SAFETY.md` dan laporan Phase 4–19.

### 1. TUJUAN

Tutup seluruh blocker yang tersisa secara efisien tanpa mengulang pekerjaan yang sudah PASS.

Target:
- Playwright Browser E2E.
- Stability Soak Test 24–72 jam.
- GOWA Integration.
- Midtrans Official Sandbox.
- Dependency Security Remediation.
- Final Production Readiness Audit.

Status awal:
`DEV READY — PASS WITH CONDITIONS`  
`PRODUCTION READY — NOT APPROVED`

### 2. ATURAN KESELAMATAN

1. Baca laporan Phase 4–19 sebelum bertindak.
2. Verifikasi Git HEAD dan working tree.
3. Pertahankan seluruh fitur, UI, API, business logic, schema, migration, environment variable, dan Docker service names.
4. Jangan mengulang refactor P13. Empat `.unwrap()` sudah dihapus; verifikasi hasilnya saja.
5. Gunakan DEV dan Sandbox, bukan Production.
6. Jangan mengubah database aktif `pos_cafe_resto` tanpa persetujuan.
7. Jangan menggunakan mock/stub/dummy untuk mengklaim integrasi nyata berhasil.
8. Jangan menggunakan `npm audit fix --force`.
9. Jangan menghapus file atau data tanpa backup.
10. Setiap perubahan wajib memiliki checkpoint, pengujian, dan rollback.
11. Jangan melakukan transaksi eksternal, pairing WhatsApp, pengiriman pesan, atau deployment Production tanpa persetujuan eksplisit.
12. Jangan mengklaim test berhasil jika belum dijalankan.

### 3. PHASE 20 — PLAYWRIGHT BROWSER E2E

- Periksa frontend dan laporan P14.
- Instal `@playwright/test` dengan versi kompatibel.
- Siapkan Chromium dan konfigurasi test.
- Gunakan database DEV terisolasi.
- Buat pengujian browser untuk:
  - Login/logout.
  - Authentication dan RBAC.
  - Dashboard.
  - Produk dan kategori.
  - Meja.
  - Order DINE_IN, TAKEAWAY, ONLINE.
  - Pembayaran CASH dan QRIS Sandbox.
  - Receipt.
  - Laporan.
  - Navigasi dan validasi form.
- Uji error state, loading state, dan akses yang ditolak.
- Jalankan seluruh Playwright, Vitest, TypeScript, dan frontend build.
- Catat test yang gagal tanpa menyembunyikannya.

**Acceptance:** seluruh alur kritis yang masuk cakupan E2E berhasil di browser nyata.

### 4. PHASE 21 — STABILITY SOAK TEST

- Siapkan observasi minimal 24 jam, target 72 jam.
- Pantau:
  - Container restart.
  - OOM.
  - CPU/RAM.
  - Disk.
  - PostgreSQL connections.
  - API latency.
  - HTTP error.
  - Backend/frontend logs.
  - Memory growth.
- Jangan melakukan restart selama observasi kecuali diperlukan untuk keselamatan sistem.
- Jika restart diperlukan, catat alasan dan dampaknya.
- Jika proses terputus, laporkan durasi aktual dan lanjutkan observasi.
- Jangan membuat klaim 24h/72h berdasarkan snapshot.

**Acceptance:** tersedia bukti waktu observasi aktual, tren resource, error, restart, dan anomali.

### 5. PHASE 22 — GOWA INTEGRATION

- Baca `PHASE16_GOWA_INTEGRATION.md`.
- Verifikasi penyebab `Exited (0)`.
- Audit command, entrypoint, restart policy, shutdown signal, environment, healthcheck, dan koneksi backend.
- Bedakan graceful shutdown dari crash.
- Perbaiki konfigurasi lokal hanya jika aman dan tidak mengubah fungsi.
- Verifikasi container lifecycle dan konektivitas internal.
- Jangan melakukan pairing QR atau mengirim pesan eksternal tanpa persetujuan.
- Jika pairing dibutuhkan, tandai BLOCKED dan minta persetujuan.

**Acceptance:** lifecycle dan koneksi internal terbukti sehat. Integrasi WhatsApp eksternal hanya PASS setelah benar-benar diuji dengan persetujuan.

### 6. PHASE 23 — MIDTRANS OFFICIAL SANDBOX

- Baca `PHASE15_MIDTRANS_SANDBOX.md`.
- Audit server/client key, webhook, HTTPS, signature validation, callback, timeout, idempotency, dan payment reconciliation.
- Jangan mencetak atau memasukkan secret ke laporan.
- Jika `MIDTRANS_SANDBOX_SERVER_KEY` kosong, tandai BLOCKED.
- Jangan membuat kredensial palsu.
- Jika kredensial tersedia, minta persetujuan sebelum transaksi Sandbox eksternal.
- Uji create payment, callback, signature, status reconciliation, duplicate callback, timeout, dan invalid signature.
- Verifikasi tidak ada pembayaran ganda atau status yang tidak konsisten.
- Jangan memakai kredensial Production.

**Acceptance:** alur resmi Midtrans Sandbox terbukti bekerja. Adapter internal atau simulasi tidak dihitung sebagai bukti integrasi resmi.

### 7. PHASE 24 — DEPENDENCY SECURITY REMEDIATION

- Baca `DEPENDENCY_SECURITY_REPORT.md`.
- Audit ulang delapan advisory devDependencies.
- Periksa advisory resmi, versi aman, peer dependency, dan breaking changes.
- Buat branch/checkpoint khusus.
- Upgrade secara bertahap.
- Jangan menggunakan `--force`.
- Jalankan:
  - `npm audit`
  - `npm audit --omit=dev`
  - `npx tsc --noEmit`
  - `npm test`
  - `npm run build`
  - Playwright E2E
- Jika upgrade merusak kompatibilitas, rollback perubahan dependency dan dokumentasikan.

**Acceptance:** tidak ada advisory yang diabaikan tanpa dokumentasi risiko dan mitigasi.

### 8. PHASE 25 — FINAL PRODUCTION READINESS

Evaluasi seluruh bukti Phase 4–24.

Audit:
- Backend/payment security.
- Frontend security.
- Dependency security.
- Playwright E2E.
- Midtrans Sandbox.
- GOWA.
- Stability.
- Performance.
- Database integrity.
- Backup/restore.
- Authentication/RBAC.
- Logging/monitoring.
- Environment separation.
- Deployment checklist.
- Rollback readiness.

Perbarui blocker register dan klasifikasikan CRITICAL/HIGH/MEDIUM/LOW.

Gunakan status:
- PASS
- PASS WITH CONDITIONS
- BLOCKED
- INCOMPLETE
- FAIL

Tentukan status keseluruhan:
- DEV READY
- INTEGRATION READY
- UAT READY
- PRODUCTION READY
- NOT READY

Jangan menetapkan PRODUCTION READY jika masih ada blocker kritis/tinggi yang belum ditutup atau belum memiliki mitigasi formal yang disetujui.

### 9. DOKUMENTASI

Simpan di `07_DOCUMENTATION/PRODUCTION_READINESS/`.

Buat/perbarui:
- `PHASE20_PLAYWRIGHT_E2E.md`
- `PHASE21_STABILITY_SOAK_TEST.md`
- `PHASE22_GOWA_INTEGRATION.md`
- `PHASE23_MIDTRANS_SANDBOX.md`
- `PHASE24_DEPENDENCY_REMEDIATION.md`
- `PHASE25_FINAL_READINESS.md`
- `FINAL_BLOCKER_REGISTER.md`
- `FINAL_EXECUTIVE_SUMMARY.md`

Jangan menimpa laporan lama tanpa backup.

### 10. PELAPORAN DAN STOP CONDITION

Setelah setiap Phase:
- Status.
- Bukti test.
- File yang berubah.
- Risiko.
- Rollback.
- Blocker tersisa.

Jika suatu Phase BLOCKED karena kredensial, persetujuan, atau prasyarat eksternal, dokumentasikan lalu lanjutkan Phase lain yang independen.

STOP jika:
- Ada risiko kehilangan data.
- Database aktif terancam.
- Memerlukan kredensial Production.
- Memerlukan transaksi atau komunikasi eksternal.
- Memerlukan pairing WhatsApp.
- Perubahan tidak dapat di-rollback.
- Ditemukan masalah CRITICAL yang membutuhkan keputusan operator.

### 11. INSTRUKSI EKSEKUSI AKHIR

Mulai dengan membaca dokumentasi Phase 4–19 dan memverifikasi kondisi Git terkini.

Kerjakan semua pekerjaan DEV yang aman secara otomatis dan hindari audit berulang.

Prioritaskan pekerjaan independen sambil menjalankan observasi soak test selama 24–72 jam jika lingkungan memungkinkan.

Jangan menunggu soak test selesai untuk mengerjakan tugas lain yang tidak bergantung padanya.

Jangan melakukan deployment Production.

Setelah Phase 25, tampilkan laporan eksekutif, seluruh blocker tersisa, bukti pengujian, serta rekomendasi keputusan operator.

**FINAL RULE: EVIDENCE FIRST — NEVER GUESS — ROLLBACK FIRST — NO PRODUCTION DEPLOYMENT WITHOUT EXPLICIT APPROVAL.**