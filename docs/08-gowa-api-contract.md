# 08 — GOWA v10.7.0 API & Webhook Contract

Seluruh kontrak diverifikasi langsung dari arsip source `go-whatsapp-web-multidevice` `v10.7.0` (`docs/openapi.yaml`, `src/ui/rest/*.go`, `src/domains/send/*.go`, `src/infrastructure/whatsapp/webhook.go`).

## 1. Outbound REST API (POS Worker → GOWA)
| Operasi | Method & Path GOWA | Header Wajib | Payload / Catatan |
|---|---|---|---|
| Health probe | `GET /health` | — | `200 OK` bila sehat, `503` bila tidak siap |
| Device status | `GET /devices/:device_id/status` | `Authorization: Basic ...`, `X-Device-Id` | Status koneksi & pairing device |
| Kirim pesan teks | `POST /send/message` | `Authorization: Basic ...`, `X-Device-Id`, `Idempotency-Key` | `{ "phone": "628...", "message": "..." }` |

Response sukses `POST /send/message`:
```json
{
  "status": 200,
  "code": "SUCCESS",
  "message": "...",
  "results": {
    "message_id": "...",
    "status": "..."
  }
}
```

## 2. Inbound Webhook (GOWA → POS)
Endpoint POS: `POST /api/v1/integrations/whatsapp/webhook`

### Header Keamanan Aktual GOWA `v10.7.0`
Diverifikasi dari `src/infrastructure/whatsapp/webhook.go`:
- `X-Webhook-Timestamp`: Unix epoch detik (wajib diverifikasi selisih ≤ `GOWA_WEBHOOK_TOLERANCE_SECS`, default `300s`).
- `X-Webhook-Signature-256`: `sha256=<HMAC-SHA256-hex("<timestamp>.<raw_body>", secret)>`.
- `X-Hub-Signature-256`: `sha256=<HMAC-SHA256-hex("<raw_body>", secret)>` (diverifikasi bila disertakan).
- `X-Webhook-Request-Id`: UUID konstan di seluruh retry (digunakan untuk deduplikasi idempotent pada `whatsapp_webhook_inbox`).
- `X-Webhook-Attempt`: nomor percobaan delivery (`1..N`).

### Retry Policy GOWA
- Exponential backoff + equal jitter (`1s → 2s → 4s → 8s ...` cap `60s`), default `5` percobaan, timeout `10s`, total budget `65s`.

## 3. POS Integration API Endpoints
| Endpoint | Permission | Fungsi |
|---|---|---|
| `GET /api/v1/integrations/whatsapp/status` | `integration.view` | Status koneksi GOWA, device, dan statistik outbox outlet |
| `GET /api/v1/integrations/whatsapp/config` | `integration.view` | Konfigurasi outlet (`config_ref`, tanpa secret) |
| `PUT /api/v1/integrations/whatsapp/config` | `integration.manage` | Update device ID, toggle event, whitelist uji (sandbox terkunci `true`) |
| `POST /api/v1/integrations/whatsapp/test` | `integration.manage` | Probe `/health` & enqueue pesan uji sandbox |
| `GET /api/v1/integrations/whatsapp/notifications` | `integration.view` | Riwayat notifikasi outlet (`limit`/`offset` + `X-Total-Count`) |
| `POST /api/v1/integrations/whatsapp/notifications/:id/retry` | `integration.manage` | Retry manual event `FAILED`/`DEAD_LETTER` outlet |
| `POST /api/v1/integrations/whatsapp/webhook` | HMAC + Timestamp | Penerima webhook GOWA dengan dedup `X-Webhook-Request-Id` |
