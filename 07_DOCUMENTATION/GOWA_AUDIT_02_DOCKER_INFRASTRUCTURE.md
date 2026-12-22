# GOWA Audit 02 — Docker Infrastructure Audit

**Tanggal Audit:** 2026-12-20  
**Mode:** READ-ONLY  

## 1. Inventaris Container POS & GOWA

| Container | Image ID (ringkas) | Status | Health | Restart Policy | Port Host | User (Config / PID 1) | Mem Limit / CPUs |
|---|---|---|---|---|---|---|---|
| `pos-gowa-sandbox` | `sha256:efd6a17b5e03...` (`pos-gowa_sandbox`) | Up (running) | **healthy** | `on-failure` | **Tidak ada** (`map[]`) | `root` / **`gowauser`** (via `su-exec`) | 512 MiB / 1.0 |
| `pos-backend` | `sha256:f5ade9554e5b...` (`pos-backend`) | Up (running) | **healthy** | `unless-stopped` | `127.0.0.1:8080->8080` | `appuser` (UID 999) | 512 MiB / 1.0 |
| `pos-frontend` | `sha256:4f7205db9812...` (`pos-frontend`) | Up (running) | **healthy** | `unless-stopped` | `127.0.0.1:3000->80` | default (nginx) | 128 MiB / 0.5 |
| `pos-postgres` | `sha256:38fc304aa5b1...` (`postgres:16-alpine`) | Up (running) | **healthy** | `unless-stopped` | `127.0.0.1:5432->5432` | default (postgres) | 512 MiB / 1.0 |

Catatan logika container:
- Semua 4 container menggunakan log driver `json-file` dengan rotasi `max-size: 10m`, `max-file: 5`.
- Waktu pembuatan image `pos-gowa_sandbox`: `2026-12-20T12:27:45+07:00`, **lebih baru** dibanding mtime patch `send_idempotency.go` (`12:19:04+07:00`) dan `event_handler.go` (`12:19:03+07:00`). Artinya container berjalan sudah memuat patch `GOWA-014` dan `GOWA-015`.
- Catatan host: Terdapat container unrelated `portainer` (`Up`) dan banyak container proyek lain (`osi-*`, `sb-*`, dll.) berstatus `Exited`. Audit tidak menyentuh satu pun container tersebut.

## 2. Docker Networks

| Network | Driver | Internal | Subnet | Containers |
|---|---|---|---|---|
| `pos_gowa_internal` | `bridge` | **`true`** | `192.168.32.0/20` | `pos-backend` (`192.168.32.2`), `pos-gowa-sandbox` (`192.168.32.3`) |
| `pos_gowa_egress` | `bridge` | `false` | (outbound WA) | `pos-gowa-sandbox` (`192.168.48.2`) |
| `pos_pos_internal` | `bridge` | **`true`** | `192.168.16.0/20` | `pos-postgres` (`192.168.16.2`), `pos-backend` (`192.168.16.3`) |
| `pos_pos_edge` | `bridge` | `false` | `192.168.0.0/20` | `pos-backend` (`192.168.0.2`), `pos-frontend` (`192.168.0.3`) |
| `pos_default` | `bridge` | `false` | `172.31.0.0/16` | (kosong) |

Verifikasi isolasi:
- `pos-gowa-sandbox` **tidak** terhubung ke `pos_pos_internal`, sehingga tidak dapat menjangkau `pos-postgres` secara jaringan.
- `pos_gowa_internal` dideklarasikan `external: true` pada kedua compose file (perubahan lokal pengguna), dan hasil inspeksi daemon mengonfirmasi `Internal=true`.

## 3. Healthchecks

- `pos-gowa-sandbox`: `wget -qO- http://127.0.0.1:3000/health || exit 1` (interval 15s, timeout 5s, retries 5) — **healthy**.
- `pos-backend`: `wget -qO- http://127.0.0.1:8080/health || exit 1` (interval 10s, timeout 5s, retries 10) — **healthy**.
  - Catatan: healthcheck memakai `/health` (liveness), bukan `/ready` (DB readiness).

## 4. Persistent Volumes & Izin File

| Volume | Mount Container | Isi & Permission Aktual |
|---|---|---|
| `pos_gowa_sandbox_storages` | `/app/storages` (`rw`) | `chatstorage.db` (`600 gowauser:gowa`, 288K), `whatsapp.db` (`600 gowauser:gowa`, 4K + WAL 169K) |
| `pos_gowa_sandbox_statics` | `/app/statics` (`rw`) | `media/`, `qrcode/`, `senditems/` (`755 gowauser:gowa`) |
| `pos_postgres_data` | `/var/lib/postgresql/data` (`rw`) | Data PostgreSQL 16 (terpisah total dari SQLite GOWA) |

## 5. Paritas Environment Injection (Tanpa Mencetak Secret)

| Pemeriksaan | Hasil | Panjang |
|---|---|---|
| `pos-gowa-sandbox.APP_BASIC_AUTH` == `pos-backend.GOWA_BASIC_AUTH` | **MATCH** | 34 |
| `pos-gowa-sandbox.WHATSAPP_WEBHOOK_SECRET` == `pos-backend.GOWA_WEBHOOK_SECRET` | **MATCH** | 43 |
| `.env.gowa.GOWA_BASIC_AUTH` == `pos-gowa-sandbox.APP_BASIC_AUTH` | **MATCH** | 34 |
| `.env.gowa.GOWA_WEBHOOK_SECRET` == `pos-gowa-sandbox.WHATSAPP_WEBHOOK_SECRET` | **MATCH** | 43 |

Konfigurasi non-secret terverifikasi:
- `BACKEND.GOWA_BASE_URL` = `http://pos-gowa-sandbox:3000`
- `GOWA.WHATSAPP_WEBHOOK` = `http://pos-backend:8080/api/v1/integrations/whatsapp/webhook`
- `GOWA.APP_ALLOW_UNAUTHENTICATED` = `false`
- `GOWA.APP_STATICS_REQUIRE_AUTH` = `true`
- `GOWA.APP_UI_ENABLED` = `false`, `APP_UI_AUTO_UPDATE` = `false`, `APP_DEBUG` = `false`
- `GOWA.WHATSAPP_SEND_PACING_ENABLED` = `true` (`20,40,80` daily, `5,10,20` new chat)
- `GOWA.WHATSAPP_WEBHOOK_MAX_ATTEMPTS` = `5`, `WHATSAPP_WEBHOOK_TIMEOUT` = `10s`
- `BACKEND.NOTIFICATION_WORKER_ENABLED` = `true`, `NOTIFICATION_POLL_INTERVAL_MS` = `2000`, `GOWA_MAX_ATTEMPTS` = `5`, `GOWA_TIMEOUT_SECS` = `10`, `GOWA_WEBHOOK_TOLERANCE_SECS` = `300`

## 6. Temuan Infrastruktur

| Severity | Temuan | Bukti | Rekomendasi |
|---|---|---|---|
| **MEDIUM** | Tidak ada file `.env` untuk stack POS (`docker-compose.yml`); variabel `GOWA_BASE_URL`, `GOWA_BASIC_AUTH`, `GOWA_WEBHOOK_SECRET` saat ini hanya terinjeksi saat deploy via shell env. Jika operator menjalankan `docker compose up -d` ulang tanpa mengekspor variabel tersebut, `pos-backend` akan boot dengan config GOWA kosong. | `ls -la /home/rama/Documents/POS` (tidak ada `.env`) | Simpan config POS non-git di `.env` (`chmod 600`) atau gunakan `env_file` terkelola. |
| **LOW** | `pos-postgres` mempublikasikan `127.0.0.1:5432:5432` ke host loopback (tidak ke LAN). | `docker-compose.yml:18-19` & `docker inspect pos-postgres` | Untuk production, hapus blok `ports:` Postgres atau aktifkan hanya via profile dev. |
| **LOW** | Seluruh container POS & GOWA belum mengaktifkan `cap_drop: [ALL]`, `no-new-privileges:true`, `pids_limit`, atau `read_only: true`. | `docker inspect`: `CapDrop=[] SecurityOpt=[] PidsLimit=<nil> ReadonlyRootfs=false` | Tambahkan hardening Linux capabilities dan `pids_limit` pada compose production. |
| **LOW** | `pos-gowa-sandbox` menggunakan `restart: "on-failure"` sementara service POS memakai `unless-stopped`. | `docker-compose.gowa.sandbox.yml:19` | Disengaja untuk sandbox; pertimbangkan `unless-stopped` saat siap production. |
| **INFORMATIONAL** | `docker/golang.Dockerfile` menetapkan `USER root` hanya untuk `entrypoint.sh` melakukan `chown`, lalu menurunkan proses utama PID 1 ke `gowauser` via `su-exec`. | `docker exec pos-gowa-sandbox ps aux` (`PID 1 gowauser /app/whatsapp rest`) | Sesuai desain upstream GOWA v10.7.0. |
