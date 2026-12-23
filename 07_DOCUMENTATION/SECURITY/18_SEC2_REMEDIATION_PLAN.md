# 18 — PHASE SEC-2: REMEDIATION PLAN (READ-ONLY DESIGN)

**Tanggal:** `2026-12-22`  
**Git HEAD:** `921b9b4`  
**Status Fase:** **PLANNING ONLY** — `0` perubahan pada source code aktif, database aktif, maupun container aktif.  
**Prasyarat Implementasi:** Persetujuan eksplisit operator untuk **PHASE SEC-3**.

---

## 0. Rekonsiliasi SEC-1 & Catatan `POS-SEC-005`

### A. Rekonsiliasi Jumlah Pemeriksaan (`29` vs `32`)
Laporan `17_EXECUTIVE_SUMMARY.md` sebelumnya mencatat `29` pemeriksaan sementara penjumlahan kategori menghasilkan `32` karena `FIXED: 3` adalah status register temuan (bukan kategori uji baru) dan `POS-SEC-007` ikut terhitung di `PASS`.  
Rincian yang telah direkonsiliasi (*mutually exclusive*) ada di [17_EXECUTIVE_SUMMARY.md](17_EXECUTIVE_SUMMARY.md):
- **`28` PASS** (Auth/RBAC `8` + Multi-outlet `5` + Payment `3` + GOWA `5` + SSRF retest `7`)
- **`4` CONFIRMED** (`POS-SEC-001`, `POS-SEC-002`, `POS-SEC-003`, `POS-SEC-004`)
- **`1` BLOCKED** (Official Midtrans Sandbox live E2E — `MIDTRANS_SANDBOX_SERVER_KEY` kosong)
- **Total: `33` pemeriksaan SEC-1** (`FIXED` dipisahkan sebagai status register temuan: `POS-SEC-005`, `007`, `008`).

### B. Status GitHub PAT (`POS-SEC-005`)
- Tetap dicatat sebagai **`FIXED / REVOKED`** berdasarkan laporan operator; verifikasi sebelumnya memastikan string PAT tidak ada di Git history.
- **Tindakan verifikasi operator (di luar repo, tanpa menampilkan token):**
  1. Uji 1 request read-only ke `https://api.github.com/user` menggunakan token lama → pastikan HTTP **`401 Unauthorized`**.
  2. Periksa **GitHub → Settings → Security log** & repository **Insights/Deployments** untuk memastikan tidak ada aktivitas mencurigakan sejak waktu paparan.

---

## 1. `POS-SEC-001` — Pemisahan Role Database (`pos_user` & `pos_migrator`)

### Kondisi Aktual (Hasil Inspeksi Read-Only)
- **Role saat ini:** hanya `pos_user` dengan atribut `Superuser, Create role, Create DB, Replication, Bypass RLS`.
- **Extensions aktif:** `plpgsql 1.0`, `pgcrypto 1.3`.
- **Objek di schema `public`:** `58` tabel (semua dimiliki `pos_user`, `rowsecurity = f`, `0` policy), `0` sequence, `36` function (`0` `SECURITY DEFINER`).
- **Akar masalah di aplikasi:** `backend/src/db.rs` menjalankan `sqlx::migrate!("./migrations").run(&pool).await?` pada **setiap startup backend** menggunakan `DATABASE_URL` yang sama dengan runtime query. Akibatnya, backend secara desain menuntut hak DDL/owner (`_sqlx_migrations`, `CREATE/ALTER TABLE`) jika tidak dipisahkan.

### Target Arsitektur
| Role | Atribut | Hak Akses | Dipakai Oleh |
|---|---|---|---|
| `postgres` | `SUPERUSER` (admin DB/Docker saja) | Tidak pernah dipakai aplikasi | `docker exec` maintenance & backup |
| `pos_migrator` | `LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS` | Pemilik schema `public`, semua 58 tabel (termasuk `_sqlx_migrations`), 36 function; `CREATE`, `ALTER`, `DROP` | Job migrasi khusus (`--migrate-only` / init step) menggunakan `MIGRATION_DATABASE_URL` |
| `pos_user` | `LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS` | `CONNECT` DB, `USAGE` schema `public`, `SELECT, INSERT, UPDATE, DELETE` pada tabel aplikasi, `EXECUTE` pada function aplikasi; **TANPA** akses DDL/ownership, **TANPA** akses tulis ke `_sqlx_migrations` | Runtime `pos-backend` menggunakan `DATABASE_URL` |

### Rencana Perubahan Source Code Minimal (untuk SEC-3)
1. **`backend/src/config.rs`**
   - Tambah env opsional `MIGRATION_DATABASE_URL: Option<String>` dan `RUN_MIGRATIONS_ON_STARTUP: bool` (default `true` untuk kompatibilitas DEV, wajib `false` di staging/production).
2. **`backend/src/db.rs`**
   - Pisahkan `connect_and_migrate()` menjadi:
     - `connect_pool(database_url: &str) -> Result<PgPool, sqlx::Error>` (runtime pool).
     - `run_migrations(migration_url: &str) -> Result<(), sqlx::Error>` (hanya memakai `MIGRATION_DATABASE_URL` atau exit fail-closed jika `RUN_MIGRATIONS_ON_STARTUP=true` namun user tidak punya izin).
3. **`backend/src/main.rs`**
   - Dukung argumen CLI `--migrate-only`: jalankan `run_migrations()`, lalu keluar dengan kode `0` tanpa membuka port HTTP.
   - Startup normal: hanya `connect_pool()` + `seed_dev_users()` (bila `ENABLE_DEV_SEED=true`).

### SQL Migration Plan (Dieksekusi Terkontrol di SEC-3 — **Jangan** di SEC-2)
> **Urutan wajib:** uji seluruh skrip terlebih dahulu pada clone DB terisolasi (`pos_sec3_migtest`).

```sql
-- 1. Buat role migrator (password kuat dari env/secret, bukan hardcode)
CREATE ROLE pos_migrator WITH LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD :'migrator_password';

-- 2. Buat role superuser cadangan jika 'postgres' belum ada (pastikan selalu ada admin recovery!)
--    Verifikasi terlebih dahulu: SELECT rolname FROM pg_roles WHERE rolsuper;

-- 3. Pindahkan kepemilikan schema public, tabel, dan function ke pos_migrator
ALTER SCHEMA public OWNER TO pos_migrator;

DO $$
DECLARE r RECORD;
BEGIN
  FOR r IN SELECT tablename FROM pg_tables WHERE schemaname = 'public' LOOP
    EXECUTE format('ALTER TABLE public.%I OWNER TO pos_migrator', r.tablename);
  END LOOP;
  FOR r IN
    SELECT p.oid::regprocedure AS sig
    FROM pg_proc p JOIN pg_namespace n ON n.oid = p.pronamespace
    WHERE n.nspname = 'public'
  LOOP
    EXECUTE format('ALTER FUNCTION %s OWNER TO pos_migrator', r.sig);
  END LOOP;
END $$;

-- 4. Berikan hak minimum runtime kepada pos_user
REVOKE ALL ON SCHEMA public FROM PUBLIC;
GRANT USAGE ON SCHEMA public TO pos_user;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO pos_user;
REVOKE INSERT, UPDATE, DELETE, TRUNCATE ON TABLE public._sqlx_migrations FROM pos_user;
GRANT SELECT ON TABLE public._sqlx_migrations TO pos_user;
GRANT EXECUTE ON ALL FUNCTIONS IN SCHEMA public TO pos_user;

-- 5. Default privileges untuk migrasi masa depan yang dijalankan pos_migrator
ALTER DEFAULT PRIVILEGES FOR ROLE pos_migrator IN SCHEMA public
  GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO pos_user;
ALTER DEFAULT PRIVILEGES FOR ROLE pos_migrator IN SCHEMA public
  GRANT EXECUTE ON FUNCTIONS TO pos_user;

-- 6. Cabut hak tinggi dari pos_user (jalankan sebagai superuser cadangan/postgres, BUKAN pos_user sendiri)
ALTER ROLE pos_user NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS;
```

### Catatan Kompatibilitas & Risiko
- **`pgcrypto` (`gen_random_uuid()`):** tetap dapat dieksekusi oleh `pos_user` karena extension sudah terpasang di schema `public` dengan hak `USAGE`.
- **Backup (`pg_dump`):** skrip backup harus dijalankan dengan user superuser/admin `postgres` (bukan `pos_user`).
- **Docker init (`POSTGRES_USER`):** volume `postgres_data` lama tidak berubah otomatis; pastikan ada role superuser recovery (`postgres`) sebelum langkah 6.
- **RLS masa depan:** karena `NOBYPASSRLS`, kebijakan RLS yang nanti diaktifkan akan otomatis berlaku untuk `pos_user`.
- **Pengujian:** jalankan `pos_user` untuk login, CRUD order, CASH payment, refund, KDS/BDS, laporan, dan uji negatif (`CREATE TABLE`, `DROP TABLE`, `DELETE FROM _sqlx_migrations` harus gagal dengan `permission denied`).

### Rollback Plan `POS-SEC-001`
1. Jalankan sebagai superuser admin (`postgres`):
   `ALTER ROLE pos_user SUPERUSER CREATEDB CREATEROLE REPLICATION BYPASSRLS;`
2. Kembalikan kepemilikan objek ke `pos_user` bila perlu, set `RUN_MIGRATIONS_ON_STARTUP=true`.
3. Atau restore dari backup `pg_dump` pra-SEC-3.

---

## 2. `POS-SEC-002` — Hardening `pos-gowa-sandbox`

### Kondisi Aktual (Hasil Inspeksi Read-Only)
- Container berjalan sebagai `uid=0(root)` karena `/entrypoint.sh` menjalankan `chown -R gowauser:gowa` pada `/app/storages` & `/app/statics`, lalu turun ke `exec su-exec gowauser /app/whatsapp "$@"`.
- `gowauser` sudah tersedia di image dengan **`uid=20001(gowauser) gid=20000(gowa)`**.
- Volume `/app/storages` dan `/app/statics` **sudah dimiliki `gowauser:gowa`** (`whatsapp.db` & `chatstorage.db` mode `600`).
- `RO=false`, `CapDrop=[]`, `SecurityOpt=[]`, `Pids=<nil>`.

### Opsi Hardening yang Direkomendasikan
- **Opsi A (Minimal, Tanpa Mengubah Source GOWA — Direkomendasikan untuk Sandbox):**
  Tambahkan pada `docker-compose.gowa.sandbox.yml` di bawah `services.gowa_sandbox`:
  ```yaml
  read_only: true
  pids_limit: 128
  tmpfs:
    - /tmp
  security_opt:
    - no-new-privileges:true
  cap_drop:
    - ALL
  cap_add:
    - CHOWN
    - DAC_OVERRIDE
    - FOWNER
    - SETUID
    - SETGID
  ```
  - Menjaga kompatibilitas penuh `/entrypoint.sh` (`chown` + `su-exec gowauser`) sambil mencabut seluruh Linux capabilities berbahaya lainnya (`NET_RAW`, `SYS_ADMIN`, `SYS_PTRACE`, dll.).
- **Opsi B (Paling Ketat — Full Non-Root, Tanpa `cap_add`):**
  Gunakan `user: "20001:20000"`, `entrypoint: ["/app/whatsapp"]`, `command: ["rest"]`, `cap_drop: [ALL]`, `read_only: true`, `tmpfs: [/tmp]`, `pids_limit: 128`, `security_opt: [no-new-privileges:true]`, serta set `WHATSAPP_VOIP_PLUGIN_PATH=/opt/gowa-voip/worker`.
  - Menghilangkan root sepenuhnya. **Wajib diverifikasi** subdirektori `/app/statics/{qrcode,senditems,media}` sudah ada & dimiliki `20001:20000`.

### Kompatibilitas & Rollback
- Tidak menyentuh pairing QR, device session SQLite (`whatsapp.db`), maupun jaringan internal `pos_gowa_internal`.
- **Rollback:** kembalikan dari `docker-compose.gowa.sandbox.yml.backup` lalu `docker compose -f docker-compose.gowa.sandbox.yml --env-file .env.gowa up -d`.

---

## 3. `POS-SEC-003` — Desain Rate Limiting (`payments.rs` & `ws.rs`)

### Kondisi Aktual
- `backend/src/rate_limit.rs` sudah memiliki `RateLimiter` sliding-window in-memory yang thread-safe dengan opportunistic pruning (`> 2048` key) dan mengembalikan `Err(retry_after_secs)`.
- Saat ini baru dipakai di `auth.rs` (`login_limiter`) dan `users.rs` (`admin_limiter`).
- Endpoint di `payments.rs` dan `ws.rs` belum memiliki pembatasan laju.

### Desain Perubahan (Zero New Dependencies)
1. **`backend/src/config.rs`** — tambah variabel env (dengan default aman untuk kasir sibuk):
   - `PAYMENT_WRITE_RATE_LIMIT_MAX` (default `30`), `PAYMENT_WRITE_RATE_LIMIT_WINDOW_SECS` (default `60`)
   - `PAYMENT_READ_RATE_LIMIT_MAX` (default `120`), `PAYMENT_READ_RATE_LIMIT_WINDOW_SECS` (default `60`)
   - `SSE_TICKET_RATE_LIMIT_MAX` (default `20`), `SSE_TICKET_RATE_LIMIT_WINDOW_SECS` (default `60`)
   - `WEBHOOK_RATE_LIMIT_MAX` (default `120`), `WEBHOOK_RATE_LIMIT_WINDOW_SECS` (default `60`)
2. **`backend/src/lib.rs` & `backend/src/main.rs`** — tambah field di `AppState`:
   - `payment_write_limiter`, `payment_read_limiter`, `sse_ticket_limiter`, `webhook_limiter`.
3. **Aturan Penerapan per Endpoint:**

| Endpoint | Limiter | Key Isolasi | Batas Default | Catatan Operasional |
|---|---|---|---|---|
| `POST /payments/cash`, `/initiate`, `/qris`, `/:id/expire`, `/:id/refund` | `payment_write_limiter` | `payw:{outlet_id}:{user_id}` | `30 / 60s` | Per user+outlet agar 1 kasir sibuk tidak memblokir kasir lain |
| `GET /payments/:id`, `POST /payments/:id/check` | `payment_read_limiter` | `payr:{outlet_id}:{user_id}` | `120 / 60s` | Mendukung polling QRIS setiap 2–3 detik |
| `POST /events/ticket` | `sse_ticket_limiter` | `sse:{outlet_id}:{user_id}` | `20 / 60s` | Cukup untuk reconnect tab desktop/browser normal |
| `POST /webhooks/midtrans`, `POST /payments/webhook` | `webhook_limiter` | `wh:{provider}:{client_ip}` | `120 / 60s` | **Longgar** agar retry sah Midtrans tidak terbuang; penolakan signature invalid tetap `401` |

4. **Response saat limit tercapai:** HTTP **`429 Too Many Requests`**, header `Retry-After: <secs>`, body JSON standar `AppError` (tanpa informasi sensitif).
5. **Unit Test Plan:** uji isolasi antar key (`outlet`/`user`), reset window, header `Retry-After`, dan pastikan `Idempotency-Key` replay tetap berjalan.

---

## 4. `POS-SEC-004` — Hardening Nginx (`pos-frontend`)

### Kondisi Aktual
- `frontend/Dockerfile` memakai `nginx:alpine@sha256:25a0ee...` (port `80`, default root).
- `docker-compose.yml` belum menetapkan `read_only`, `cap_drop`, `security_opt`, maupun `pids_limit`.
- Security headers & `server_tokens off` sudah aktif di `frontend/nginx.conf`.

### Opsi Hardening
- **Opsi A (Perubahan Terkecil — `docker-compose.yml` saja, tetap port `80`):**
  ```yaml
  read_only: true
  pids_limit: 64
  tmpfs:
    - /tmp
    - /var/cache/nginx
    - /var/run
  security_opt:
    - no-new-privileges:true
  cap_drop:
    - ALL
  cap_add:
    - NET_BIND_SERVICE
    - CHOWN
    - SETGID
    - SETUID
  ```
- **Opsi B (Paling Ketat — Tanpa `cap_add`):**
  Ganti base image `frontend/Dockerfile` ke `nginxinc/nginx-unprivileged:alpine` (pinned SHA-256), ubah `listen 80;` → `listen 8080;` di `frontend/nginx.conf`, mapping port `"${FRONTEND_BIND:-127.0.0.1}:${FRONTEND_PORT:-3000}:8080"`, `cap_drop: [ALL]`, `read_only: true`, `tmpfs: [/tmp, /var/cache/nginx, /run]`, `pids_limit: 64`.
- **Catatan Kompatibilitas:** SSE (`/api/v1/events/stream`) tetap menggunakan `proxy_buffering off;` dan tidak terpengaruh `read_only: true`.

---

## 5. `POS-SEC-006` — Audit & Klasifikasi 8 DevDependencies Advisories

Hasil `npm audit --json` (read-only) — **Runtime `npm audit --omit=dev` = `0` vulnerability**.

| Paket | Severity | Direct? | Range Terdampak | Fix yang Ditawarkan (`npm`) | Analisis Risiko & Dampak |
|---|---|---|---|---|---|
| `vite` | **CRITICAL** | Ya | `<=6.4.5` | `vite@8.4.5` *(major)* | Path traversal `.map` & Windows `launch-editor` pada **dev server**; tidak hadir di bundle produksi Nginx/Tauri. |
| `vitest` | **CRITICAL** | Ya | `<=4.1.10` | `vitest@5.1.2` *(major)* | Menarik `@vitest/mocker`, `tinypool`, `vite-node`; hanya berjalan saat `npm test` lokal/CI. |
| `tinypool` | **CRITICAL** | Tidak | `<=2.1.1` | via `vitest@5.1.2` *(major)* | Prototype pollution pada worker options test runner. |
| `jsdom` | **HIGH** | Ya | `20.0.0–27.0.0` | `jsdom@31.3.0` *(major)* | Environment DOM untuk Vitest unit test; bukan runtime. |
| `parse5` | **HIGH** | Tidak | `7.0.0–8.1.0` | via `jsdom@31.3.0` *(major)* | ReDoS/DoS pairing surrogate saat parsing HTML di `jsdom`. |
| `@vitest/mocker` | **MODERATE** | Tidak | `<=4.1.11` | via `vitest@5.1.2` *(major)* | Hanya aktif saat mock server Vitest. |
| `esbuild` | **MODERATE** | Tidak | `<=0.24.2` | via `vite@8.4.5` *(major)* | Dev server request exposure jika dibuka ke LAN (saat ini lokal). |
| `vite-node` | **MODERATE** | Tidak | `<=2.2.0-beta.2` | via `vitest@5.1.2` *(major)* | Transitive dari `vitest`. |

### Rekomendasi Penanganan `POS-SEC-006`
- **Jangan** menjalankan `npm audit fix --force`.
- **Risiko operasional saat ini:** **RENDAH** karena seluruh 8 paket adalah dev/build/test tool dan container produksi (`pos-frontend`) hanya melayani hasil statis `dist/` melalui Nginx.
- **Rencana upgrade aman (branch terpisah setelah SEC-3 inti selesai):**
  1. Uji upgrade `vite`, `vitest`, `jsdom` secara bertahap di branch terisolasi (perhatikan kompatibilitas React 18 & `@vitejs/plugin-react`).
  2. Jalankan gate wajib: `npm ci`, `npm test`, `npx tsc --noEmit`, `npm run build`, dan Playwright E2E `pos.spec.ts`.
  3. Untuk mitigasi sementara di DEV lokal: pastikan `npm run dev` tidak memakai flag `--host` terbuka ke jaringan publik.

---

## 6. Verifikasi Bukti Penutupan (`POS-SEC-005`, `007`, `008`) & Regression Test Plan

| ID | Status | Bukti Penutupan | Regression Test di SEC-3 |
|---|---|---|---|
| `POS-SEC-005` | `FIXED / REVOKED` | Konfirmasi operator + `0` temuan di Git history | Operator memverifikasi token lama → `401` & audit log GitHub bersih |
| `POS-SEC-007` | `FIXED & RETESTED (PASS)` | `6/6` SSRF probes → `400`, LAN valid `192.168.1.50:9100` → `200`, unit tests hijau | Jalankan ulang 2 unit test SSRF di `printers.rs` + uji `POST /printers` di clone DB |
| `POS-SEC-008` | `FIXED (921b9b4)` | Strict CSP di `tauri.conf.json` + GitHub Releases updater URL | Verifikasi `tauri.conf.json` valid & UI Tauri tidak terblokir CSP saat build berikutnya |

---

## 7. Ringkasan File Target, Backup & Rollback untuk PHASE SEC-3

### File yang Akan Diubah (Hanya Setelah Persetujuan SEC-3)
- `backend/src/config.rs` (`MIGRATION_DATABASE_URL`, `RUN_MIGRATIONS_ON_STARTUP`, config rate limiter)
- `backend/src/db.rs` (pisahkan `connect_pool` vs `run_migrations`)
- `backend/src/main.rs` (CLI `--migrate-only` + inisialisasi 4 limiter baru)
- `backend/src/lib.rs` (field 4 limiter di `AppState`)
- `backend/src/routes/payments.rs` & `backend/src/routes/ws.rs` (penerapan rate limiter)
- `docker-compose.yml` (`pos-frontend` hardening + `MIGRATION_DATABASE_URL` / `RUN_MIGRATIONS_ON_STARTUP`)
- `docker-compose.gowa.sandbox.yml` (`pos-gowa-sandbox` hardening)
- *(Opsional jika memilih Opsi B Nginx)* `frontend/Dockerfile`, `frontend/nginx.conf`

### Backup Plan (Wajib Sebelum Eksekusi SEC-3)
1. `pg_dump -Fc` dari `pos_cafe_resto` + verifikasi `sha256sum` & `pg_restore --list`.
2. Simpan daftar role & grants (`\du+`, `\dp`) ke file backup di `/home/rama/backups/pos-sec3-<timestamp>/`.
3. Tag image rollback: `pos-backend:pre-sec3` dan `pos-frontend:pre-sec3`.
4. Backup `docker-compose.yml` dan `docker-compose.gowa.sandbox.yml`.

### Urutan Uji SEC-3
1. Clone DB terisolasi `pos_sec3_migtest` → jalankan SQL `pos_migrator`/`pos_user` + `cargo test --lib --locked` + uji negatif DDL `pos_user` + regression suite.
2. Terapkan rate limiting & uji `429` + `Retry-After` di stack terisolasi.
3. Hardening `pos-gowa-sandbox` (Opsi A/B) → verifikasi `healthy`, `Restarts=0`, `401` unauthenticated, tanpa pairing/kirim pesan.
4. Hardening `pos-frontend` (Opsi A/B) → verifikasi `healthy`, login, dashboard, SSE stream.
5. Setelah semua PASS di lingkungan terisolasi, baru ajukan persetujuan penerapan ke stack sandbox aktif.

---

**STOP — SEC-2 adalah tahap perencanaan saja. Silakan tinjau & beri persetujuan (termasuk pilihan Opsi A/B untuk `POS-SEC-002` dan `POS-SEC-004`) sebelum memulai PHASE SEC-3.**
