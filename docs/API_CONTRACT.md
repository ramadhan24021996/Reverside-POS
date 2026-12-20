# API_CONTRACT.md — Kontrak Integrasi POS ↔ GOWA `v10.7.0`

## 1. POS → GOWA (Outbound)
- Base URL internal: `http://pos-gowa-sandbox:3000` (via `pos_gowa_internal`)
- Autentikasi: `Authorization: Basic <base64(user:pass)>`
- Header wajib per-send: `X-Device-Id: <device_id>`, `Idempotency-Key: <event_id>` (stabil pada seluruh retry)
- Endpoint:
  - `GET /health` → `200 OK`
  - `GET /devices/:device_id/status` → status koneksi device
  - `POST /send/message` → `{ "phone": "628...", "message": "..." }`
- **Validasi response POS:**
  - HTTP wajib `2xx` dan JSON valid.
  - Field teks `results.status` **tidak** digunakan sebagai enum.
  - `results.message_id` wajib string non-kosong; bila kosong → error `MISSING_MESSAGE_ID` (tidak ditandai `SENT`).

## 2. GOWA → POS (Inbound Webhook)
- Endpoint POS: `POST http://pos-backend:8080/api/v1/integrations/whatsapp/webhook`
- Batas body maksimum: `256 KB` (`413 Payload Too Large`)
- **Header wajib:**
  - `X-Webhook-Timestamp`: Unix epoch detik (> 0, overflow-safe `abs_diff`, toleransi default `300s`)
  - `X-Webhook-Signature-256`: `sha256=<HMAC-SHA256-hex("<timestamp>.<raw_body>", secret)>`
  - `X-Hub-Signature-256`: `sha256=<HMAC-SHA256-hex("<raw_body>", secret)>`
  - `X-Webhook-Request-Id`: `1..=120` karakter printable ASCII tanpa spasi
- **Payload `message.ack`:**
  ```json
  {
    "event": "message.ack",
    "device_jid": "628xxx:0@s.whatsapp.net",
    "payload": {
      "ids": ["3EB0..."],
      "receipt_type": "delivered"
    }
  }
  ```
- `device_jid` dinormalisasi (hapus suffix `:N`) dan wajib cocok unik pada `whatsapp_device_configs` (`403` jika tidak terdaftar, `400` jika tidak valid).
- `payload.ids` dibatasi maksimum `100` elemen.
- Response sukses awal: `200 { "ok": true, "event": "...", "processing_status": "RECEIVED" }` (atau `duplicate_ignored: true`).

## 3. Receipt Type Mapping (Monotonic)
| `receipt_type` | `status` / `delivery_status` | Kolom timestamp |
|---|---|---|
| `delivered` | `DELIVERED` | `delivered_at` |
| `read` / `read-self` | `DELIVERED` (tidak mundur) | `delivered_at`, `read_at` |
| `played` | `DELIVERED` (tidak mundur) | `delivered_at`, `played_at` |
| Lainnya / unknown | Tidak diubah | — |

## 4. Observability Endpoint Baru
- `GET /api/v1/integrations/whatsapp/metrics` (`integration.view`) → ringkasan `outbox`, `inbox`, dan runtime counters (`webhook_received`, `webhook_rejected`, `webhook_duplicate`, `webhook_processing_failed`, `worker_recovery_count`, `last_gowa_latency_ms`).
