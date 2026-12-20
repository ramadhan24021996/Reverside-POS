# TEST_REPORT.md

- **Tanggal:** 20 Desember 2026

## 1. Perintah & Hasil
| Pengujian | Perintah | Hasil |
|---|---|---|
| Rust unit tests | `docker run --rm -v .../backend:/app -w /app rust:bookworm@sha256:... cargo test --lib --locked` | **`22 passed; 0 failed`** (0 warnings) |
| Docker Compose validation | `docker compose config --quiet` | **`OK`** |
| POS build & restart | `docker compose up -d --build backend frontend` | **`pos-backend` & `pos-frontend` `healthy`** |
| Secret match check | Python `docker inspect` comparison (tanpa print nilai) | **`WEBHOOK_SECRET: MATCH`, `BASIC_AUTH: MATCH`** |
| Internal Docker DNS | `pos-backend -> http://pos-gowa-sandbox:3000/health` | **`OK` (`gowa_reachable: true`)** |
| Integration & security suite | Python HTTP test script terhadap `http://127.0.0.1:3000/api/v1` | **SELURUH `PASS`** (lihat rincian di bawah) |
| Go unit tests (`GOWA-014`/`015`) | Tidak dijalankan | **`BLOCKED`** — Go `1.27.5` / image `golang` tidak tersedia lokal |

## 2. Rincian Bukti Integration & Security Suite
- `device_jid` normalization: `62811999888:2@s.whatsapp.net` → `62811999888@s.whatsapp.net` (`PASS`).
- Webhook security matrix:
  - Missing `X-Webhook-Timestamp` → `401`
  - Non-numeric / overflow `i64::MAX` timestamp → `401`
  - Expired (`-900s`) / future (`+900s`) timestamp → `401`
  - Missing `X-Hub-Signature-256` (`GOWA-008`) → `401`
  - Invalid `X-Hub-Signature-256` → `401`
  - Missing `X-Webhook-Request-Id` → `400`
  - Invalid JSON → `400`
  - Oversized payload (`260 KB > 256 KB`) → `413`
  - Legacy `device_id` without `device_jid` → `400`
  - Unknown `device_jid` → `403`
- Durable inbox & replay:
  - Valid dual-signed webhook → `200 { "processing_status": "RECEIVED" }`
  - Duplicate `X-Webhook-Request-Id` → `200 { "duplicate_ignored": true }`
  - Replay dengan request ID baru & body+timestamp sama (`event_fingerprint`) → `200 { "duplicate_ignored": true }`
- Receipt type & cross-device isolation:
  - `receipt_type: "read"` memperbarui `REV_TEST:1` → `DELIVERED|read|true|true`, inbox → `PROCESSED`
  - `REV_TEST:OTHER` (milik `other-device`) tetap `SENT` — **ACK lintas-device diblokir**
- Observability `/api/v1/integrations/whatsapp/metrics`: `200` untuk `manager` (`rejected=11`, `duplicate=2`), `403` untuk `kasir`.
- Core POS regression: laporan `reconciled == true`, SSE ticket `200`, logout revocation `401`.
- Fixture uji (`REV_TEST:*`, `rev-req-*`, `device_jid` uji) telah dibersihkan setelah test.

## 3. Belum Diuji di Runtime Nyata
- Pengiriman pesan teks ke nomor WhatsApp sungguhan (menunggu otorisasi pairing sandbox & nomor whitelist nyata).
- Unit test Go setelah patch `GOWA-014` & `GOWA-015` (menunggu toolchain Go `1.27.5`).
