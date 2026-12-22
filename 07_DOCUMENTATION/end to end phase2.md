# MASTER EXECUTION
# POS CAFE & RESTO
# PHASE 4–7: END-TO-END INTEGRATION, SECURITY, STABILITY & PRODUCTION READINESS

Project:
`/home/rama/Documents/POS`

Branch baseline:
`main`

Latest known Git checkpoint:
- `06c21fc`
- `8055d69`
- `f8983c9`
- `add9258`
- `681f892`
- `c3287d5`
- `cb6969a`

Baseline status:
`DEV READY — PASS WITH CONDITIONS`

Baseline report:
`07_DOCUMENTATION/DEV/DEV_E2E_HARDENING_AND_QA_REPORT.md`

---

# 1. OBJECTIVE

Laksanakan seluruh pekerjaan lanjutan untuk membawa aplikasi POS Cafe & Resto dari:

`DEV READY — PASS WITH CONDITIONS`

menuju:

`PRODUCTION READY`

Seluruh proses dikerjakan secara berurutan, terintegrasi, terukur, dan terdokumentasi.

Cakupan pekerjaan:

1. Dependency Security Remediation.
2. Official Midtrans Sandbox Integration.
3. GOWA WhatsApp Integration.
4. Frontend Browser E2E Testing.
5. Backend & Database Regression.
6. Full Business Workflow Testing.
7. Security Audit.
8. Stability & Crash Audit.
9. Performance & Load Testing.
10. Backup & Disaster Recovery.
11. Final Production Readiness Audit.

Jangan hanya menjalankan build dan unit test. Buktikan bahwa aplikasi dapat menjalankan proses operasional POS secara menyeluruh.

---

# 2. PROJECT PRINCIPLES

Seluruh pekerjaan wajib mengikuti prinsip berikut:

- Evidence First.
- Never Guess.
- Production Data Protection.
- Rollback First.
- Security Before Convenience.
- Human Approval Before Irreversible Actions.
- No Fake or Mock Success Claims.
- No Business Logic Regression.
- No Silent Failure.
- No Unapproved Production Changes.

Pertahankan arsitektur, business logic, API contract, database schema, dan fitur yang sudah ada.

Jangan melakukan refactor besar hanya untuk mempermudah pengujian.

---

# 3. NON-NEGOTIABLE SAFETY RULES

## Environment Isolation

Pisahkan secara tegas:

- DEV.
- TEST.
- MIDTRANS SANDBOX.
- GOWA TEST DEVICE.
- PRODUCTION.

Ketentuan:

1. Pengujian internal menggunakan database DEV terisolasi.
2. Midtrans menggunakan akun dan credential Sandbox.
3. GOWA menggunakan perangkat dan nomor pengujian.
4. Production database tidak boleh digunakan.
5. Jangan menghubungkan test backend ke database sandbox aktif `pos_cafe_resto`.
6. Jangan menggunakan Production credential.
7. Jangan mengirim pesan WhatsApp kepada pelanggan sebenarnya.
8. Jangan membuat transaksi pembayaran sungguhan.
9. Jangan melakukan deployment Production.

## Data Protection

Jangan:

- Menghapus database atau volume.
- Menjalankan destructive migration.
- Mengubah migration history.
- Menghapus data operasional.
- Melakukan reset database aktif.
- Menghapus container yang tidak terkait dengan pekerjaan.
- Mengubah konfigurasi stack aktif tanpa persetujuan.

## Source Code

- Jangan mengubah business logic tanpa bukti masalah.
- Perubahan harus minimal dan terukur.
- Jangan menghapus fitur lama.
- Jangan mengubah endpoint contract tanpa alasan dan dokumentasi.
- Jangan melakukan commit otomatis selain perubahan yang secara eksplisit diotorisasi.
- Jangan menggunakan `git reset --hard`.
- Jangan menggunakan `git clean -fd`.
- Jangan menggunakan `npm audit fix --force`.

## Credentials

- Jangan mencetak password, token, API key, atau private key.
- Jangan memasukkan secret ke laporan.
- Gunakan environment variable atau secret management.
- Jangan menyimpan credential Production pada environment DEV.
- Jika credential Sandbox belum tersedia, tandai pengujian sebagai BLOCKED.

---

# 4. PHASE 4 — DEPENDENCY SECURITY REMEDIATION

## Objective

Menangani seluruh 8 npm security advisories yang ditemukan pada audit sebelumnya.

Baseline:

- Runtime dependencies: 0 vulnerability.
- Dev/build/test dependencies: 8 advisories.
- Vite: critical advisory.
- Vitest: critical advisory.
- Tinypool: critical advisory.
- jsdom: high advisory.
- parse5 dan dependency transitif lainnya: advisory terkait.

Versi target yang pernah diidentifikasi:

- Vite: `8.4.5`
- Vitest: `5.1.2`
- jsdom: `31.3.0`

Versi tersebut adalah kandidat awal, bukan perintah untuk memaksakan upgrade. Verifikasi versi aman dan kompatibilitas aktual sebelum mengubah dependency.

## TASK 4.1 — Dependency Inventory

Periksa:

- `package.json`
- `package-lock.json`
- npm version
- Node.js version
- Vite configuration
- Vitest configuration
- Testing Library compatibility
- Tauri integration
- Build scripts

Catat versi sebelum perubahan.

## TASK 4.2 — Compatibility Review

Periksa:

- Node engine requirements.
- Peer dependencies.
- Vite plugin compatibility.
- Vitest compatibility.
- jsdom compatibility.
- React compatibility.
- Tauri build integration.
- Existing test configuration.

Jangan mengasumsikan seluruh versi major kompatibel.

## TASK 4.3 — Controlled Upgrade

Lakukan upgrade secara bertahap:

1. Vite dan plugin terkait.
2. Vitest dan dependency terkait.
3. jsdom dan parse5.
4. Testing Library.
5. Dependency transitif.

Setiap kelompok wajib diuji sebelum melanjutkan.

## TASK 4.4 — Security Verification

Jalankan:

- `npm audit`
- `npm audit --omit=dev`
- Dependency tree inspection.
- Lockfile consistency.
- Dependency provenance review jika tersedia.

Target:

- 0 Critical.
- 0 High yang belum ditangani.
- Moderate dan Low harus dianalisis serta didokumentasikan.
- Runtime dependencies tidak memiliki vulnerability yang belum ditangani.

Jangan mengklaim aman hanya karena vulnerability berada di devDependencies.

Jika advisory tidak dapat diperbaiki karena kompatibilitas:

- Dokumentasikan package.
- Advisory ID.
- Severity.
- Attack vector.
- Exposure.
- Mitigation.
- Residual risk.
- Rekomendasi upgrade berikutnya.

## TASK 4.5 — Regression

Jalankan:

- `npm test`
- `npx tsc --noEmit`
- `npm run build`

Jika aplikasi menggunakan Tauri:

- Build desktop.
- Tauri configuration validation.
- Auto-updater compatibility.
- Desktop smoke test.

Buat:

`07_DOCUMENTATION/PHASE4/PHASE4_DEPENDENCY_SECURITY_REPORT.md`

---

# 5. PHASE 5 — OFFICIAL MIDTRANS SANDBOX E2E

## Objective

Membuktikan integrasi pembayaran QRIS secara resmi menggunakan Midtrans Sandbox.

Jangan menggunakan credential Production.

## TASK 5.1 — Preflight

Periksa:

- Midtrans configuration.
- Sandbox base URL.
- Server Key availability.
- Client Key configuration.
- Payment provider selection.
- Callback URL.
- Webhook endpoint.
- Signature validation.
- Amount validation.
- Currency validation.
- Payment status mapping.

Gunakan nama environment variable saja dalam laporan.

Jangan mencetak nilainya.

Jika `MIDTRANS_SANDBOX_SERVER_KEY` belum tersedia:

STOP pengujian eksternal dan laporkan BLOCKED.

## TASK 5.2 — QRIS Creation

Uji:

1. Membuat order.
2. Meminta QRIS.
3. Mengirim request ke Midtrans Sandbox.
4. Menerima response.
5. Menyimpan transaction ID.
6. Menyimpan payment reference.
7. Menampilkan QRIS pada frontend.
8. Menangani timeout.
9. Menangani duplicate request.

## TASK 5.3 — Payment Lifecycle

Uji:

- PENDING.
- SETTLEMENT.
- EXPIRE.
- CANCEL.
- DENY jika dapat disimulasikan.
- REFUND jika tersedia pada akun Sandbox.
- Duplicate notification.
- Delayed notification.
- Out-of-order notification.

Jangan menganggap response API sukses sebagai bukti pembayaran selesai.

Status pembayaran harus mengikuti notifikasi dan mekanisme verifikasi resmi yang benar.

## TASK 5.4 — Webhook Security

Uji:

- Signature valid.
- Signature invalid.
- Amount mismatch.
- Order ID mismatch.
- Duplicate webhook.
- Replay webhook.
- Invalid transaction status.
- Unknown transaction.
- Concurrent webhook.
- Delayed webhook.

Pastikan:

- Invalid signature ditolak.
- Duplicate webhook tidak menghasilkan double payment.
- Payment status konsisten.
- Receipt tidak terduplikasi.
- Idempotency berfungsi.

## TASK 5.5 — End-to-End Workflow

Buktikan:

`Order → QRIS → Midtrans Sandbox → Payment Notification → Signature Verification → Payment Update → Receipt → Reconciliation`

Periksa database sebelum dan sesudah pengujian.

Jangan menggunakan database Production.

Buat:

`07_DOCUMENTATION/PHASE5/PHASE5_MIDTRANS_SANDBOX_E2E_REPORT.md`

Jika integrasi eksternal gagal, pisahkan:
- Application defect.
- Configuration defect.
- Provider error.
- Network error.
- Test account limitation.

---

# 6. PHASE 6 — GOWA WHATSAPP INTEGRATION

## Objective

Memastikan integrasi WhatsApp berjalan stabil menggunakan GOWA dan perangkat pengujian.

Jangan menghubungkan nomor pelanggan atau nomor operasional sebenarnya tanpa persetujuan.

## TASK 6.1 — GOWA Preflight

Audit:

- GOWA container.
- Image version.
- API endpoint.
- Authentication.
- Webhook configuration.
- Database configuration.
- Device configuration.
- Session persistence.
- Docker network.
- Reconnect behavior.

Jangan mengaktifkan GOWA secara otomatis jika konfigurasi belum aman.

## TASK 6.2 — Pairing Test

Hanya jika operator telah menyediakan nomor dan perangkat pengujian serta menyetujui pairing:

- Pairing.
- QR refresh.
- Session persistence.
- Disconnect.
- Reconnect.
- Logout.
- Re-pairing.

Jangan menampilkan QR pairing atau credential sensitif dalam laporan publik.

## TASK 6.3 — Messaging Test

Gunakan nomor pengujian yang disetujui.

Uji:

- Outgoing message.
- Incoming message.
- Delivery status.
- Failed delivery.
- Retry.
- Duplicate request.
- Message deduplication.
- Timeout.
- Reconnect.
- Webhook validation.

Jangan mengirim pesan massal.

## TASK 6.4 — POS Integration

Uji:

- Order notification.
- Payment notification.
- Receipt notification.
- Cancellation notification.
- Refund notification.
- Shift summary notification jika fitur tersedia.

Pastikan notifikasi tidak menggandakan transaksi dan tidak mengubah status pembayaran secara langsung.

Buat:

`07_DOCUMENTATION/PHASE6/PHASE6_GOWA_INTEGRATION_REPORT.md`

Jika nomor uji atau otorisasi pairing belum tersedia, tandai BLOCKED dan lanjutkan pekerjaan independen yang aman.

---

# 7. PHASE 7 — FRONTEND BROWSER E2E & FULL BUSINESS WORKFLOW

## Objective

Memastikan frontend bekerja secara nyata di browser, bukan hanya berhasil build.

Gunakan Playwright atau framework E2E yang kompatibel.

## TASK 7.1 — Browser Test Infrastructure

Periksa:

- Playwright compatibility.
- Browser installation.
- Test environment.
- API base URL.
- Authentication fixtures.
- Test data isolation.
- Screenshot evidence.
- Trace capture.

Gunakan akun DEV.

## TASK 7.2 — Frontend Page Coverage

Audit seluruh halaman frontend.

Baseline yang diketahui:
- 16 halaman.
- 3 hooks.
- 4 test files.
- 11 automated tests.

Buat coverage matrix:

- Halaman.
- Route.
- Component.
- Test case.
- Expected behavior.
- Actual behavior.
- PASS/FAIL.

## TASK 7.3 — UI Interaction

Uji:

- Login.
- Logout.
- Sidebar.
- Navigation.
- Light mode.
- Dark mode.
- Dashboard.
- Product catalog.
- Customer management.
- Inventory.
- Orders.
- Cashier.
- KDS.
- BDS.
- Tables.
- Reports.
- Users and roles.
- Settings.
- Receipt.

Jangan menganggap halaman PASS hanya karena route berhasil dibuka.

Verifikasi interaksi utama, validasi form, loading state, error state, dan API response.

## TASK 7.4 — Responsive Testing

Uji:

- Desktop.
- Laptop.
- Tablet.
- Mobile viewport.

Periksa:

- Layout overflow.
- Navigation.
- Modal.
- Tables.
- Form.
- Sidebar.
- Dialog.
- Button accessibility.

## TASK 7.5 — Full Business Workflow

Uji:

`Login → Shift Open → Order → Product Selection → Submit → KDS/BDS → Payment → Receipt → Reprint → Refund → Shift Close → Reports`

Uji variasi:

- DINE_IN.
- TAKEAWAY.
- ONLINE.
- CASH.
- QRIS Sandbox.
- Cancellation.
- Partial refund.
- Full refund.
- Multiple items.
- Multiple outlets.
- Concurrent cashier operations.

Buat:

`07_DOCUMENTATION/PHASE7/PHASE7_PLAYWRIGHT_E2E_REPORT.md`

---

# 8. PHASE 8 — SECURITY & BACKEND AUDIT

## TASK 8.1 — Backend Security

Periksa:

- Authentication.
- Authorization.
- RBAC.
- JWT/session.
- Password handling.
- Rate limiting.
- CORS.
- CSRF.
- SQL injection.
- Input validation.
- Error handling.
- Sensitive data exposure.
- Audit logging.

## TASK 8.2 — Rust Code Audit

Tinjau seluruh:

- `unwrap()`.
- `expect()`.
- Panic paths.
- Unhandled errors.
- TODO/FIXME.
- Unsafe blocks.
- Unbounded operations.
- Database transaction handling.

Khusus 4 `.unwrap()` yang sebelumnya ditemukan di `backend/src/routes/`:

- Identifikasi lokasi.
- Analisis input yang dapat memicu panic.
- Periksa apakah dapat dicapai melalui request pengguna.
- Perbaiki hanya jika memang berisiko.
- Tambahkan regression test.

Jangan mengganti seluruh `unwrap()` secara massal tanpa analisis.

## TASK 8.3 — Outlet Isolation

Uji seluruh 8 role:

- admin.
- owner.
- manager.
- kasir.
- waiter.
- kitchen.
- bar.
- inventory.

Periksa akses antar-outlet dan pembatasan endpoint.

## TASK 8.4 — Security Regression

Pastikan perubahan tidak merusak:

- Payment signature validation.
- Idempotency.
- RBAC.
- Outlet isolation.
- Webhook security.
- Session invalidation.

Buat:

`07_DOCUMENTATION/PHASE8/PHASE8_SECURITY_AUDIT_REPORT.md`

---

# 9. PHASE 9 — STABILITY, CRASH & RELIABILITY AUDIT

## Objective

Membuktikan bahwa aplikasi dapat berjalan stabil dalam pengujian berkelanjutan.

## TASK 9.1 — Container Stability

Monitor:

- Restart count.
- OOMKilled.
- Exit code.
- Health status.
- CPU.
- RAM.
- Network.
- Disk.
- Container logs.

## TASK 9.2 — Backend Stability

Uji:

- Repeated API requests.
- Concurrent orders.
- Concurrent payment requests.
- Database reconnect.
- Network interruption.
- Service recovery.
- Transaction rollback.

## TASK 9.3 — Frontend Stability

Periksa:

- JavaScript exceptions.
- Unhandled promise rejections.
- Failed API requests.
- Infinite loading.
- UI freezes.
- Memory growth.
- Repeated navigation.

## TASK 9.4 — Long-Running Test

Target:

24 jam.

Jika lingkungan memungkinkan, lanjutkan hingga 72 jam.

Gunakan monitoring yang tidak memodifikasi environment di luar DEV.

Catat:
- Observation start.
- Observation end.
- Actual duration.
- CPU baseline dan peak.
- RAM baseline dan peak.
- Restart count.
- OOM events.
- API error count.
- Browser exceptions.
- Database connection failures.

Jangan mengklaim 24 atau 72 jam jika durasi aktual belum tercapai.

Jika sesi tidak dapat berjalan terus-menerus:
- Siapkan prosedur monitoring aman.
- Catat durasi pengamatan yang benar-benar dilakukan.
- Tandai long-running stability sebagai INCOMPLETE.

Buat:

`07_DOCUMENTATION/PHASE9/PHASE9_STABILITY_CRASH_REPORT.md`

---

# 10. PHASE 10 — PERFORMANCE & LOAD TESTING

## Objective

Mengukur kemampuan aplikasi menangani aktivitas kasir dan transaksi bersamaan.

Baseline sebelumnya:

- `/health` p95: 4.1 ms.
- `/products` p95: 221.3 ms.
- `/reports/dashboard` p95: 140.5 ms.
- Concurrency sebelumnya: 10.

## TASK 10.1 — Load Test

Gunakan environment DEV.

Uji bertahap:

- 1 concurrent user.
- 5 concurrent users.
- 10 concurrent users.
- 20 concurrent users.
- 50 concurrent users jika kapasitas host memungkinkan.

Jangan langsung melakukan stress test ekstrem.

## TASK 10.2 — Metrics

Ukur:

- Requests per second.
- p50 latency.
- p95 latency.
- p99 latency.
- Error rate.
- CPU.
- RAM.
- Database connections.
- Query duration.
- Lock contention.

## TASK 10.3 — Business Load

Uji:

- Product browsing.
- Order creation.
- Order submission.
- Payment creation.
- Receipt generation.
- Dashboard reports.
- Concurrent cashier operations.

Pastikan tidak ada:

- Double order.
- Double payment.
- Double inventory deduction.
- Duplicate receipt.
- Lost transaction.
- Incorrect shift totals.

Buat:

`07_DOCUMENTATION/PHASE10/PHASE10_PERFORMANCE_REPORT.md`

---

# 11. PHASE 11 — BACKUP, RESTORE & DISASTER RECOVERY

## Objective

Membuktikan sistem dapat dipulihkan setelah kegagalan.

## TASK 11.1 — Backup

Audit:

- PostgreSQL backup.
- Backup schedule.
- Retention policy.
- Backup permissions.
- Backup encryption.
- Integrity checksum.

Jangan mengambil backup dari database aktif untuk eksperimen yang berisiko.

Gunakan DEV database.

## TASK 11.2 — Restore Drill

Gunakan database restore terisolasi.

Uji:

1. Create backup.
2. Verify checksum.
3. Restore to isolated PostgreSQL.
4. Verify schema.
5. Verify row counts.
6. Verify foreign keys.
7. Verify indexes.
8. Run application smoke test.
9. Verify order/payment consistency.

## TASK 11.3 — Recovery Plan

Dokumentasikan:

- RPO.
- RTO.
- Backup frequency.
- Recovery procedure.
- Database recovery.
- Application rollback.
- Configuration rollback.
- Secret recovery procedure.

Jangan menguji restore dengan menimpa database aktif.

Buat:

`07_DOCUMENTATION/PHASE11/PHASE11_BACKUP_RESTORE_DR_REPORT.md`

---

# 12. PHASE 12 — PRODUCTION READINESS AUDIT

## Objective

Menilai kesiapan aplikasi untuk digunakan dalam operasional Cafe & Resto sebenarnya.

Audit seluruh:

### Application

- Backend.
- Frontend.
- API.
- Business logic.
- Error handling.
- Logging.
- Monitoring.

### Infrastructure

- Docker Compose.
- Container health.
- Resource limits.
- Persistent volumes.
- Network isolation.
- Reverse proxy.
- HTTPS.
- Domain.
- Firewall.

### Database

- Production database separation.
- Migration strategy.
- Backup.
- Restore.
- Connection pool.
- Data integrity.
- Access control.

### Security

- Secret management.
- TLS.
- RBAC.
- Session management.
- Audit logging.
- Dependency security.
- Vulnerability remediation.

### Payment

- Midtrans Production readiness checklist.
- Credential separation.
- Webhook HTTPS.
- Signature validation.
- Reconciliation.
- Refund handling.
- Payment incident handling.

Jangan memasukkan credential Production.

### WhatsApp

- GOWA stability.
- Device ownership.
- Session persistence.
- Retry.
- Webhook.
- Message deduplication.
- Operational fallback.

### Operations

- Cashier workflow.
- Shift closing.
- Reports.
- Inventory.
- Refund.
- Receipt.
- Multi-outlet.
- User administration.

### Recovery

- Backup.
- Restore.
- Rollback.
- Incident response.
- Monitoring alert.

Buat:

`07_DOCUMENTATION/PHASE12/PHASE12_PRODUCTION_READINESS_AUDIT.md`

---

# 13. REQUIRED MASTER DOCUMENTATION

Simpan seluruh laporan dalam:

`07_DOCUMENTATION/PRODUCTION_READINESS/`

Buat:

1. `MASTER_EXECUTIVE_SUMMARY.md`
2. `DEPENDENCY_SECURITY_REPORT.md`
3. `MIDTRANS_SANDBOX_E2E_REPORT.md`
4. `GOWA_INTEGRATION_REPORT.md`
5. `PLAYWRIGHT_E2E_REPORT.md`
6. `BACKEND_SECURITY_REPORT.md`
7. `STABILITY_CRASH_REPORT.md`
8. `PERFORMANCE_LOAD_REPORT.md`
9. `BACKUP_RESTORE_REPORT.md`
10. `PRODUCTION_READINESS_AUDIT.md`
11. `PRODUCTION_BLOCKER_REGISTER.md`
12. `PRODUCTION_DEPLOYMENT_CHECKLIST.md`
13. `ROLLBACK_RUNBOOK.md`
14. `KNOWN_LIMITATIONS.md`

Setiap laporan wajib memiliki:

- Objective.
- Scope.
- Environment.
- Preconditions.
- Commands executed.
- Test cases.
- Expected result.
- Actual result.
- Evidence.
- PASS/FAIL/BLOCKED/SKIPPED.
- Known issues.
- Risk level.
- Recommendation.

---

# 14. EXECUTION CONTROL

Kerjakan seluruh phase secara berurutan.

Tidak perlu meminta persetujuan berulang untuk pemeriksaan READ-ONLY dan pengujian DEV yang aman.

Namun, persetujuan tambahan WAJIB sebelum:

- Pairing perangkat WhatsApp.
- Mengirim pesan eksternal.
- Mengubah konfigurasi environment aktif.
- Menjalankan destructive operation.
- Mengubah database aktif.
- Menghapus container atau volume.
- Mengubah business logic yang berdampak besar.
- Menggunakan credential Production.
- Melakukan transaksi sungguhan.
- Deployment Production.

Jika satu task BLOCKED karena credential atau perangkat belum tersedia:

1. Dokumentasikan blocker.
2. Jangan membuat credential palsu.
3. Jangan melewati validasi.
4. Lanjutkan task independen yang aman.
5. Tandai hasil keseluruhan sebagai WITH CONDITIONS atau BLOCKED.

---

# 15. FINAL QUALITY GATE

Gunakan status berikut:

## DEV READY
Pengujian internal selesai dan environment DEV stabil.

## INTEGRATION READY
Integrasi Midtrans Sandbox dan GOWA telah berhasil diuji sesuai cakupannya.

## UAT READY
Seluruh workflow siap diuji oleh pengguna operasional.

## PRODUCTION READY
Seluruh quality gate Production telah lulus dan tidak ada blocker kritis yang belum diselesaikan.

## NOT READY FOR PRODUCTION
Masih terdapat risiko atau pengujian wajib yang belum lulus.

## BLOCKED
Pengujian tidak dapat diselesaikan karena prasyarat penting belum tersedia.

Jangan menyamakan DEV READY dengan PRODUCTION READY.

---

# 16. FINAL INSTRUCTION

Laksanakan seluruh rangkaian Phase 4–12.

Prioritaskan keamanan, integritas transaksi, konsistensi database, stabilitas aplikasi, dan kemampuan recovery.

Jangan melakukan Production deployment.

Jangan mengaktifkan Production credential.

Jangan mengubah sistem operasional aktif.

Setelah seluruh pekerjaan selesai:

1. Verifikasi Git state.
2. Verifikasi database isolation.
3. Verifikasi container state.
4. Verifikasi seluruh test evidence.
5. Verifikasi seluruh laporan.
6. Buat MASTER_EXECUTIVE_SUMMARY.md.
7. Buat PRODUCTION_BLOCKER_REGISTER.md.
8. Berikan keputusan akhir yang jujur.

STOP setelah audit Production Readiness selesai.

Tunggu persetujuan operator untuk tahap deployment Production.