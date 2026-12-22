# PHASE 29 — STAGING INFRASTRUCTURE DESIGN

- **Status:** **`PASS` (Design Ready — Belum Di-Deploy)**
- **Prinsip:** Terpisah total dari DEV (`pos_dev_test`), Sandbox aktif (`pos_cafe_resto`), dan Production.

## Arsitektur Staging yang Direkomendasikan
```text
Internet / Tester
      │ (HTTPS TLS 1.2/1.3)
Reverse Proxy (Caddy / Nginx + Let's Encrypt)
  ├── staging-pos.domain  ──► pos-staging-frontend (Nginx static dist, 128MB)
  └── staging-api.domain  ──► pos-staging-backend  (Axum, APP_ENV=staging, 512MB, cap_drop: ALL, read_only)
                                    │
                                    ├──► pos_staging_internal (internal: true)
                                    │         └── pos-staging-postgres (DB: pos_staging, volume terpisah, NO host port)
                                    └──► pos_staging_gowa_internal (internal: true)
                                              └── pos-staging-gowa (SQLite terpisah, nomor uji khusus)
```

## Checklist Deployment Staging
- **Database:** `pos_staging` terpisah (tidak berbagi volume dengan `pos_cafe_resto`).
- **Secrets:** Docker Secrets / Vault / environment injected di luar Git (`chmod 600`), **hanya** credential Midtrans Sandbox.
- **Reverse Proxy & TLS:** HTTPS wajib (`COOKIE_SECURE=true`), webhook Midtrans diarahkan ke `https://staging-api.domain/api/v1/webhooks/midtrans`.
- **Logging & Monitoring:** `json-file` rotation (`10m x 5`), jalankan `scripts/soak_monitor.sh 60 24` untuk soak test `24h`–`72h`.
- **Backup & Rollback:** `pg_dump -Fc` harian + checksum SHA-256 + tag image immutable (`:staging-YYYYMMDD`).
- **Dampak saat ini:** `0` perubahan pada container/database aktif. Memerlukan persetujuan & resource tambahan sebelum deployment staging.
