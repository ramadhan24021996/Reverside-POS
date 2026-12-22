# GOWA Audit 01 — Project Structure & Dependency Map

**Tanggal Audit:** 2026-12-20  
**Mode:** READ-ONLY  
**POS Path:** `/home/rama/Documents/POS`  
**GOWA Path:** `/home/rama/Documents/GOWA/go-whatsapp-web-multidevice-main`  
**Git HEAD POS:** `c95c674` (dengan modifikasi lokal pengguna pada `docker-compose.yml` dan `docker-compose.gowa.sandbox.yml` — tidak disentuh selama audit)

## 1. Status Klasifikasi Ringkas

| Komponen | Status | Keterangan |
|---|---|---|
| Struktur Backend Rust (Axum + SQLx) | **IMPLEMENTED** | Terpisah jelas: `services/gowa.rs`, `routes/integrations.rs`, `config.rs`, `migrations/0004` & `0005` |
| Struktur Frontend React/TS (Atomic Design) | **IMPLEMENTED** | `WhatsAppIntegrationPage.tsx` memakai `atoms` dan `molecules` serta permission `integration.view`/`integration.manage` |
| Struktur Database PostgreSQL | **IMPLEMENTED** | 4 tabel integrasi (`whatsapp_device_configs`, `notification_outbox`, `notification_logs`, `whatsapp_webhook_inbox`) |
| Struktur GOWA v10.7.0 | **IMPLEMENTED** | Repository Go terpisah dengan SQLite terisolasi (`whatsapp.db`, `chatstorage.db`) |
| File Compose & Environment | **PARTIALLY VERIFIED** | `.env.gowa` (`600`) ada; **tidak ada file `.env` POS** sehingga env GOWA di `pos-backend` bergantung pada injeksi shell saat `docker compose up` |

## 2. File Aktual Integrasi WhatsApp

### A. POS Backend (`/home/rama/Documents/POS/backend`)
- `src/services/gowa.rs` (1302 baris): `GowaClient`, `IntegrationMetrics`, normalisasi phone/JID, validasi request ID, `compute_event_fingerprint`, `ReceiptType`, exponential backoff + equal jitter, `verify_gowa_timestamp` (overflow-safe `abs_diff`), `verify_gowa_timestamp_signature`, `verify_gowa_body_signature`, `parse_gowa_send_response`, `render_message_template`, `enqueue_notification_tx`, `recover_stale_processing_locks`, `persist_sent_atomic`, `process_due_notifications`, `process_due_webhook_inbox`, `apply_inbox_event_tx`, `mark_delivery_skipped`, `mark_delivery_failed`, `run_notification_worker`.
- `src/routes/integrations.rs` (673 baris): Router `/api/v1/integrations/whatsapp/{status,metrics,config,test,notifications,notifications/:id/retry,webhook}`, `DefaultBodyLimit::max(256 * 1024)` khusus route webhook.
- `src/routes/mod.rs`: Mounting `integrations::router()`, `/health`, `/ready`.
- `src/main.rs`: Spawn `run_outbox_dispatcher` dan `run_notification_worker` (bila `NOTIFICATION_WORKER_ENABLED=true`), sinyal shutdown `ctrl_c()`.
- `src/config.rs`: Parsing `GOWA_*` & `NOTIFICATION_*` env; `Config::validate()` memvalidasi secret POS namun **belum** memvalidasi `GOWA_WEBHOOK_SECRET`/`GOWA_BASIC_AUTH` di production.
- `src/auth.rs`: `AuthUser` dengan `outlet_id` dari DB `users` + RBAC permission.
- `src/services/pos_hub.rs`: Enqueue transaksional `ORDER_CREATED` (L178), `ORDER_READY` (L362), `PAYMENT_SUCCESS` (L619), `RECEIPT_ISSUED` (L636).
- `src/services/inventory.rs`: Enqueue transaksional `LOW_STOCK` (L128).
- `migrations/0004_gowa_notifications.sql`: Pembuatan tabel integrasi & permission RBAC (`integration.view`, `integration.manage`).
- `migrations/0005_gowa_review_remediation.sql`: `device_jid`, unique indexes, kolom durable inbox & `event_fingerprint`, metadata receipt (`delivered_at`, `read_at`, `played_at`).
- `Dockerfile`: Multi-stage `rust:bookworm` & `debian:bookworm-slim` pinned SHA-256, non-root `USER appuser` (UID 999).

### B. POS Frontend (`/home/rama/Documents/POS/frontend`)
- `src/components/pages/WhatsAppIntegrationPage.tsx` (315 baris): Halaman integrasi memakai `Badge`, `Button`, `Card`, `Checkbox`, `Spinner`, `TextInput` (`../atoms`) dan `FormField`, `MetricCard`, `NotificationBanner` (`../molecules`).
- `src/App.tsx` (L22, L43, L94): Route state `whatsapp`.
- `src/components/organisms/index.tsx` (L52, L115): Sidebar item `WhatsApp Gateway` dibatasi `perm: 'integration.view'`.

### C. Docker & Environment (`/home/rama/Documents/POS`)
- `docker-compose.yml`: Service `postgres`, `backend` (terhubung `pos_internal`, `pos_edge`, `pos_gowa_internal` external), `frontend`.
- `docker-compose.gowa.sandbox.yml`: Service `gowa_sandbox` (`pos-gowa-sandbox`), tanpa host port, volume `gowa_sandbox_storages` & `gowa_sandbox_statics`, network `pos_gowa_internal` (external) & `gowa_egress`.
- `.env.gowa` (mode `600`, masuk `.gitignore`): Berisi 3 key saja (`GOWA_BASIC_AUTH`, `GOWA_SRC_DIR`, `GOWA_WEBHOOK_SECRET`).
- `.env.example`, `.env.gowa.example`.
- File lokal pengguna (tidak dimodifikasi): `docker-compose.gowa.sandbox.yml.backup`, `docker-compose.yml.backup-gowa`, `docs/revew.md`, `docs/GOWA_FULL_AUDIT_PROMPT.md`, `go-whatsapp-web-multidevice-main.zip`.

### D. GOWA v10.7.0 (`/home/rama/Documents/GOWA/go-whatsapp-web-multidevice-main`)
- `docker/golang.Dockerfile`: Multi-stage `golang:1.27.5-alpine3.25` & `alpine:3.25.0` pinned SHA-256; user `gowauser` (UID `20001`, GID `20000`).
- `docker/entrypoint.sh`: Memperbaiki ownership volume sebagai root, lalu `exec su-exec gowauser /app/whatsapp "$@"`.
- `src/cmd/rest.go`: Mount `/health` (L232), `newBasicAuthMiddleware` (L416), `APP_STATICS_REQUIRE_AUTH` (L218–220), `BrowserOriginGuard` (L285), `IdempotencyKey` (L286).
- `src/ui/rest/device.go`: Route `/devices`, `/devices/:device_id/status`, `/devices/:device_id/login`, `/reconnect`, `/logout`, dll.
- `src/ui/rest/send.go`: Route `POST /send/message` (`SendText`).
- `src/domains/send/send.go` & `text.go`: `MessageRequest` & `GenericResponse` (`message_id`, `status`).
- `src/usecase/send_idempotency.go`: Cache idempotency 24 jam + lookup DB + **patch `GOWA-014` pada L150**.
- `src/infrastructure/whatsapp/event_handler.go`: Router event whatsmeow + **patch `GOWA-015` pada L392–396**.
- `src/infrastructure/whatsapp/event_receipt.go`: Pembentukan payload `message.ack` (`device_jid`, `payload.ids`, `payload.receipt_type`).
- `src/infrastructure/whatsapp/event_device.go`: Pembentukan payload `device.*` (`device_id`, opsional `device_jid`).
- `src/infrastructure/whatsapp/webhook.go`: Pengiriman HTTP POST dengan dual HMAC (`X-Webhook-Signature-256` & `X-Hub-Signature-256`), `X-Webhook-Timestamp`, `X-Webhook-Request-Id` stabil lintas retry, `X-Webhook-Attempt`, retry equal-jitter.

## 3. Alur End-to-End & Dependency Map

```mermaid
flowchart LR
    UI["WhatsAppIntegrationPage.tsx"] --> API["integrations.rs (/api/v1/integrations/whatsapp/*)"]
    ORD["pos_hub.rs / inventory.rs"] -->|"enqueue_notification_tx (same PG tx)"| OBX[("notification_outbox")]
    OBX --> W["run_notification_worker (gowa.rs)"]
    W -->|"POST /send/message + Basic Auth + X-Device-Id + Idempotency-Key"| GOWA["pos-gowa-sandbox:3000"]
    W -->|"persist_sent_atomic"| LOG[("notification_logs")]
    GOWA -->|"SQLite (isolated)"| GSQL[("whatsapp.db / chatstorage.db")]
    GOWA -->|"POST /api/v1/integrations/whatsapp/webhook (Dual HMAC + ts + req_id)"| WH["receive_gowa_webhook"]
    WH -->|"deterministic device_jid -> outlet_id"| DC[("whatsapp_device_configs")]
    WH -->|"durable INSERT ON CONFLICT DO NOTHING"| INB[("whatsapp_webhook_inbox")]
    INB -->|"run_notification_worker"| ACK["apply_inbox_event_tx (outlet_id + device_id scoped)"]
    ACK --> LOG
    ACK --> OBX
```

## 4. Pemetaan Alur Kunci

1. **Pengiriman Pesan:** `pos_hub.rs`/`inventory.rs` → `enqueue_notification_tx` (dalam transaksi bisnis) → `notification_outbox` (`PENDING`) → `process_due_notifications` (`FOR UPDATE OF n SKIP LOCKED`) → `GowaClient::send_text` → validasi `results.message_id` → `persist_sent_atomic` (`SENT` + `notification_logs`).
2. **Penerimaan Webhook:** `webhook.go` → `receive_gowa_webhook` (limit 256 KB, timestamp check, dual HMAC, validasi `request_id`, batas `ids <= 100`, lookup `device_jid` unik) → `INSERT whatsapp_webhook_inbox` (`RECEIVED`) → ACK HTTP 200.
3. **ACK & Delivery Receipt:** `process_due_webhook_inbox` (`FOR UPDATE SKIP LOCKED`) → `apply_inbox_event_tx` → klasifikasi `ReceiptType` (`delivered`/`read`/`read-self`/`played`/`unknown`) → update monotonik pada `notification_logs` dan `notification_outbox` terbatas `outlet_id + device_id`.
4. **Retry & Dead-Letter:** Outbox (`PENDING`/`FAILED` → `PROCESSING` → `FAILED` backoff 1–60s equal jitter → `DEAD_LETTER` pada `max_attempts`) dan Inbox (`RECEIVED`/`RETRY` → `PROCESSING` → `RETRY` → `DEAD_LETTER`), ditambah `recover_stale_processing_locks` setiap 30 detik (threshold 2 menit).
5. **Idempotency:** POS memakai `event_id` UNIQUE di `notification_outbox` dan mengirimnya sebagai `Idempotency-Key` ke GOWA. GOWA menurunkan `3EB0 + 18 hex` dari SHA-256 `(account, key)` dan menolak reuse untuk penerima berbeda (L133 cache & L150 DB). Webhook inbox memakai UNIQUE `request_id` dan partial UNIQUE `event_fingerprint`.
6. **Multi-Device & Multi-Outlet:** `whatsapp_device_configs` memiliki UNIQUE `outlet_id`, UNIQUE `device_id`, dan partial UNIQUE `device_jid`. Setiap query baca/tulis POS dibatasi `auth.outlet_id` atau hasil resolusi deterministik `device_jid`.
