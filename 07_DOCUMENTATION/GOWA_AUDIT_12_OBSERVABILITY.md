# GOWA Audit 12 — Observability and Metrics Audit

**Tanggal Audit:** 2026-12-20  
**Mode:** READ-ONLY

## 1. Evaluasi Endpoint `/api/v1/integrations/whatsapp/metrics`

- **Auth & RBAC:** Uji live tanpa sesi mengembalikan **HTTP `401`**. Source `integrations.rs:251` mewajibkan `integration.view` (`SUPER_ADMIN`, `OWNER`, `MANAGER`).
- **Response aktual berdasarkan `integrations.rs:250-280` & `gowa.rs:32-52`:**

| Metrik yang Diminta Audit | Tersedia? | Lokasi / Sumber |
|---|---|---|
| Inbox received | **YES** (in-memory) | `runtime.webhook_received` |
| Inbox processed | **YES** (DB, per-outlet) | `inbox.PROCESSED` |
| Inbox retry | **YES** (DB, per-outlet) | `inbox.RETRY` |
| Dead-letter count (inbox & outbox) | **YES** (DB, per-outlet) | `inbox.DEAD_LETTER`, `outbox.DEAD_LETTER` |
| Outbox pending / failed | **YES** (DB, per-outlet) | `outbox.PENDING`, `outbox.FAILED` |
| Webhook signature failures / rejected | **YES** (agregat in-memory) | `runtime.webhook_rejected` (tidak dipisah per alasan: invalid sig vs expired ts vs unknown device) |
| Replay attempts / duplicates | **YES** (in-memory) | `runtime.webhook_duplicate` |
| Message delivery & read receipts | **PARTIAL** | Tersedia di `outbox.DELIVERED` dan tabel `notification_outbox.{delivered_at,read_at,played_at}`, **belum** dihitung terpisah pada `/metrics` |
| Worker health | **PARTIAL** | Ada `worker_enabled` di `/status` & `runtime.worker_recovery_count`, **belum** ada `last_worker_tick_at` heartbeat |
| Processing latency | **PARTIAL** | Ada `runtime.last_gowa_latency_ms` (hanya nilai terakhir, bukan histogram/p95) |

- **Kebocoran data di `/metrics`:** **AMAN** — tidak mengembalikan secret, token, nomor telepon, maupun isi pesan.
- **Catatan multi-tenant:** `runtime.*` bersifat global per-proses (bukan PII, namun counter `webhook_rejected`/`webhook_received` belum dipisah per outlet).
- **Reset counter:** `IntegrationMetrics` memakai `AtomicU64` in-memory sehingga reset saat `pos-backend` restart (counter DB `outbox`/`inbox` tetap persisten).

## 2. Pemeriksaan Log Container

- **`pos-backend`:** 0 panic, 0 stack trace, 0 error DB, 0 retry storm. Log webhook/ACK terstruktur (`request_id`, `outlet_id`, `device_id`, `provider_message_id`, `receipt_type`).
- **`pos-gowa-sandbox`:** 0 retry storm, 0 crash. Terdapat 2 log `Panic recovered in middleware: device not found` (`05:41:29Z`, `05:45:14Z`) yang merupakan mekanisme normal Fiber recovery saat `/devices/pos-sandbox-1/status` diminta sebelum device terdaftar.
- **Pemindaian kebocoran secret (`grep` pola `GOWA_BASIC_AUTH`, `WHATSAPP_WEBHOOK_SECRET`, `Basic <b64>`):** **`0` temuan** pada `pos-backend` maupun `pos-gowa-sandbox`.
