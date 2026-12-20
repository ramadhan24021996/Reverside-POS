# TASK: POS SECURITY HARDENING & REPOSITORY BASELINE

Project: POS Cafe & Resto  
Repository: `/home/rama/Documents/POS`  
Primary Audit: `docs/audit.md`  
PRD: `PRD_POS_Cafe_Resto_v1.0.md`

## 1. OBJECTIVE

Lakukan perbaikan terhadap temuan audit POS prioritas HIGH dan MEDIUM, khususnya FINDING-001 sampai FINDING-009.

Tujuan:
- Memperkuat keamanan backend.
- Memastikan konfigurasi production fail-closed.
- Memperbaiki keamanan autentikasi dan realtime.
- Memastikan event processing dapat diandalkan.
- Menjaga stabilitas transaksi POS.
- Membuat Git baseline yang aman.

## 2. MANDATORY RULES

1. Baca seluruh `docs/audit.md` sebelum melakukan perubahan.
2. Jangan mengasumsikan isi FINDING-004 sampai FINDING-009. Gunakan bukti dan rekomendasi yang tercatat di audit.
3. Jangan menghapus fitur yang sudah berjalan.
4. Jangan melakukan destructive refactor.
5. Jangan mengubah kontrak API tanpa alasan dan dokumentasi.
6. Jangan mengubah struktur database secara destruktif.
7. Jangan menggunakan mock, dummy, atau simulated production data.
8. Jangan mengubah konfigurasi pembayaran sandbox menjadi live.
9. Jangan mengubah source code GOWA.
10. Jangan menjalankan integrasi GOWA pada tahap ini.
11. Buat backup sebelum perubahan yang menyentuh database atau konfigurasi penting.
12. Setiap perubahan harus memiliki bukti pengujian.

## 3. SECURITY FINDINGS

### FINDING-001 — Rate Limiting

Implementasikan rate limiting untuk:
- `/api/v1/auth/login`
- Endpoint autentikasi sensitif.
- Endpoint administratif yang berisiko.

Persyaratan:
- Gunakan mekanisme yang sesuai dengan arsitektur Axum.
- Berikan HTTP 429 ketika batas terlampaui.
- Hindari lockout permanen yang dapat dimanfaatkan untuk DoS.
- Catat aktivitas keamanan tanpa menyimpan password atau token.
- Pastikan rate limit dapat dikonfigurasi melalui environment.

### FINDING-002 — SSE Token Security

Audit endpoint:

`/api/v1/events/stream?token=...`

Evaluasi risiko kebocoran token melalui:
- Browser history.
- Reverse proxy access log.
- Monitoring.
- Referer.
- Application log.

Implementasikan mekanisme autentikasi SSE yang lebih aman dan kompatibel dengan browser.

Pertimbangkan cookie HttpOnly, Secure, SameSite dengan validasi origin dan CSRF yang sesuai.

Jangan menghilangkan autentikasi SSE.

### FINDING-003 — Production Fail-Closed

Pastikan:
- `ENABLE_DEV_SEED=false` menjadi konfigurasi production.
- Fallback development secret tidak dapat digunakan dalam production.
- Default password demo tidak dapat digunakan dalam production.
- Startup production gagal jika secret wajib belum tersedia.
- Konfigurasi development tetap dapat digunakan secara eksplisit.

### FINDING-004 sampai FINDING-009

Baca detail masing-masing temuan dari `docs/audit.md`.

Untuk setiap temuan:
1. Identifikasi akar masalah.
2. Identifikasi file terkait.
3. Tentukan risiko perubahan.
4. Implementasikan perbaikan minimal.
5. Buat pengujian regresi.
6. Dokumentasikan hasilnya.

## 4. DATABASE AND EVENT RELIABILITY

Periksa implementasi `outbox_events`.

Pastikan status PUBLISHED tidak diberikan sebelum event benar-benar berhasil diproses sesuai mekanisme yang ditetapkan.

Evaluasi:
- Transactional outbox.
- Event status.
- Retry.
- Idempotency.
- Duplicate processing.
- Failed event handling.

Jangan mengubah mekanisme event sebelum memahami implementasi saat ini.

## 5. GIT BASELINE

Periksa apakah repository sudah memiliki `.git`.

Jika belum:
- Jalankan Git initialization.
- Buat `.gitignore`.
- Pastikan `.env`, secret, credential, database dump, dan data sensitif tidak masuk Git.
- Jangan menghapus file project.
- Jangan melakukan force push.
- Jangan mengubah remote repository tanpa persetujuan.

Jika sudah ada Git:
- Jangan melakukan git init ulang.
- Periksa status dan riwayat commit.
- Jangan menimpa perubahan pengguna.

Buat baseline commit hanya setelah memastikan tidak ada secret atau data sensitif.

## 6. REGRESSION TEST

Setelah perbaikan, jalankan:

Backend:
- `cargo fmt --check`
- `cargo test`
- `cargo build --release`

Frontend:
- `npm run build`
- Jalankan test yang tersedia.

Docker:
- Validasi Docker Compose.
- Rebuild service yang berubah.
- Periksa health seluruh container.

API:
- Login seluruh role.
- Logout dan session revocation.
- RBAC.
- Order creation.
- Order idempotency.
- KDS/BDS routing.
- Payment sandbox.
- Webhook signature.
- Inventory deduction.
- Refund authorization.
- Shift reconciliation.
- Reports.
- SSE authentication.

Bandingkan hasil dengan baseline audit sebelumnya.

## 7. DOCUMENTATION

Perbarui:
- `docs/audit.md`
- `docs/06-risk-register-and-decisions.md`
- README jika konfigurasi atau instruksi deployment berubah.

Setiap temuan harus memiliki status:
- OPEN
- IN_PROGRESS
- FIXED
- VERIFIED
- ACCEPTED_RISK

Jangan menyatakan FIXED jika belum ada bukti pengujian.

## 8. FINAL REPORT

Buat laporan:

`docs/security-hardening-report.md`

Isi:
1. Executive Summary.
2. Temuan sebelum perbaikan.
3. Root Cause.
4. File yang berubah.
5. Perubahan implementasi.
6. Pengujian sebelum dan sesudah.
7. Hasil Docker.
8. Hasil API regression.
9. Git baseline.
10. Temuan yang masih terbuka.
11. Risiko residual.
12. Production Readiness Assessment.

## 9. STOP CONDITIONS

Hentikan perubahan dan laporkan jika:
- Diperlukan perubahan database destruktif.
- Diperlukan perubahan kontrak API yang memengaruhi frontend.
- Diperlukan penghapusan fitur.
- Ditemukan secret aktif dalam repository.
- Pengujian regresi menunjukkan transaksi POS terganggu.
- Perubahan tidak dapat diverifikasi.

Jangan lanjutkan integrasi GOWA sebelum tahap security hardening selesai dan diverifikasi.

FINAL OBJECTIVE:

POS harus tetap berfungsi seperti baseline sebelumnya, dengan seluruh temuan keamanan yang dapat diperbaiki sudah ditutup, hasil pengujian terdokumentasi, dan Git baseline tersedia untuk rollback.S