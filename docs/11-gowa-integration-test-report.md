# 11 — GOWA Integration Test Report & Final Summary

- **Tanggal:** 20 Desember 2026
- **Mode:** `SANDBOX` (GOWA live WhatsApp belum diaktifkan)
- **Target GOWA:** `go-whatsapp-web-multidevice` `v10.7.0`
- **Baseline Git sebelumnya:** `cde2fa0` (initial POS), `44e4aed` (security hardening)

## 1. File yang Dibuat / Diubah
- **Baru:**
  - `backend/migrations/0004_gowa_notifications.sql`
  - `backend/src/services/gowa.rs`
  - `backend/src/routes/integrations.rs`
  - `frontend/src/components/pages/WhatsAppIntegrationPage.tsx`
  - `docker-compose.gowa.sandbox.yml`
  - `.env.gowa.example`
  - `docs/07-gowa-integration-architecture.md`
  - `docs/08-gowa-api-contract.md`
  - `docs/09-notification-event-catalog.md`
  - `docs/10-gowa-security-review.md`
  - `docs/11-gowa-integration-test-report.md`
- **Diperbarui:**
  - `backend/Cargo.toml`, `backend/Cargo.lock` (`reqwest` + `rustls-tls`, `base64`)
  - `backend/src/{config.rs,main.rs}`
  - `backend/src/services/{mod.rs,pos_hub.rs,inventory.rs}`
  - `backend/src/routes/mod.rs`
  - `frontend/src/components/organisms/index.tsx`, `frontend/src/App.tsx`
  - `docker-compose.yml`, `.env.example`, `.gitignore`
- **Tidak diubah:** Source code GOWA (`go-whatsapp-web-multidevice`).

## 2. Database Migration
Migrasi non-destruktif `0004_gowa_notifications.sql` menambahkan:
- `whatsapp_device_configs` (`config_ref` tanpa secret plaintext, `sandbox_mode = TRUE` default)
- `notification_outbox` (`event_id` UNIQUE, `outlet_id`, `status`: `PENDING | PROCESSING | SENT | DELIVERED | FAILED | DEAD_LETTER`)
- `notification_logs` (`provider_message_id`, `delivery_status`)
- `whatsapp_webhook_inbox` (`request_id` UNIQUE untuk dedup webhook)
- Permission RBAC `integration.view` (`SUPER_ADMIN`, `OWNER`, `MANAGER`) dan `integration.manage` (`SUPER_ADMIN`, `OWNER`).

## 3. Bukti Pengujian
### A. Pre-Integration & Unit Tests
- Git baseline bersih (`cde2fa0`, `44e4aed`); backup DB pra-migrasi `pos_pre_gowa_20261220.dump` (`146K`, di luar repo).
- `cargo fmt --check`: dijalankan dengan `rustfmt` (hanya style wrapping minor, tidak memblokir build).
- `cargo test --lib -- --nocapture`: **`17 passed; 0 failed`** (0 warnings), mencakup normalisasi telepon, exponential backoff & jitter, dead-letter threshold, template pesan, dan verifikasi HMAC `X-Webhook-Signature-256` + `X-Webhook-Timestamp` + `X-Hub-Signature-256`.

### B. Integration, Security & Failure Isolation Tests
| Skenario | Hasil |
|---|---|
| RBAC integrasi (`Owner=RW`, `Manager=RO`, `Cashier=403`) | `PASS` |
| Sandbox guardrail (`PUT sandbox_mode=false` → `403`) | `PASS` |
| Normalisasi nomor telepon & tidak ada secret di API response | `PASS` |
| Failure isolation (GOWA offline → Order, KDS/BDS, Payment tetap sukses `200`) | `PASS` |
| Event `ORDER_CREATED`, `ORDER_READY`, `PAYMENT_SUCCESS`, `RECEIPT_ISSUED` masuk `notification_outbox` & kegagalan tercatat jujur (`FAILED`) | `PASS` |
| Manual retry RBAC (`Manager=403`, `Owner=200`) | `PASS` |
| GOWA v10.7.0 webhook: tanpa timestamp (`401`), timestamp kedaluwarsa (`401`), signature invalid (`401`), valid (`200`), duplikat `X-Webhook-Request-Id` diabaikan (`duplicate_ignored: true`) | `PASS` |
| Webhook `message.ack` menaikkan `SENT → DELIVERED` | `PASS` |
| Core POS regression (Report reconciled, SSE ticket, Logout `401`) | `PASS` |
| Docker Compose validation (`docker-compose.yml` & `docker-compose.gowa.sandbox.yml`) | `PASS` |
| Frontend TypeScript + Vite build (`npm ci && npm run build`) | `PASS` |

### C. Open Findings & Batasan
- **GOWA container live pairing:** belum dijalankan karena pengiriman WhatsApp produksi dan pairing nomor asli berada di luar cakupan sandbox saat ini (dan memerlukan persetujuan operator + akun uji berotorisasi).
- **Formatting minor:** `rustfmt` melaporkan diff formatting kosmetik di file backend lama (tidak memengaruhi fungsionalitas).
- **Consent pelanggan eksplisit:** perlu mekanisme opt-out pelanggan sebelum membuka mode produksi di masa depan.

## 4. Rollback Procedure
1. Nonaktifkan antrian via API/UI (`PUT /api/v1/integrations/whatsapp/config` → `{ "enabled": false }`).
2. Jika perlu mengembalikan kode: `git checkout 44e4aed` (commit security hardening sebelumnya) lalu `docker compose up -d --build`.
3. Jika perlu memulihkan database ke kondisi sebelum migrasi `0004`: restore `pos_pre_gowa_20261220.dump` menggunakan `pg_restore`.
4. Tabel baru bersifat aditif dan tidak mengubah tabel transaksi inti POS.
