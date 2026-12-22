# GOWA Phase 1 — Sandbox Pre-Deployment Verification & Deployment Plan

**Project:** POS Cafe & Resto ↔ GOWA v10.7.0  
**Working Directory:** `/home/rama/Documents/POS`  
**Tanggal:** 2026-12-20  
**Mode:** **READ-ONLY** (belum ada build, deploy, restart, migrasi, atau perubahan file source/Compose)  

---

## 1. Ringkasan Status Pre-Deployment

| # | Pemeriksaan | Status | Bukti Singkat |
|---:|---|---|---|
| 1 | Runtime container (`pos-backend`, `pos-postgres`, `pos-frontend`, `pos-gowa-sandbox`) | **PASS** | 4/4 `running (healthy)`, `Restarts=0` |
| 2 | Docker network & isolasi GOWA↔Postgres | **PASS** | `pos_gowa_internal` `Internal=true`; GOWA tidak berada di `pos_pos_internal` |
| 3 | Compose `env_file`, `GOWA_BASE_URL`, tidak ada empty override, `.env.gowa` (`600`, gitignored) | **PASS** | Clean-env `docker compose config` → **MATCH** semua variabel GOWA |
| 4 | Kesiapan build context `backend/` & source `M-01`/`M-02`/`M-03` | **PASS** | Dockerfile valid, Rust unit tests `33/33 PASS`, disk bebas `727G` |
| 5 | Retensi image rollback `pos-backend` lama (`f5ade9554e5bb...`) | **FAIL (CRITICAL NOTE)** | Image `pos-backend` yang sedang berjalan (`sha256:f5ade9554e5bb...`) **sudah tidak muncul di `docker image ls -a`** karena tag `pos-backend:latest` sudah tertimpa build `sha256:16828acfa6ef...` (`2026-12-20 13:11:49+07:00`). Wajib lakukan `docker commit` / backup rollback **sebelum** redeploy! |
| 6 | Keamanan database PostgreSQL (read-only) | **PASS** | `accepting connections`, migrasi `0001`–`0005` `success=t`, volume `pos_postgres_data`, `/ready` → `200` |
| 7 | Konfigurasi mode sandbox (tidak mengaktifkan production) | **PASS** | `APP_ENV='development'`, `ENABLE_DEV_SEED='true'`, `COOKIE_SECURE='false'`, `whatsapp_device_configs`: `enabled=0`, `sandbox=1` |

---

## 2. Bukti Inspeksi Runtime (Task 1)

### Container Aktif
| Container | Status / Health | Restarts | ConfigImage | ImageID (ringkas) | Started (UTC) | Host Port | Networks |
|---|---|---:|---|---|---|---|---|
| `pos-backend` | `running` / `healthy` | `0` | `pos-backend` | `sha256:f5ade9554e5bb...` | `05:20:49Z` | `127.0.0.1:8080` | `pos_gowa_internal` (`192.168.32.2`), `pos_pos_edge` (`192.168.0.2`), `pos_pos_internal` (`192.168.16.3`) |
| `pos-postgres` | `running` / `healthy` | `0` | `postgres:16-alpine@sha256:38fc30...` | `sha256:38fc304aa5b1...` | `04:10:31Z` | `127.0.0.1:5432` | `pos_pos_internal` (`192.168.16.2`) |
| `pos-frontend` | `running` / `healthy` | `0` | `pos-frontend` | `sha256:4f7205db9812...` | `05:21:00Z` | `127.0.0.1:3000` | `pos_pos_edge` (`192.168.0.3`) |
| `pos-gowa-sandbox` | `running` / `healthy` | `0` | `pos-gowa_sandbox` | `sha256:efd6a17b5e03...` | `05:29:45Z` | *(tidak ada)* | `pos_gowa_internal` (`192.168.32.3`), `pos_gowa_egress` (`192.168.48.2`) |

### Image Lokal Aktual
| Repository:Tag | Image ID | Size | Created At | Catatan |
|---|---|---|---|---|
| `pos-backend:latest` | `sha256:16828acfa6ef0566...` | `169MB` | `2026-12-20 13:11:49 +0700` | **Image baru (belum dipakai container berjalan)** |
| `pos-gowa_sandbox:latest` | `sha256:efd6a17b5e031ce2...` | `364MB` | `2026-12-20 12:27:45 +0700` | Aktif & tidak berubah pada deploy ini |
| `pos-frontend:latest` | `sha256:4f7205db981293fb...` | `103MB` | `2026-12-20 12:20:00 +0700` | Aktif & tidak berubah pada deploy ini |
| `postgres:16-alpine` | `sha256:38fc304aa5b136f2...` | `435MB` | `2026-12-08 08:21:57 +0700` | Aktif & tidak berubah pada deploy ini |

**Temuan penting:** Perintah `docker inspect sha256:f5ade9554e5bb7a71c98b3d5b96e4dad02b257b91fc45be8a1d9027c5d822abd` mengembalikan `no such object`. Artinya image lama container `pos-backend` hanya hidup sebagai layer aktif container dan **harus** dibackup via `docker commit` sebelum `pos-backend` di-recreate.

### Docker Networks
| Name | Driver | Internal | Subnet | Containers |
|---|---|---|---|---|
| `pos_gowa_internal` | `bridge` | `true` | `192.168.32.0/20` | `pos-backend` (`192.168.32.2`), `pos-gowa-sandbox` (`192.168.32.3`) |
| `pos_pos_internal` | `bridge` | `true` | `192.168.16.0/20` | `pos-postgres` (`192.168.16.2`), `pos-backend` (`192.168.16.3`) |
| `pos_pos_edge` | `bridge` | `false` | `192.168.0.0/20` | `pos-frontend` (`192.168.0.3`), `pos-backend` (`192.168.0.2`) |
| `pos_gowa_egress` | `bridge` | `false` | `192.168.48.0/20` | `pos-gowa-sandbox` (`192.168.48.2`) |

---

## 3. Verifikasi Konfigurasi Compose & Environment (Task 2)

Dieksekusi dengan environment bersih (`PATH` & `HOME` saja, tanpa export secret di shell):

- `.env.gowa`: permission **`0o600`**, owner `1000:1000`, size `484 B`, keys `['GOWA_BASIC_AUTH', 'GOWA_SRC_DIR', 'GOWA_WEBHOOK_SECRET']` (**tidak ada nilai secret yang dicetak**).
- `.gitignore`: `.gitignore:3:.env.gowa` (**TERVERIFIKASI**).
- `docker-compose.yml`:
  - `HAS_ENV_FILE_GOWA=True` (`path: .env.gowa`, `required: true`).
  - `NO_EMPTY_OVERRIDE[GOWA_BASIC_AUTH]=True`, `NO_EMPTY_OVERRIDE[GOWA_WEBHOOK_SECRET]=True`.
  - `BACKEND_GOWA_BASE_URL='http://pos-gowa-sandbox:3000'`.
  - `BACKEND_GOWA_BASIC_AUTH_SET=True` (`LEN=34`, `MATCH_ENV_GOWA=True`).
  - `BACKEND_GOWA_WEBHOOK_SECRET_SET=True` (`LEN=43`, `MATCH_ENV_GOWA=True`).
  - `BACKEND_APP_ENV='development'`, `BACKEND_ENABLE_DEV_SEED='true'`, `BACKEND_COOKIE_SECURE='false'`, `BACKEND_NOTIFICATION_WORKER_ENABLED='true'`.
  - `POS_NETWORK_pos_gowa_internal={'name': 'pos_gowa_internal', 'external': True}`.
  - `BACKEND_NETWORKS=['pos_edge', 'pos_gowa_internal', 'pos_internal']`.
  - `POSTGRES_NETWORKS=['pos_internal']`, `FRONTEND_NETWORKS=['pos_edge']`.
- `docker-compose.gowa.sandbox.yml`:
  - `GOWA_NETWORK_pos_gowa_internal={'name': 'pos_gowa_internal', 'external': True}`.
  - `GOWA_SERVICE_NETWORKS=['gowa_egress', 'pos_gowa_internal']`.
  - `GOWA_ISOLATED_FROM_POSTGRES=True`, `GOWA_NO_HOST_PORTS=True`.
  - `GOWA_PARITY_BASIC_AUTH=True`, `GOWA_PARITY_WEBHOOK_SECRET=True`.
  - `GOWA_APP_STATICS_REQUIRE_AUTH='true'`, `GOWA_APP_ALLOW_UNAUTHENTICATED='false'`.

---

## 4. Kesiapan Build Backend (Task 3)

- `backend/Dockerfile` (`1040 B`): Multi-stage build `rust:bookworm` & `debian:bookworm-slim` pinned SHA-256, non-root `USER appuser`.
- `backend/Cargo.toml`: `name = "pos-backend"`, `version = "0.1.0"`, `edition = "2021"`.
- `backend/Cargo.lock`: tersedia (`72059 B`, catatan minor: owner `root:root`, tidak menghambat Docker build).
- `backend/migrations/`: `0001`–`0005` lengkap (tidak ada migrasi baru di Phase 1 — **tidak akan ada perubahan skema DB**).
- `backend/.dockerignore`: belum ada (`NO_BACKEND_DOCKERIGNORE`, catatan minor; `backend/target` sudah dibersihkan sehingga build context tetap kecil).
- Disk bebas: `727G` (`17%` terpakai).
- Modifikasi lokal pengguna (`docker-compose.gowa.sandbox.yml`, `docker-compose.yml` `pos_gowa_internal`, file `.backup*`, `docs/*.md`, `*.zip`) tetap aman dan tidak akan tertimpa oleh rebuild service `backend`.

---

## 5. Keamanan Database Read-Only (Task 4)

- `pg_isready`: `/run/postgresql:5432 - accepting connections`
- Database: `pos_cafe_resto`, size `11 MB`, volume `pos_postgres_data` (`/var/lib/docker/volumes/pos_postgres_data/_data`).
- `_sqlx_migrations`: versi `1` s/d `5` seluruhnya `success = t`.
- Ringkasan data (tanpa PII): `orders_cnt = 7`, `whatsapp_device_configs = 1` (`enabled_cnt = 0`, `sandbox_cnt = 1`), `notification_outbox` (`DEAD_LETTER = 4`, `DELIVERED = 1`), `whatsapp_webhook_inbox` (`PROCESSED = 2`).
- Konektivitas backend → PostgreSQL: `GET http://pos-backend:8080/ready` → `HTTP/1.1 200 OK`, `{"database":"connected","status":"ready"}`.
- Konektivitas ke GOWA: `GET http://pos-gowa-sandbox:3000/health` → `HTTP/1.1 200 OK`, `OK`.

---

## 6. Deployment Plan (BELUM DIEKSEKUSI)

### Risiko Deployment
- **Level Risiko:** **LOW–MEDIUM**
  - Tidak ada perubahan migrasi database.
  - Tidak ada restart `pos-postgres`, `pos-frontend`, atau `pos-gowa-sandbox`.
  - Satu-satunya risiko operasional nyata: downtime singkat `pos-backend` (~3–10 detik saat recreate) dan **hilangnya image rollback `f5ade9554e5bb...`** jika langkah backup `docker commit` dilewati.

### Langkah 1 — Backup Image Rollback & DB (WAJIB Sebelum Redeploy)
```bash
# 1. Simpan snapshot container pos-backend yang sedang berjalan untuk rollback instan
docker commit pos-backend pos-backend:rollback-pre-phase1-20261220

# 2. Backup non-destruktif PostgreSQL (di luar repository)
mkdir -p /home/rama/.gemini/antigravity/brain/673843bb-25cf-4a08-99ce-f535192de914/scratch/backups/pre-phase1-deploy
docker exec pos-postgres sh -c 'pg_dump -U "${POSTGRES_USER:-pos_user}" -d "${POSTGRES_DB:-pos_cafe_resto}" -Fc' \
  > /home/rama/.gemini/antigravity/brain/673843bb-25cf-4a08-99ce-f535192de914/scratch/backups/pre-phase1-deploy/pos_pre_phase1_deploy.dump
```

### Langkah 2 — Perintah Deploy Exact (Hanya `backend`, Tanpa `--remove-orphans`)
```bash
cd /home/rama/Documents/POS
docker compose -f docker-compose.yml up -d --no-deps --build backend
```
*(Alternatif lebih cepat jika image `pos-backend:latest` hasil build `13:11:49` dipastikan berasal dari source Phase 1 saat ini: cukup `docker compose -f docker-compose.yml up -d --no-deps backend` — namun `--build` direkomendasikan agar sumber kode yang dikompilasi terjamin 100% identik dengan working tree.)*

### Container Terdampak vs Tidak Terdampak
- **TERDAMPAK (recreate saja):** `pos-backend`
- **TIDAK TERDAMPAK (tidak disentuh / tidak restart):**
  - `pos-postgres` (beserta volume `pos_postgres_data`)
  - `pos-frontend`
  - `pos-gowa-sandbox` (beserta volume `pos_gowa_sandbox_storages` & `pos_gowa_sandbox_statics`)
  - `portainer` dan seluruh container/network/volume proyek lain (`osi-*`, `sb-*`, Redis, NATS, dll.)

### Langkah 3 — Health Check Pasca-Deploy
```bash
docker inspect pos-backend --format 'Status={{.State.Status}} Health={{.State.Health.Status}} Restarts={{.RestartCount}} Image={{.Image}}'
docker run --rm --network pos_gowa_internal curlimages/curl:latest -i --max-time 5 http://pos-backend:8080/health
docker run --rm --network pos_gowa_internal curlimages/curl:latest -i --max-time 5 http://pos-backend:8080/ready
docker logs pos-backend --since 2m | tail -n 50
```

### Langkah 4 — Verifikasi Runtime M-01, M-02, M-03 (Tanpa Secret / Tanpa Pairing / Tanpa Kirim WA)
1. **M-01 (Production Fail-Closed):**
   - Pastikan `pos-backend` tetap hidup normal di `APP_ENV=development` (`healthy`, `Restarts=0`).
   - *(Opsional non-destruktif)* Jalankan container sekali pakai `docker run --rm -e APP_ENV=production -e ENABLE_DEV_SEED=false -e DATABASE_URL=postgres://u:StrongPass_9988!@db:5432/p -e PAYMENT_WEBHOOK_SECRET=a_strong_secret_at_least_32_chars_ok -e NOTIFICATION_WORKER_ENABLED=true -e GOWA_BASE_URL=http://pos-gowa-sandbox:3000 -e GOWA_WEBHOOK_SECRET= -e GOWA_BASIC_AUTH= pos-backend:latest` → wajib exit non-zero dengan pesan `PRODUCTION FAIL-CLOSED`.
2. **M-02 (Environment Persistence):**
   - Verifikasi paritas `MATCH` antara `.env.gowa`, `pos-backend`, dan `pos-gowa-sandbox` via Python (tanpa mencetak nilai secret!), dan pastikan `GOWA_BASE_URL='http://pos-gowa-sandbox:3000'`.
   - Verifikasi `pos-backend` masih terhubung ke `pos_gowa_internal`, `pos_pos_internal`, `pos_pos_edge`.
3. **M-03 (Device Event Contract):**
   - Uji negatif webhook non-destruktif:
     - `POST /api/v1/integrations/whatsapp/webhook` tanpa header → wajib `401`.
     - Body `> 256 KB` → wajib `413`.
     - Event `message.ack` bertanda tangan tanpa `device_jid` (meski ada `device_id`) → wajib `400`.
     - Event `device.disconnected` bertanda tangan dengan `device_id` tidak terdaftar (tanpa `device_jid`) → wajib `403` (tidak menulis baris inbox, tidak menyentuh DB order/payment).
     - Event `device.logged_out` bertanda tangan tanpa `device_jid` dan tanpa `device_id` → wajib `400`.
   - Uji konektivitas read-only `pos-backend` → `pos-gowa-sandbox:3000/health` (`200 OK`).

### Kriteria Rollback & Prosedur
**Rollback segera apabila:**
- `pos-backend` gagal mencapai status `healthy` dalam 90 detik atau terjadi restart loop (`Restarts > 0`).
- `/ready` tidak mengembalikan `200` (`database: connected`).
- Muncul panic, SQL error, atau regression pada `/health`, `/ready`, `/api/v1/integrations/whatsapp/webhook` (`401`/`413`).
- `GOWA_BASE_URL`, `GOWA_BASIC_AUTH`, atau `GOWA_WEBHOOK_SECRET` hilang atau mismatch di container `pos-backend`.

**Prosedur Rollback (Non-Destruktif):**
```bash
# Kembalikan tag pos-backend:latest ke snapshot pre-phase1 dan recreate hanya container backend
docker tag pos-backend:rollback-pre-phase1-20261220 pos-backend:latest
docker compose -f docker-compose.yml up -d --no-deps --no-build backend
# Verifikasi /health dan /ready
docker inspect pos-backend --format 'Status={{.State.Status}} Health={{.State.Health.Status}}'
```
*(Database tidak mengalami migrasi pada Phase 1, sehingga tidak diperlukan rollback database.)*

---

## 7. Explicit Approval Checkpoint

> **Status saat ini: `STOPPED — MENUNGGU PERSETUJUAN OPERATOR`**
>
> Tidak ada build, deploy, restart container, pairing WhatsApp, pengiriman pesan, atau perubahan database yang dijalankan.
>
> Berikan persetujuan eksplisit jika Anda ingin saya mengeksekusi:
> 1. Backup `docker commit` image lama + `pg_dump` non-destruktif.
> 2. `docker compose -f docker-compose.yml up -d --no-deps --build backend`.
> 3. Health check & verifikasi runtime non-destruktif untuk `M-01`, `M-02`, dan `M-03`.
