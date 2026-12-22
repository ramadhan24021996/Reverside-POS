# GOWA FULL AUDIT — POS WHATSAPP INTEGRATION
## Comprehensive Technical Verification & Production Readiness Assessment

**Project:** POS Cafe  
**Integration:** POS Backend ↔ GOWA (Go WhatsApp Web Multidevice)  
**Environment:** Ubuntu + Docker Engine  
**Audit Mode:** READ-ONLY FIRST, CONTROLLED TESTING SECOND  
**Target:** Sandbox Verification Before Production  
**Priority:** Security, Data Integrity, Reliability, Traceability

---

# 1. PROJECT PATHS

Gunakan lokasi proyek aktual berikut:

```text
POS:
 /home/rama/Documents/POS

GOWA:
 /home/rama/Documents/GOWA/go-whatsapp-web-multidevice-main

GOWA Compose:
 /home/rama/Documents/POS/docker-compose.gowa.sandbox.yml

GOWA Environment:
 /home/rama/Documents/POS/.env.gowa

Docker Network:
 pos_gowa_internal

GOWA Container:
 pos-gowa-sandbox

GOWA Service:
 gowa_sandbox

POS Backend Container:
 pos-backend
```

GOWA internal endpoint:

```text
http://pos-gowa-sandbox:3000
```

Repository GOWA:

```text
https://github.com/aldinokemal/go-whatsapp-web-multidevice
```

---

# 2. OBJECTIVE

Lakukan audit menyeluruh untuk memastikan seluruh integrasi POS dengan GOWA benar-benar bekerja.

Jangan hanya membaca dokumentasi atau mengandalkan laporan implementasi sebelumnya.

Semua klaim harus didukung bukti aktual berupa:

- Source code.
- SQL migration.
- Docker configuration.
- Container inspection.
- Application logs.
- Unit test results.
- Integration test results.
- Database state.
- HTTP response.
- Webhook delivery evidence.
- WhatsApp delivery receipt.

Pisahkan dengan jelas:

1. IMPLEMENTED — implementasi ditemukan pada source code.
2. VERIFIED — implementasi sudah diuji dan terbukti.
3. PARTIALLY VERIFIED — baru sebagian diuji.
4. NOT VERIFIED — belum ada bukti pengujian.
5. FAILED — pengujian gagal.
6. BLOCKED — tidak dapat diuji karena dependency atau prasyarat belum tersedia.

Jangan mengubah status menjadi VERIFIED hanya karena source code terlihat benar.

---

# 3. STRICT SAFETY RULES

WAJIB mematuhi aturan berikut:

1. Jangan menghapus database, volume, container, image, maupun source code.
2. Jangan menjalankan `docker compose down -v`.
3. Jangan menjalankan `docker system prune`.
4. Jangan menggunakan `--remove-orphans`.
5. Jangan menghapus container POS yang sedang digunakan.
6. Jangan mengubah database production.
7. Jangan mengirim WhatsApp ke pelanggan selama audit.
8. Jangan mengubah konfigurasi environment tanpa persetujuan.
9. Jangan menampilkan secret, password, token, API key, atau HMAC secret.
10. Jangan membuat mock, dummy, atau simulated production data.
11. Jangan mengklaim test berhasil tanpa output aktual.
12. Jangan melakukan refactor besar.
13. Jangan mengganti versi dependency tanpa justifikasi.
14. Jangan melakukan pairing WhatsApp tanpa persetujuan operator.
15. Jangan menjalankan migration ulang apabila sudah tercatat berhasil.

Sebelum mengubah file:

- Buat backup.
- Catat perubahan.
- Gunakan perubahan sekecil mungkin.
- Jangan menimpa konfigurasi lokal pengguna.

Audit harus dimulai dalam mode READ-ONLY.

---

# 4. PHASE 1 — PROJECT STRUCTURE AUDIT

Periksa struktur proyek POS dan GOWA.

Periksa:

- Backend Rust.
- Frontend React/TypeScript.
- Database PostgreSQL.
- GOWA source.
- Dockerfile.
- Docker Compose.
- Environment configuration.
- SQL migrations.
- Integration service.
- Webhook handler.
- Outbox worker.
- Inbox worker.
- Notification logs.
- Recovery scheduler.

Identifikasi:

- File yang bertanggung jawab atas WhatsApp integration.
- Alur pengiriman pesan.
- Alur penerimaan webhook.
- Alur ACK dan delivery receipt.
- Alur retry.
- Alur idempotency.
- Alur multi-device.
- Alur multi-outlet.

Buat dependency map.

Jangan mengasumsikan nama file. Temukan dari source code aktual.

OUTPUT:

`GOWA_AUDIT_01_PROJECT_STRUCTURE.md`

---

# 5. PHASE 2 — DOCKER INFRASTRUCTURE AUDIT

Periksa:

```bash
docker ps -a
docker images
docker network ls
docker volume ls
```

Periksa container GOWA:

```bash
docker inspect pos-gowa-sandbox
```

Periksa health:

```bash
docker inspect pos-gowa-sandbox \
  --format 'Status={{.State.Status}} Health={{.State.Health.Status}}'
```

Periksa image:

```bash
docker inspect pos-gowa-sandbox \
  --format 'Image={{.Image}}'
```

Periksa network:

```bash
docker network inspect pos_gowa_internal
```

Pastikan:

- pos-backend terhubung.
- pos-gowa-sandbox terhubung.
- DNS Docker bekerja.
- Port internal 3000 dapat diakses.
- Tidak ada publikasi port GOWA yang tidak diperlukan.
- Container restart policy sesuai.
- Healthcheck valid.
- Environment injection sesuai.
- Volume dan persistent storage aman.

Jangan mengubah network sebelum ditemukan masalah nyata.

OUTPUT:

`GOWA_AUDIT_02_DOCKER_INFRASTRUCTURE.md`

---

# 6. PHASE 3 — SOURCE CODE AUDIT

Audit semua source code GOWA dan POS yang berkaitan dengan integrasi.

Periksa:

## GOWA

- HTTP handlers.
- Authentication middleware.
- Device manager.
- WhatsApp event handler.
- Receipt handler.
- Send message usecase.
- Idempotency implementation.
- Webhook forwarding.
- Message storage.
- Device registry.

## POS

- GOWA integration service.
- Outbox service.
- Inbox service.
- Webhook controller.
- HMAC validation.
- Notification worker.
- Retry worker.
- Recovery scheduler.
- Metrics endpoint.
- Multi-outlet authorization.

Periksa seluruh perubahan GOWA-001 sampai GOWA-019.

Buat tabel:

| ID | Finding | Source File | Implemented | Verified | Evidence |
|---|---|---|---|---|---|

Jangan menganggap semua temuan sudah selesai hanya berdasarkan commit sebelumnya.

---

# 7. PHASE 4 — GOWA-001 TO GOWA-019 SECURITY & RELIABILITY AUDIT

Audit satu per satu.

## GOWA-001 sampai GOWA-003 — Device and Outlet Mapping

Periksa:

- Device JID normalization.
- Unique database constraint.
- Multi-outlet mapping.
- Unknown device rejection.
- Tidak ada wildcard outlet.
- Tidak ada pemilihan outlet menggunakan LIMIT 1 yang ambigu.
- Tidak terjadi cross-outlet notification.

Expected:

Unknown device harus ditolak.

Device harus dipetakan ke outlet yang benar.

## GOWA-004 — Receipt Classification

Periksa:

- delivered.
- read.
- read-self.
- played.
- unknown.

Pastikan:

- Status tidak mengalami regresi.
- Timestamp konsisten.
- delivered_at.
- read_at.
- played_at.

## GOWA-005,006,012,017 — Durable Webhook Inbox

Periksa state:

```text
RECEIVED
PROCESSING
PROCESSED
RETRY
DEAD_LETTER
```

Periksa:

- Atomic persistence.
- Worker locking.
- Stale lock recovery.
- Retry policy.
- Dead-letter handling.
- Duplicate event protection.
- Worker concurrency.
- Metrics.

## GOWA-007,008,016,019 — Webhook Security

Periksa:

- X-Webhook-Signature-256.
- X-Hub-Signature-256.
- HMAC-SHA256.
- Timestamp validation.
- Replay protection.
- Event fingerprint.
- Request ID length validation.
- Maximum body size.
- ACK batch size.

Pastikan kedua signature diverifikasi sesuai kontrak integrasi.

Pastikan perbandingan signature menggunakan constant-time comparison.

Pastikan invalid signature ditolak.

Pastikan expired timestamp ditolak.

## GOWA-009,010,011,013 — Outbox and Notification Reliability

Periksa:

- results.status.
- results.message_id.
- Missing message ID handling.
- Atomic outbox persistence.
- notification_logs transaction.
- Stable event_id.
- Retry idempotency.
- Duplicate prevention.

Pastikan tidak ada pesan yang dianggap berhasil ketika message_id kosong.

## GOWA-014 — Empty MessageIDs Guard

Periksa:

```text
src/infrastructure/whatsapp/event_handler.go
```

Pastikan tidak terjadi panic ketika `MessageIDs` kosong.

## GOWA-015 — Idempotency Recipient Validation

Periksa:

```text
src/usecase/send_idempotency.go
```

Pastikan idempotency key yang sudah digunakan untuk penerima berbeda ditolak.

Periksa kondisi:

- Normal execution.
- Cache eviction.
- Process restart.
- Database lookup.
- Recipient JID normalization.

OUTPUT:

`GOWA_AUDIT_03_SECURITY_RELIABILITY.md`

---

# 8. PHASE 5 — DATABASE AUDIT

Periksa semua SQL migrations.

Khususnya:

```text
0005_gowa_review_remediation.sql
```

Verifikasi:

- Migration tercatat.
- Tidak ada migration duplikat.
- Index tersedia.
- Unique constraint benar.
- Foreign key benar.
- Nullability benar.
- Transaction safety.
- Inbox persistence.
- Outbox persistence.
- Notification log.
- Device mapping.
- Event fingerprint uniqueness.

Periksa query yang berpotensi:

- Race condition.
- Duplicate insert.
- Lost update.
- Cross-outlet data leakage.
- Deadlock.
- Stale processing lock.

Jangan menampilkan data pelanggan atau nomor WhatsApp secara terbuka dalam laporan.

Jangan menjalankan DELETE, TRUNCATE, DROP, atau destructive migration.

OUTPUT:

`GOWA_AUDIT_04_DATABASE.md`

---

# 9. PHASE 6 — GO UNIT TEST

Go tidak harus dipasang pada host Ubuntu.

Gunakan Docker builder.

Direktori:

```bash
cd /home/rama/Documents/GOWA/go-whatsapp-web-multidevice-main
```

Jalankan:

```bash
docker run --rm \
  -v "$PWD/src:/src" \
  -w /src \
  golang:1.27.5-alpine3.25 \
  sh -c 'apk add --no-cache gcc musl-dev && CGO_ENABLED=1 go test ./...'
```

Catat:

- Jumlah package.
- Jumlah package PASS.
- Jumlah package FAIL.
- Package tanpa test.
- Error compile.
- Error SQLite.
- Test duration.

Jangan menganggap package tanpa test sebagai PASS.

Jika test gagal:

1. Identifikasi penyebab.
2. Bedakan environmental failure dan source-code failure.
3. Jangan memperbaiki source secara otomatis.
4. Buat rekomendasi remediation.

Jika memungkinkan, jalankan test khusus untuk:

- Webhook signature.
- Replay protection.
- Device mapping.
- Multi-outlet.
- Receipt classification.
- Inbox processing.
- Outbox persistence.
- Idempotency.
- Empty MessageIDs.

OUTPUT:

`GOWA_AUDIT_05_GO_TEST.md`

---

# 10. PHASE 7 — POS BACKEND TEST

Temukan cara test yang benar berdasarkan project configuration.

Periksa:

- Rust compilation.
- Unit tests.
- Integration tests.
- SQLx compatibility.
- Database migrations.
- Webhook tests.
- Authentication tests.
- Retry worker tests.
- Outbox tests.
- Inbox tests.

Jangan menjalankan test yang berpotensi mengubah database aktif tanpa memahami konfigurasi test.

Pisahkan database test dan database aktif.

Catat semua hasil.

OUTPUT:

`GOWA_AUDIT_06_POS_BACKEND_TEST.md`

---

# 11. PHASE 8 — DOCKER NETWORK CONNECTIVITY

Pastikan kedua container berada dalam network:

```text
pos_gowa_internal
```

Periksa:

```bash
docker network inspect pos_gowa_internal \
  --format '{{range .Containers}}{{println .Name .IPv4Address}}{{end}}'
```

Uji HTTP menggunakan container sementara:

```bash
docker run --rm \
  --network pos_gowa_internal \
  curlimages/curl:latest \
  -i --max-time 10 \
  http://pos-gowa-sandbox:3000/health
```

Jika `/health` tidak tersedia:

- Identifikasi healthcheck aktual.
- Periksa route GOWA yang benar.
- Jangan menyimpulkan DNS gagal hanya karena HTTP 404.
- Pisahkan DNS resolution, TCP connectivity, dan HTTP response.

Uji:

1. DNS resolution.
2. TCP port 3000.
3. HTTP response.
4. Authentication.
5. API response.

Jangan install curl pada container POS.

OUTPUT:

`GOWA_AUDIT_07_NETWORK_CONNECTIVITY.md`

---

# 12. PHASE 9 — API CONTRACT AUDIT

Temukan seluruh API GOWA yang digunakan POS.

Periksa:

- HTTP method.
- Path.
- Request body.
- Response body.
- Authentication.
- Error response.
- Timeout.
- Retry behavior.
- Rate limit.
- Message ID handling.

Pastikan kontrak API pada POS sama dengan implementasi GOWA.

Jangan mengarang endpoint.

Jangan menguji endpoint pengiriman pesan dengan nomor pelanggan.

Gunakan endpoint read-only untuk audit.

OUTPUT:

`GOWA_AUDIT_08_API_CONTRACT.md`

---

# 13. PHASE 10 — WEBHOOK END-TO-END AUDIT

Periksa alur:

```text
GOWA
  |
  v
Webhook HTTP Request
  |
  v
POS Webhook Controller
  |
  v
Dual HMAC Verification
  |
  v
Timestamp Validation
  |
  v
Replay Protection
  |
  v
Durable Inbox
  |
  v
Inbox Worker
  |
  v
Receipt / Event Processing
  |
  v
Notification Status Update
```

Pastikan:

- Signature valid diterima.
- Signature invalid ditolak.
- Timestamp expired ditolak.
- Duplicate event tidak diproses ulang.
- Inbox tersimpan sebelum ACK sesuai kontrak.
- Worker memproses event.
- Retry bekerja.
- Dead-letter bekerja.
- Recovery bekerja.

Gunakan automated tests atau isolated test environment.

Jangan membuat request palsu ke endpoint produksi.

OUTPUT:

`GOWA_AUDIT_09_WEBHOOK_E2E.md`

---

# 14. PHASE 11 — MESSAGE OUTBOX AUDIT

Periksa alur:

```text
POS Order Event
      |
      v
Outbox Transaction
      |
      v
Notification Worker
      |
      v
GOWA Send API
      |
      v
GOWA Message ID
      |
      v
POS Notification Log
      |
      v
WhatsApp Receipt Webhook
      |
      v
Delivered / Read Status
```

Verifikasi:

- Atomic transaction.
- Outbox locking.
- Retry.
- Idempotency key.
- Stable event_id.
- Message ID persistence.
- No duplicate sending.
- Receipt status update.
- Error handling.

Jangan mengirim pesan ke pelanggan.

Jika diperlukan pengujian pengiriman aktual, tunggu persetujuan operator dan gunakan nomor WhatsApp test yang telah ditentukan.

OUTPUT:

`GOWA_AUDIT_10_OUTBOX.md`

---

# 15. PHASE 12 — WHATSAPP DEVICE AUDIT

Periksa:

- Device registry.
- Device store.
- Pairing workflow.
- QR generation.
- Session persistence.
- Auto-connect.
- Reconnect.
- Device disconnect.
- Multiple devices.
- Device JID mapping.

Saat ini log menunjukkan:

```text
discovered 0 device records in registry
discovered 0 device records in store
auto-connect skipped: no devices available
```

Jangan menganggap ini error server.

Identifikasi apakah WhatsApp device memang belum dipasangkan.

Jangan melakukan pairing tanpa persetujuan operator.

OUTPUT:

`GOWA_AUDIT_11_WHATSAPP_DEVICE.md`

---

# 16. PHASE 13 — OBSERVABILITY AND METRICS

Periksa endpoint:

```text
/api/v1/integrations/whatsapp/metrics
```

Verifikasi:

- Inbox received.
- Inbox processed.
- Inbox retry.
- Dead-letter count.
- Outbox pending.
- Outbox failed.
- Webhook signature failures.
- Replay attempts.
- Message delivery.
- Read receipts.
- Worker health.
- Processing latency.

Pastikan metrics tidak menampilkan:

- Secret.
- Authentication token.
- Full phone number.
- Personal message content.

Periksa log untuk:

- Error berulang.
- Panic.
- Stack trace.
- Sensitive data leakage.
- Retry storm.
- Database connection failures.

OUTPUT:

`GOWA_AUDIT_12_OBSERVABILITY.md`

---

# 17. PHASE 14 — FAILURE RECOVERY TEST

Lakukan pengujian hanya pada sandbox.

Periksa skenario:

1. GOWA restart.
2. POS backend restart.
3. PostgreSQL temporarily unavailable.
4. Webhook duplicate.
5. Invalid signature.
6. Expired timestamp.
7. Missing message ID.
8. Empty receipt MessageIDs.
9. Worker interruption.
10. Stale PROCESSING lock.
11. Network interruption.
12. WhatsApp device disconnect.

Pastikan:

- Tidak kehilangan data.
- Tidak ada duplicate notification.
- Retry berjalan.
- State konsisten.
- Recovery berjalan.
- Dead-letter dapat diidentifikasi.

Jangan menghentikan service POS yang aktif tanpa persetujuan.

OUTPUT:

`GOWA_AUDIT_13_RECOVERY.md`

---

# 18. PHASE 15 — SECURITY AUDIT

Audit:

- Basic authentication.
- HMAC authentication.
- Secret management.
- File permission `.env.gowa`.
- Docker network isolation.
- Unpublished internal ports.
- Request body limit.
- Input validation.
- SQL injection exposure.
- Replay attacks.
- Duplicate events.
- IDOR.
- Multi-outlet authorization.
- Sensitive logging.
- Container privilege.
- Image security.

Periksa permission:

```bash
stat -c '%a %n' /home/rama/Documents/POS/.env.gowa
```

Expected:

```text
600
```

Jangan mencetak isi `.env.gowa`.

Jangan mengirim secret ke laporan.

OUTPUT:

`GOWA_AUDIT_14_SECURITY.md`

---

# 19. PHASE 16 — PRODUCTION READINESS

Evaluasi semua komponen.

Gunakan kategori:

| Category | Weight |
|---|---:|
| Architecture | 10 |
| Docker Infrastructure | 10 |
| Database Integrity | 10 |
| API Contract | 10 |
| Webhook Security | 15 |
| Outbox Reliability | 15 |
| Unit and Integration Tests | 10 |
| WhatsApp Device Reliability | 5 |
| Observability | 5 |
| Recovery and Resilience | 10 |
| TOTAL | 100 |

Penilaian harus berdasarkan bukti.

Jangan memberikan nilai tinggi jika pengujian belum dilakukan.

## Readiness classification

```text
90–100 : PRODUCTION READY
80–89  : READY WITH CONDITIONS
60–79  : PARTIALLY READY
40–59  : NOT READY
0–39   : CRITICAL / NOT READY
```

Critical security failures otomatis membuat status:

```text
NOT PRODUCTION READY
```

Walaupun skor keseluruhan tinggi.

OUTPUT:

`GOWA_AUDIT_15_PRODUCTION_READINESS.md`

---

# 20. FINAL AUDIT REPORT

Buat laporan utama:

`/home/rama/Documents/POS/07_DOCUMENTATION/GOWA_FULL_AUDIT_REPORT.md`

Laporan wajib memuat:

## A. Executive Summary

- Project overview.
- Audit scope.
- Overall readiness.
- Score.
- Critical findings.
- Major findings.
- Recommendations.

## B. Verification Matrix

| ID | Component | Implemented | Tested | Result | Evidence |
|---|---|---|---|---|---|

## C. Test Summary

| Test | Total | Passed | Failed | Blocked | Not Tested |
|---|---:|---:|---:|---:|---:|

## D. Security Findings

Gunakan severity:

```text
CRITICAL
HIGH
MEDIUM
LOW
INFORMATIONAL
```

## E. Data Integrity

- Database.
- Inbox.
- Outbox.
- Notification logs.
- Device mapping.
- Idempotency.

## F. Infrastructure

- Container.
- Image.
- Network.
- Healthcheck.
- Persistent storage.
- Environment.

## G. Remaining Risks

Jelaskan semua risiko yang belum ditangani.

## H. Remediation Plan

Urutkan berdasarkan prioritas:

```text
P0 — Critical
P1 — High
P2 — Medium
P3 — Low
```

## I. Final Decision

Pilih satu:

```text
APPROVED FOR PRODUCTION
APPROVED WITH CONDITIONS
SANDBOX ONLY
NOT APPROVED
```

Jangan memilih APPROVED FOR PRODUCTION apabila:

- Unit test belum lengkap.
- Webhook belum terverifikasi.
- Database migration belum diverifikasi.
- Multi-outlet isolation belum diuji.
- Idempotency belum diuji.
- WhatsApp device belum terverifikasi.
- E2E belum berhasil.

---

# 21. EXECUTION ORDER

Jalankan audit dengan urutan:

```text
01. Project Structure
02. Docker Infrastructure
03. Source Code
04. Security & Reliability
05. Database
06. Go Unit Test
07. POS Backend Test
08. Network Connectivity
09. API Contract
10. Webhook E2E
11. Outbox
12. WhatsApp Device
13. Observability
14. Failure Recovery
15. Security
16. Production Readiness
17. Final Report
```

Jangan melewati tahap jika dependency-nya belum tersedia.

---

# 22. IMPORTANT EXECUTION INSTRUCTIONS FOR ANTIGRAVITY

Bekerjalah sebagai:

- Senior Go Engineer.
- Senior Rust Backend Engineer.
- Database Reliability Engineer.
- Docker Infrastructure Engineer.
- Application Security Engineer.
- QA Automation Engineer.
- Production Readiness Auditor.

Prioritas:

1. Evidence over assumptions.
2. Read-only before write.
3. Preserve existing functionality.
4. Preserve existing business logic.
5. Preserve existing Docker services.
6. Preserve database records.
7. No mock production data.
8. No destructive operations.
9. No secret exposure.
10. No production activation without approval.

Jika menemukan masalah:

- Catat lokasi file.
- Catat line number.
- Jelaskan root cause.
- Berikan bukti.
- Jelaskan dampak.
- Berikan rekomendasi.
- Jangan langsung melakukan perubahan tanpa persetujuan.

Jika pengujian membutuhkan WhatsApp pairing, nomor test, atau persetujuan operator, tandai BLOCKED dan lanjutkan audit komponen lain.

**FINAL REQUIREMENT:**

Jangan hanya membuat laporan yang menyatakan sistem berhasil.

Buktikan setiap klaim dengan output pemeriksaan aktual.

Tujuan akhir adalah mengetahui secara objektif apakah integrasi POS ↔ GOWA benar-benar aman, stabil, konsisten, dan siap digunakan.