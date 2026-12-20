# 10 — GOWA Integration Security Review

- **Tanggal:** 20 Desember 2026
- **Versi GOWA diaudit:** `v10.7.0` (MIT License)

## 1. Kontrol Keamanan yang Diterapkan
| Area | Kontrol | Status |
|---|---|---|
| Secret storage | `whatsapp_device_configs` hanya menyimpan `config_ref` (mis. `env:GOWA_SANDBOX`); **nol** plaintext API key/token di DB atau UI | `VERIFIED` |
| Inbound webhook auth | Verifikasi `X-Webhook-Timestamp` (toleransi `300s`), `X-Webhook-Signature-256` (`HMAC("<ts>.<body>")`), dan `X-Hub-Signature-256` (`HMAC("<body>")`) | `VERIFIED` |
| Replay & dedup | Timestamp kedaluwarsa ditolak `401`; `X-Webhook-Request-Id` unik pada `whatsapp_webhook_inbox` mengabaikan duplikat | `VERIFIED` |
| Outbound auth | `Authorization: Basic ...` + `X-Device-Id` + `Idempotency-Key` pada `POST /send/message` | `VERIFIED` |
| Network isolation | `docker-compose.gowa.sandbox.yml` tidak mempublikasikan port GOWA ke host/LAN/public (`pos_gowa_internal` internal network) | `VERIFIED` |
| Statics / Media | `APP_STATICS_REQUIRE_AUTH=true` & `APP_ALLOW_UNAUTHENTICATED=false` | `VERIFIED` |
| Auto-update supply chain | `APP_UI_AUTO_UPDATE=false` & `APP_UI_ENABLED=false` pada compose sandbox | `VERIFIED` |
| Anti-ban / Rate limit | `WHATSAPP_SEND_PACING_ENABLED=true` (`20,40,80`/hari; `5,10,20` chat baru/hari) | `VERIFIED` |
| Sandbox guardrail | Backend menolak `sandbox_mode: false`; worker menolak nomor di luar `allowed_test_recipients` | `VERIFIED` |
| RBAC | `OWNER`/`SUPER_ADMIN`: `integration.view` + `integration.manage`; `MANAGER`: `integration.view` saja; `CASHIER` & lain: ditolak (`403`) | `VERIFIED` |
| Multi-outlet scoping | Seluruh query filter ketat `outlet_id = auth.outlet_id` | `VERIFIED` |
| Source immutability | Source code GOWA tidak diubah sama sekali | `VERIFIED` |

## 2. Catatan & Temuan Terbuka
- GOWA production pairing & pengiriman nyata ke WhatsApp **belum** diaktifkan (sesuai instruksi sandbox-only).
- Jika kelak GOWA di-deploy pada host berbeda, komunikasi antar-service **wajib** memakai TLS (`https://`) dan `GOWA_WEBHOOK_SECRET` stabil minimal 32 byte acak.
- Consent pelanggan eksplisit (`customers.consent_marketing` / opt-out) harus diperketat sebelum membuka `sandbox_mode = false` di produksi.
