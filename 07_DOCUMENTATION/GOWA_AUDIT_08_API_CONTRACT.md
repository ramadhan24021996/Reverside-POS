# GOWA Audit 08 — API Contract Audit

**Tanggal Audit:** 2026-12-20  
**Target GOWA:** `go-whatsapp-web-multidevice` v10.7.0  
**Mode:** Read-only & verifikasi source code (tidak mengirim pesan ke pelanggan)

## 1. Perbandingan Endpoint yang Dipanggil POS vs Implementasi GOWA

| Aksi POS (`gowa.rs`) | Request POS | Route & Handler GOWA Aktual | Auth | Kesesuaian Kontrak |
|---|---|---|---|---|
| `health()` (L387) | `GET /health` | `cmd/rest.go:232` → `200 "OK"` / `503 "Service Unavailable"` | Public (internal only) | **VERIFIED (Match)** |
| `device_status(id)` (L401) | `GET /devices/{device_id}/status` + `Authorization: Basic` + `X-Device-Id` | `ui/rest/device.go:34` → `rest.Status` → `{status, code, message, results}` / `404 NOT_FOUND` | Basic Auth | **VERIFIED (Match)** (404 saat slot belum terdaftar) |
| `send_text(...)` (L435) | `POST /send/message` + `Authorization: Basic` + `X-Device-Id` + `Idempotency-Key` + JSON `{phone, message}` | `ui/rest/send.go:16` → `MessageRequest{phone, message}` → `GenericResponse{message_id, status}` | Basic Auth | **IMPLEMENTED (Match di source)** — live send **BLOCKED** (device belum paired) |

## 2. Kontrak Inbound Webhook (GOWA → POS)

| Aspek | GOWA `webhook.go` / `event_*.go` | POS `integrations.rs` / `gowa.rs` | Status |
|---|---|---|---|
| Endpoint | `WHATSAPP_WEBHOOK` = `http://pos-backend:8080/api/v1/integrations/whatsapp/webhook` | `POST /api/v1/integrations/whatsapp/webhook` | **Match** |
| `X-Webhook-Timestamp` | Unix seconds, diperbarui tiap retry (`webhook.go:153`) | Wajib, `abs_diff <= tolerance` (300s), overflow-safe | **Match** |
| `X-Webhook-Signature-256` | `sha256=HMAC_SHA256("<ts>.<body>", secret)` (`webhook.go:154-159`) | Wajib, constant-time verify | **Match** |
| `X-Hub-Signature-256` | `sha256=HMAC_SHA256("<body>", secret)` (`webhook.go:86, 95`) | Wajib, constant-time verify | **Match** |
| `X-Webhook-Request-Id` | UUID v4, dibuat **sekali** di luar retry loop (`webhook.go:98`) | Wajib, printable ASCII, max 120 char, UNIQUE DB | **Match** |
| `X-Webhook-Attempt` | 1-based counter (`webhook.go:112`) | Opsional (tidak bergantung) | **Match** |
| Payload `message.ack` | `device_jid`, `event`, `timestamp`, `payload.{ids, receipt_type}` (`event_receipt.go:39-87`) | Wajib `device_jid`, `ids <= 100`, `ReceiptType::parse` | **Match** |
| Payload `device.*` | `device_id`, `device_jid` **hanya jika tidak kosong** (`event_device.go:158-167`) | Wajib `device_jid` (menolak HTTP `400` jika kosong) | **GAP (MEDIUM)** — event disconnect/unpaired tanpa `device_jid` ditolak |

## 3. Timeout, Retry, Error Mapping & Rate Limit

- **Timeout:** POS `GOWA_TIMEOUT_SECS=10` (min clamp 2s); GOWA `WHATSAPP_WEBHOOK_TIMEOUT=10s`. Konsisten.
- **Retry:** POS `GOWA_MAX_ATTEMPTS=5` (backoff 1–60s equal jitter); GOWA `WHATSAPP_WEBHOOK_MAX_ATTEMPTS=5` (backoff 1–60s equal jitter).
- **Error mapping POS (`gowa.rs:469-476`):** `401/403/400/422` non-retryable (`DEAD_LETTER`), `429/5xx/timeout/network` retryable.
- **Missing `results.message_id`:** `MISSING_MESSAGE_ID` non-retryable (`DEAD_LETTER`) — tidak pernah dianggap `SENT`.
- **Rate limit / pacing GOWA:** `WHATSAPP_SEND_PACING_ENABLED=true` (`20,40,80` daily, `5,10,20` new chat).
- **Catatan minor kontrak:** `device_id` sebaiknya divalidasi dengan regex `^[A-Za-z0-9._-]{1,80}$` sebelum dibentuk menjadi path URL `/devices/{device_id}/status`.
