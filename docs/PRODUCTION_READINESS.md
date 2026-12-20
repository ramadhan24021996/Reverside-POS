# PRODUCTION_READINESS.md

- **Tanggal Penilaian:** 20 Desember 2026
- **Status Akhir:** **`READY WITH CONDITIONS`** (untuk sandbox terkendali — **BELUM** `PRODUCTION READY` untuk pengiriman WhatsApp pelanggan live)

| Domain | Penilaian | Catatan |
|---|---|---|
| Security | `PASS` (POS) / `PARTIAL` (GOWA) | Dual HMAC, overflow-safe timestamp, body limit, replay fingerprint, `.env.gowa` `chmod 600`, secret `MATCH`. |
| Reliability | `PASS` | Durable inbox (`RECEIVED`/`RETRY`/`DEAD_LETTER`), transaksi atomik outbox+log, periodic recovery 30s, graceful shutdown. |
| Data Integrity | `PASS` | Unique `device_id` & `device_jid`, tidak ada wildcard outlet NULL, status monotonic (`SENT -> DELIVERED`). |
| Idempotency | `PASS` (POS) / `FIXED` (GOWA) | `event_id` stabil sebagai `Idempotency-Key`; patch `GOWA-014` cek recipient pada DB fallback. |
| Recovery | `PASS` | Backup verified, periodic stale-lock recovery untuk outbox & inbox. |
| Observability | `PASS` | Structured logs tanpa secret + `/integrations/whatsapp/metrics`. |
| Deployment | `PASS` (internal network) | `pos-gowa-sandbox`, `pos-backend`, `pos-frontend`, `pos-postgres` seluruhnya `healthy`. |
| Regression | `PASS` | Unit tests `22/22` + core POS regression lulus. |

## Syarat Sebelum Status Dapat Dinaikkan ke `PRODUCTION READY`
1. Jalankan `go test` dan rebuild `pos-gowa-sandbox` pada maintenance window menggunakan Go `1.27.5` untuk memverifikasi patch `GOWA-014` & `GOWA-015`.
2. Lakukan uji pairing & pengiriman sandbox end-to-end ke 1 nomor uji berotorisasi sampai `message.ack` nyata diterima.
3. Aktifkan `APP_ENV=production`, `ENABLE_DEV_SEED=false`, `COOKIE_SECURE=true` di balik TLS/HTTPS, serta suntik seluruh secret secara persisten lewat secret manager / env file `chmod 600`.
4. Lengkapi mekanisme *consent* & opt-out pelanggan sebelum membuka `sandbox_mode = false`.
