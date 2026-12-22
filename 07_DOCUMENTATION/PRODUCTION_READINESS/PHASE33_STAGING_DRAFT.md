# PHASE 33 — STAGING INFRASTRUCTURE DRAFT (`PROD-B02`)

- **Status:** **`PASS` (Static Validation Only — Belum Di-Deploy)**
- **File Baru:** [docker-compose.staging.yml](file:///home/rama/Documents/POS/docker-compose.staging.yml)
- **Validasi Statis:** `docker compose -f docker-compose.staging.yml config --quiet` → **`STAGING_COMPOSE_STATIC_VALIDATION=PASS`** (dengan variabel placeholder dummy inline, tanpa mengubah stack aktif).
- **Garansi Isolasi:**
  - Service & container terpisah: `pos-staging-postgres`, `pos-staging-backend`, `pos-staging-frontend`, `pos-staging-proxy`.
  - Volume terpisah: `pos_staging_pgdata`, `pos_staging_caddy_data`, `pos_staging_caddy_config`.
  - Network terpisah: `pos_staging_internal` (`internal: true`), `pos_staging_gowa_internal` (`internal: true`), `pos_staging_edge`.
  - Port loopback berbeda: `127.0.0.1:18443:443` & `127.0.0.1:18088:80` (tidak bentrok dengan `3000`/`8080`).
  - Keamanan: `APP_ENV=staging`, `ENABLE_DEV_SEED=false`, `COOKIE_SECURE=true`, `cap_drop: [ALL]`, `read_only: true`, `no-new-privileges:true`, `pids_limit: 128`, log rotation `10m x 5`.
- **Dampak:** **`0`** perubahan pada stack aktif `pos-*` maupun `pos_cafe_resto`. `PROD-B02` tetap **`OPEN`** sampai deployment staging & Production nyata disetujui dan diuji.
