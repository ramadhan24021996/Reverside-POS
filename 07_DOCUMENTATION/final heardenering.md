# MASTER EXECUTION PROMPT — POS CAFE & RESTO
## Phase 13–19: Final Hardening & Production Readiness

**Project:** `/home/rama/Documents/POS`  
**Referensi:** `07_DOCUMENTATION/PRODUCTION_READINESS/`  
**Audit sebelumnya:** `end to end phase2.md`  
**Mode:** Controlled DEV Execution — Evidence First

### 1. TUJUAN

Lanjutkan Phase 13–19 secara berurutan untuk menutup seluruh blocker sebelum Production Readiness.

Jangan mengulang audit Phase 4–12 yang sudah PASS kecuali diperlukan untuk validasi regresi.

### 2. ATURAN WAJIB

- Pertahankan seluruh fitur, menu, UI, business logic, API, WebSocket, database schema, migration, dan Docker service names.
- Jangan melakukan destructive refactor.
- Jangan menghapus data, migration, file, atau konfigurasi tanpa backup.
- Jangan menggunakan mock, dummy, stub, atau simulasi sebagai bukti integrasi nyata.
- Gunakan DEV dan Sandbox saja.
- Jangan menggunakan kredensial Production.
- Jangan melakukan transaksi nyata, pairing WhatsApp, pengiriman pesan eksternal, atau deployment Production tanpa persetujuan eksplisit.
- Jangan menjalankan `npm audit fix --force`.
- Jangan mengubah database Sandbox aktif `pos_cafe_resto` tanpa persetujuan.
- Semua perubahan harus memiliki bukti, test, dan rollback.
- Jangan mengklaim PASS jika belum benar-benar diuji.

### 3. EKSEKUSI PHASE

#### PHASE 13 — Backend Payment Safety
- Audit empat `.unwrap()` di `backend/src/routes/payments.rs`.
- Periksa error handling, panic risk, concurrency, idempotency, transaction consistency, dan payment state.
- Refactor hanya jika diperlukan.
- Tambahkan regression test.
- Jalankan seluruh Rust test dan integration test.
- Pastikan tidak ada perubahan perilaku pembayaran yang tidak disengaja.

#### PHASE 14 — Playwright Browser E2E
- Periksa struktur frontend dan alur bisnis.
- Instal Playwright dengan versi kompatibel.
- Buat E2E untuk login, RBAC, dashboard, produk, kategori, meja, order, pembayaran CASH/QRIS, receipt, laporan, dan logout.
- Uji validasi form, error state, loading state, serta navigasi.
- Gunakan database DEV terisolasi.
- Jalankan seluruh test dan simpan bukti.
- Jangan mengklaim fitur lulus jika belum diuji browser.

#### PHASE 15 — Midtrans Official Sandbox
- Periksa konfigurasi dan integrasi Midtrans.
- Identifikasi kebutuhan `MIDTRANS_SANDBOX_SERVER_KEY`, client key, HTTPS tunnel, webhook, signature validation, dan callback.
- Jika kredensial belum tersedia, dokumentasikan BLOCKED dan lanjutkan pekerjaan lain.
- Jika tersedia, minta persetujuan sebelum mengaktifkan integrasi eksternal.
- Uji alur resmi Sandbox: create payment, callback, signature, status reconciliation, duplicate callback, timeout, dan idempotency.
- Jangan menggunakan Production credentials atau melakukan transaksi nyata.

#### PHASE 16 — GOWA WhatsApp Integration
- Audit `pos-gowa-sandbox`, konfigurasi, dependency, healthcheck, dan koneksi backend.
- Identifikasi penyebab container `Exited (0)`.
- Periksa `enabled`, `sandbox_mode`, device JID, dan konfigurasi terkait.
- Perbaiki masalah lokal yang aman.
- Jika memerlukan pairing QR atau pengiriman pesan, STOP dan minta persetujuan.
- Jangan mengirim pesan ke nomor eksternal tanpa persetujuan.

#### PHASE 17 — Stability & Crash Soak Test
- Siapkan monitoring CPU, RAM, disk, container restart, OOM, API latency, error log, dan database connections.
- Jalankan soak test 24 jam; target ideal 72 jam jika lingkungan memungkinkan.
- Jangan memalsukan durasi pengujian.
- Jika sesi terputus, dokumentasikan durasi aktual dan lanjutkan observasi.
- Laporkan crash, memory leak, restart, dan anomali.

#### PHASE 18 — Dependency Remediation
- Audit ulang advisories devDependencies.
- Identifikasi versi aman berdasarkan advisory resmi dan kompatibilitas peer dependencies.
- Buat checkpoint Git sebelum upgrade.
- Upgrade secara bertahap tanpa `--force`.
- Jalankan npm audit, frontend build, TypeScript, Vitest, Playwright, dan regression test.
- Jika upgrade berisiko merusak kompatibilitas, dokumentasikan dan jangan memaksakan perubahan.

#### PHASE 19 — Final Production Readiness
Audit seluruh bukti Phase 4–18:
- Dependency security.
- Backend/payment security.
- Midtrans integration.
- GOWA integration.
- Browser E2E.
- Stability.
- Performance.
- Backup/restore.
- Database integrity.
- Authentication/RBAC.
- Environment separation.
- Logging dan monitoring.
- Rollback readiness.
- Deployment checklist.

Tentukan status akhir berdasarkan bukti nyata.

### 4. QUALITY GATE

Setiap Phase wajib menghasilkan:

1. Status: PASS / PASS WITH CONDITIONS / BLOCKED / FAIL.
2. Temuan dan tingkat risiko.
3. File atau komponen yang diperiksa/diubah.
4. Perubahan yang dilakukan.
5. Test command dan hasil aktual.
6. Bukti log atau output.
7. Dampak terhadap fitur dan database.
8. Rollback procedure.
9. Dokumentasi Markdown.

Jika satu Phase gagal, perbaiki hanya jika aman, kemudian ulangi test terkait. Jangan menutupi kegagalan dengan mengubah status.

### 5. STOP CONDITION

STOP dan minta persetujuan jika:
- Memerlukan kredensial eksternal.
- Memerlukan pairing WhatsApp.
- Memerlukan pengiriman pesan atau transaksi eksternal.
- Memerlukan perubahan database aktif.
- Memerlukan perubahan Production.
- Ada risiko kehilangan data.
- Rollback tidak dapat dijamin.
- Ditemukan masalah kritis yang membutuhkan keputusan operator.

Jika satu Phase BLOCKED karena prasyarat eksternal, dokumentasikan penyebabnya dan lanjutkan Phase lain yang tidak bergantung pada prasyarat tersebut.

### 6. DOKUMENTASI

Simpan seluruh laporan di:

`07_DOCUMENTATION/PRODUCTION_READINESS/`

Buat atau perbarui:
- PHASE13_PAYMENT_SAFETY.md
- PHASE14_PLAYWRIGHT_E2E.md
- PHASE15_MIDTRANS_SANDBOX.md
- PHASE16_GOWA_INTEGRATION.md
- PHASE17_STABILITY_SOAK_TEST.md
- PHASE18_DEPENDENCY_REMEDIATION.md
- PHASE19_FINAL_READINESS.md
- FINAL_BLOCKER_REGISTER.md
- FINAL_EXECUTIVE_SUMMARY.md

Jangan menimpa laporan lama tanpa backup.

### 7. HASIL AKHIR

Tampilkan:
- Ringkasan Phase 13–19.
- Daftar file yang berubah.
- Seluruh test PASS/FAIL/BLOCKED.
- Blocker CRITICAL/HIGH/MEDIUM/LOW.
- Risiko yang masih tersisa.
- Status integrasi Midtrans dan GOWA.
- Status backup/restore dan rollback.
- Rekomendasi langkah selanjutnya.

Gunakan salah satu status:

- DEV READY
- INTEGRATION READY
- UAT READY
- PRODUCTION READY
- NOT READY
- BLOCKED

**PENTING:** Jangan menetapkan PRODUCTION READY hanya karena build dan test berhasil. Semua blocker kritis/tinggi harus ditutup atau memiliki mitigasi formal yang disetujui. UAT dan persetujuan deployment tetap menjadi keputusan operator.

### INSTRUKSI EKSEKUSI

Mulai dari membaca laporan Phase 4–12 dan memverifikasi kondisi Git terkini. Hindari mengulang pekerjaan yang sudah terbukti selesai.

Kerjakan Phase 13–19 secara berurutan dan efisien. Gunakan hasil test yang sudah tersedia sebagai baseline. Jangan meminta persetujuan untuk pemeriksaan READ-ONLY atau perbaikan DEV yang aman.

**Berhenti setelah Final Production Readiness Audit. Jangan melakukan deployment Production. Tunggu keputusan operator.**