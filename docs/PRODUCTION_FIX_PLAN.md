# Panduan Perbaikan Menuju Production — Reverside POS

Dokumen ini berisi daftar perbaikan yang **sudah selesai dikerjakan** beserta panduan **langkah demi langkah** untuk hal-hal yang masih perlu diselesaikan sebelum aplikasi beroperasi penuh di lingkungan produksi.

---

## Bagian A — Yang Sudah Diperbaiki

1. **Build Installer Windows (Tauri v2) — Signing Key Fallback**
   - File: `.github/workflows/build-windows.yml`
   - Menambahkan step `Check Tauri updater signing key` agar build tidak gagal setelah compile ~5 menit jika secret `TAURI_SIGNING_PRIVATE_KEY` belum diisi atau tidak valid (`Missing comment in secret key`).
2. **First-Run Setup Wizard (Pengganti Akun Demo)**
   - File: `backend/src/routes/auth.rs`, `frontend/src/hooks/useAuth.tsx`, `frontend/src/components/pages/LoginPage.tsx`, `frontend/src/components/pages/LoginPage.test.tsx`
   - Endpoint `GET /api/v1/auth/setup-status` dan `POST /api/v1/auth/setup` (dilindungi rate limiter + `pg_advisory_xact_lock`, otomatis terkunci `HTTP 409` setelah user pertama dibuat).
3. **Form Data Master Saat Database Bersih (Anti-Deadlock)**
   - `frontend/src/components/pages/CatalogPage.tsx`: form **Tambah Kategori Menu** (`POST /categories`) + **Edit Produk Menu** (`PATCH /products/:id`).
   - `frontend/src/components/pages/TablesPage.tsx`: form **Tambah Area Meja** (`POST /dining-areas`).
   - `frontend/src/components/pages/InventoryPage.tsx`: form **Tambah Bahan Baku Baru** (`POST /inventory/ingredients`) dengan dropdown satuan `/inventory/units`.
   - `frontend/src/components/pages/RecipesSuppliersPage.tsx`: form **Tambah / Perbarui Resep Menu** (`POST /recipes`) dan **Tambah Supplier Baru** (`POST /suppliers`).
4. **QRIS Non-Sandbox di Daftar Order**
   - `frontend/src/components/pages/OrdersPage.tsx`: menambahkan tampilan QR Code, countdown, tombol **Cek Status** (`POST /payments/:id/check`), dan **Batalkan QR** (`POST /payments/:id/expire`).
5. **Manajemen User & Error Handling**
   - `frontend/src/components/pages/AdminPages.tsx`: menambahkan modal **Ubah Role** (`PUT /users/:id/roles`) dan **Reset Password** (`POST /users/:id/reset-password`, otomatis mencabut sesi lama) + error banner pada fetch.
   - `frontend/src/components/pages/CustomersMembersPage.tsx` & `PaymentsPage.tsx`: menambahkan `.catch()` / `try-catch` agar error tampil jelas ke pengguna.
6. **Wiring Midtrans di Docker Compose**
   - `docker-compose.yml`: memuat `.env.midtrans` (`required: false`) ke service `backend` agar `PAYMENT_PROVIDER`, `PAYMENT_ENV`, dan `MIDTRANS_*` benar-benar terbaca container saat diaktifkan (sebelumnya selalu jatuh ke `SANDBOX_ADAPTER`).

---

## Bagian B — Checklist Step-by-Step Menuju Production Penuh

### Tahap 1 — Bersihkan Data Demo & Konfigurasi Secret Produksi

1. **Matikan auto-seed demo** di `.env`:
   ```env
   APP_ENV=production
   ENABLE_DEV_SEED=false
   COOKIE_SECURE=true
   ALLOW_LEGACY_SSE_QUERY_TOKEN=false
   VITE_SHOW_DEMO_ACCOUNTS=false
   ```
2. **Ganti seluruh secret default** (backend menerapkan *fail-closed* dan menolak start jika masih memakai nilai default/lemah):
   - `POSTGRES_PASSWORD` (dan cocokkan di `DATABASE_URL`) — minimal acak kuat.
   - `PAYMENT_WEBHOOK_SECRET` — minimal 24 karakter acak.
   - `GOWA_WEBHOOK_SECRET` — minimal 24 karakter acak (jika GOWA aktif).
   - `GOWA_BASIC_AUTH` — format `user:password` dengan password ≥12 karakter.
3. **Pastikan `CORS_ALLOWED_ORIGINS`** hanya berisi domain/origin resmi yang digunakan:
   ```env
   CORS_ALLOWED_ORIGINS=https://pos.domainanda.com,tauri://localhost,http://tauri.localhost,https://tauri.localhost
   ```
4. **Data awal bersih otomatis pada instalasi baru**
   - Data contoh (`Kopi Senja & Kitchen`, area, meja, kategori, menu, modifier, bahan, stok, supplier, resep, customer, member, poin) **sudah dipisahkan** dari `backend/migrations/0002_seed_dev.sql` ke `backend/seeds/dev_demo_data.sql` dan hanya dijalankan saat `ENABLE_DEV_SEED=true`.
   - Saat instalasi baru dengan `ENABLE_DEV_SEED=false`, database otomatis berisi data referensi wajib saja (`outlets` netral `Reverside POS`, `outlet_settings`, `units`, `stations`, `roles`, `permissions`, `role_permissions`) dan langsung menampilkan **Setup Awal Reverside POS**.
   - *Catatan khusus untuk database lama yang pernah menjalankan `0002_seed_dev.sql` versi lama:* jalankan 1 kali perintah SQL berikut agar checksum `_sqlx_migrations` selaras sebelum menjalankan backend terbaru dengan `RUN_MIGRATIONS_ON_STARTUP=true`:
     ```sql
     UPDATE _sqlx_migrations
     SET checksum = decode('321c87c32d7db75d4609f27fd6904f27b54bb02279d7944e6164530ab6ebb71c72defbfeab2f6f96f4c6670887cc8056', 'hex')
     WHERE version = 2;
     ```

---

### Tahap 2 — Server, HTTPS/TLS, & Backup Otomatis

1. **Siapkan server Linux (Ubuntu Server)** dengan Docker Engine & Docker Compose (mini PC khusus di toko atau VPS).
2. **Pasang reverse proxy HTTPS** (Caddy atau Nginx + Certbot) di depan `pos-frontend` (`:3000`) dan `pos-backend` (`:8080`).
   - Pastikan reverse proxy **menimpa header** `X-Real-IP` dan `X-Forwarded-For` agar rate limiter login/pembayaran tidak bisa di-spoof.
   - Jangan ekspos port `5432` (PostgreSQL) maupun `8080` (backend) langsung ke internet publik.
3. **Aktifkan backup otomatis PostgreSQL** setiap hari (simpan ke drive terpisah/cloud):
   ```bash
   # Contoh cron harian pukul 02:00
   0 2 * * * docker exec pos-postgres pg_dump -U pos_user pos_cafe_resto | gzip > /backups/pos_$(date +\%F).sql.gz
   ```
4. **Lakukan uji restore** minimal 1 kali ke database sementara untuk memastikan file backup bisa dipulihkan.

---

### Tahap 3 — Aktifkan Pembayaran Digital Midtrans (QRIS Live)

1. Isi `.env.midtrans` dengan credential dari Dashboard Midtrans:
   - Uji coba dulu:
     ```env
     PAYMENT_PROVIDER=midtrans
     PAYMENT_ENV=sandbox
     MIDTRANS_SANDBOX_SERVER_KEY=SB-Mid-server-...
     MIDTRANS_SANDBOX_CLIENT_KEY=SB-Mid-client-...
     MIDTRANS_HTTP_TIMEOUT_SECONDS=15
     MIDTRANS_PAYMENT_EXPIRY_MINUTES=15
     ```
   - Saat siap live (wajib `APP_ENV=production`):
     ```env
     PAYMENT_PROVIDER=midtrans
     PAYMENT_ENV=production
     MIDTRANS_PRODUCTION_SERVER_KEY=Mid-server-...
     MIDTRANS_PRODUCTION_CLIENT_KEY=Mid-client-...
     ```
2. Restart backend:
   ```bash
   docker compose up -d backend
   ```
3. Daftarkan **Payment Notification URL** di Dashboard Midtrans ke endpoint HTTPS publik:
   ```text
   https://pos.domainanda.com/api/v1/webhooks/midtrans
   ```
4. Lakukan 1 transaksi uji QRIS sampai status otomatis berubah ke `PAID` dan struk terbit.

---

### Tahap 4 — Printer Thermal (ESC/POS) & Auto-Dispatch Tiket

**Sudah selesai untuk printer LAN ESC/POS (`backend/src/services/printing.rs`):**
- Formatter byte ESC/POS untuk **Test Print**, **Tiket Dapur/Bar (`TICKET`)**, dan **Struk Pembayaran (`RECEIPT`)** (lebar 58mm/80mm, auto-cut `GS V 66 0`, pembuka laci kasir `ESC p` khusus `CASH`, dan sanitasi karakter kontrol anti-injeksi).
- Auto-dispatch `print_jobs` di dalam transaksi `submit_order_and_route_tx` (tiket `KITCHEN`/`BAR`) dan `finalize_verified_payment_tx` (struk `CASHIER`) + fallback otomatis dari `SLAVE` ke `MASTER` jika `SLAVE` gagal dijangkau.
- Background dispatcher LAN (`dispatch_pending_lan_print_jobs`) dengan validasi target anti-SSRF dan timeout TCP ketat (2s connect / 3s write).
- Endpoint `POST /printers/:id/test` kini mengirim byte ESC/POS nyata ke printer LAN.

**Opsional tersisa (untuk printer USB lokal tanpa LAN):**
- Tambahkan command Rust raw-print di `frontend/src-tauri/src/main.rs` untuk mengirim job `QUEUED` bertipe `USB`/`BLUETOOTH` langsung dari PC kasir Windows (menggantikan dialog `window.print()`).

---

### Tahap 5 — WhatsApp Gateway (GOWA) Live

Saat ini `backend/src/routes/integrations.rs` masih mengunci `sandbox_mode: false` (`HTTP 403`).

1. Jalankan uji pairing & `message.ack` nyata di lingkungan sandbox ke 1 nomor berotorisasi.
2. Pastikan mekanisme **consent & opt-out pelanggan** sudah aktif di alur notifikasi.
3. Setelah terverifikasi, buka pembatasan `sandbox_mode = false` di `backend/src/routes/integrations.rs` melalui PR/review terpisah.
4. Pastikan `GOWA_BASE_URL`, `GOWA_BASIC_AUTH`, dan `GOWA_WEBHOOK_SECRET` menggunakan secret kuat di `.env.gowa` (`chmod 600`).

---

### Tahap 6 — Installer Windows Desktop (`.exe` / `.msi`) & Auto-Updater

1. **Aktifkan Auto-Updater signed:**
   - Pastikan GitHub Secret **`TAURI_SIGNING_PRIVATE_KEY`** berisi **seluruh isi file `.key`** (termasuk baris `untrusted comment: ...`) pasangan dari `plugins.updater.pubkey` di `frontend/src-tauri/tauri.conf.json`.
   - Isi `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` bila private key memakai password.
   - Jika keypair lama hilang, generate baru dengan `npx @tauri-apps/cli@2 signer generate -w ~/.tauri/reverside-pos.key`, perbarui `pubkey` di `tauri.conf.json`, lalu simpan private key ke GitHub Secrets.
2. **Arahkan `api_base_url`** saat menjalankan workflow **Build Windows Desktop (Tauri)** ke domain HTTPS produksi (`https://pos.domainanda.com`) atau IP LAN server toko (`http://192.168.x.x:8080`).
   - *Catatan:* jika memakai HTTP di IP VPN/LAN `10.*` atau `172.16–31.*`, tambahkan rentang tersebut pada `app.security.csp.connect-src` di `frontend/src-tauri/tauri.conf.json` (lebih disarankan tetap memakai `https://`).
3. **(Opsional)** Gunakan Windows Code-Signing Certificate untuk menghilangkan peringatan SmartScreen saat instalasi di PC kasir.

---

### Tahap 7 — Kelengkapan Fitur Operasional Harian (Selesai)

- **Edit & Hapus Master Data:** Kategori, Produk, Area Meja, Meja, Bahan Baku, dan Supplier (seluruhnya dilengkapi proteksi relasi/soft-delete agar riwayat transaksi tetap utuh).
- **Modifier Group & Option:** buat/hapus grup modifier beserta opsi & tambahan harga di `CatalogPage.tsx`, dan pasangkan ke menu (`PUT /products/:id/modifiers`).
- **Aksi Order Berjalan (`OrdersPage.tsx`):** tambah item satuan, kirim item `PENDING` ke dapur/bar, batalkan item satuan dengan alasan wajib, dan tukar poin member (`POST /orders/:id/redeem-points`).
- **Adjust Poin Member (`CustomersMembersPage.tsx`):** form penyesuaian saldo poin manual (`POST /members/:id/adjust`) dengan alasan wajib & refresh buku besar otomatis.

---

## Ringkasan Verifikasi Akhir Sebelum Go-Live

- [ ] `APP_ENV=production`, `ENABLE_DEV_SEED=false`, `COOKIE_SECURE=true` aktif.
- [ ] Seluruh secret default diganti & `.env*` tidak masuk Git.
- [ ] HTTPS aktif & port `5432` tidak terbuka ke publik.
- [ ] Backup otomatis harian & uji restore berhasil.
- [ ] Midtrans webhook HTTPS terverifikasi (1 transaksi nyata).
- [ ] Printer thermal teruji cetak struk + tiket dapur/bar.
- [ ] Akun `SUPER_ADMIN`, `CASHIER`, `WAITER`, `KITCHEN`, `BAR` asli sudah dibuat & diuji login.
