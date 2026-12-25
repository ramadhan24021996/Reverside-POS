<div align="center">

<img src="docs/assets/reverside-logo.png" alt="Logo Reverside POS" width="110" />

# Reverside POS

**Sistem Point of Sale (POS) Modern untuk Kafe & Restoran**

Aplikasi POS *full-stack* siap multi-outlet yang dibangun dengan **Rust/Axum**, **React 18**, **PostgreSQL 16**, dan **Tauri v2 Desktop**.

![Rust](https://img.shields.io/badge/Backend-Rust%20%2F%20Axum-orange?style=flat-square&logo=rust)
![React](https://img.shields.io/badge/Frontend-React%2018%20%2B%20TypeScript-3178C6?style=flat-square&logo=react)
![PostgreSQL](https://img.shields.io/badge/Database-PostgreSQL%2016-336791?style=flat-square&logo=postgresql)
![Tauri](https://img.shields.io/badge/Desktop-Tauri%20v2-FFC131?style=flat-square&logo=tauri)
![Docker](https://img.shields.io/badge/Deploy-Docker%20Compose-2496ED?style=flat-square&logo=docker)
![Status](https://img.shields.io/badge/Status-Siap%20Uji%20Produksi-brightgreen?style=flat-square)

</div>

> **Catatan Integrasi:** Pembayaran elektronik (**QRIS / Midtrans Core API v2**) dan notifikasi WhatsApp (**GOWA v10.7.0**) berjalan aman di **Mode Sandbox** secara bawaan. Mode `sandbox` WhatsApp tetap terkunci sampai proses pairing & verifikasi *opt-out* selesai dilakukan.

---

## ✨ Fitur Utama

| Modul | Kemampuan |
|---|---|
| **POS Kasir & Keranjang** | Pencarian menu cepat, modifier (ukuran, gula, topping), `DINE_IN` (kunci meja), `TAKEAWAY`, dan `ONLINE` (`Web`, `GoFood`, `GrabFood`, `ShopeeFood`, `WhatsApp` + referensi order eksternal) |
| **Setup Awal Otomatis** | Saat database masih bersih (`ENABLE_DEV_SEED=false`), layar **Setup Awal** otomatis muncul untuk membuat identitas toko & akun `SUPER_ADMIN` pertama, lalu terkunci otomatis (`HTTP 409`) |
| **Layar Dapur & Bar (KDS / BDS)** | Routing tiket *real-time* melalui Server-Sent Events (SSE) terisolasi per `outlet_id` dengan tiket sekali pakai, menampilkan channel, `Ref:` online (bila ada), dan nama pembuat order |
| **Pembayaran & Rekonsiliasi** | Perhitungan desimal presisi (`rust_decimal`), pembayaran `CASH` idempoten (*reuse* key saat retry), `QRIS` Midtrans Core API v2, cek status / batalkan QR, verifikasi webhook SHA-512 *constant-time*, refund penuh/parsial, *blind cash count* tutup shift, serta struk *immutable* dengan nama kasir, channel, dan `Ref:` |
| **Inventori, Resep & Master Data** | CRUD lengkap (edit/hapus dengan soft-delete & proteksi relasi) untuk Kategori, Produk, Modifier Group/Option, Area, Meja, Bahan Baku, dan Supplier; resep/HPP, opname stok, dan peringatan stok menipis |
| **Printer Thermal ESC/POS** | Format struk & tiket dapur/bar (58mm/80mm, *auto-cut*, pembuka laci kasir khusus `CASH`, channel, `Ref:`, nama staf, jam WIB tanpa UUID), antrean otomatis (`print_jobs`), validasi anti-SSRF LAN, edit/hapus printer, dan *failover* otomatis `SLAVE → MASTER` |
| **Multi-Outlet & Branding Dinamis** | Seluruh query, audit log, outbox, dan stream SSE terisolasi per `outlet_id`; laporan konsisten WIB (`Asia/Jakarta`); nama toko & telepon di **Pengaturan → Identitas Outlet** tampil langsung di sidebar di bawah **Reverside POS** |
| **Pengalaman Pengguna Modern** | Mode **Terang / Gelap**, sidebar dapat dilipat, animasi umpan balik transaksi (`ActionFeedbackOverlay`), dan tampilan responsif |
| **Aplikasi Desktop (Tauri v2)** | Installer ringan (`.exe`/`.msi`, `.deb`, `.rpm`, `.AppImage`), tombol **Pengaturan Server** langsung di layar login (tanpa rebuild saat ganti domain/IP), dan dukungan *auto-updater* bertanda tangan |
| **Keamanan & Keandalan** | Hash password Argon2id, sesi berbasis database, RBAC 8 role, validasi produksi *fail-closed*, *rate limiting* login/admin/pembayaran, *transactional outbox*, dan container backend terhardening (`cap_drop: [ALL]`, `read_only: true`) |

---

## 🖥 Tampilan Dashboard

**Dashboard Operasional — Mode Terang**
![Dashboard Reverside POS Mode Terang](docs/assets/dashboard-light.png)

**Dashboard Operasional — Mode Gelap**
![Dashboard Reverside POS Mode Gelap](docs/assets/dashboard-dark.png)

**POS Kasir / Order — Multi-Channel (`DINE_IN` · `TAKEAWAY` · `ONLINE`)**
![POS Kasir Reverside POS Online Order](docs/assets/pos-cashier-online.png)

### Ringkasan Menu & Role

| Grup | Menu | Fungsi Utama | Role Utama |
|---|---|---|---|
| **Ringkasan** | **Dashboard** | KPI omzet hari ini, order aktif, okupansi meja, stok menipis, antrean KDS/BDS, ringkasan pembayaran, dan produk terlaris (auto-refresh SSE). | `SUPER_ADMIN`, `OWNER`, `MANAGER` |
| **Operasional Depan** | **POS Kasir / Order** | Pencarian menu, filter kategori, modifier, catatan item, 3 tipe order (`DINE_IN`, `TAKEAWAY`, `ONLINE`), checkout `CASH` / `QRIS`. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `CASHIER`, `WAITER` |
| | **Daftar Order** | Filter status, tambah/batal item satuan (dengan alasan wajib), kirim item ke dapur/bar, diskon teraudit, *redeem* poin member, cek/batalkan QRIS, dan pelunasan. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `CASHIER`, `WAITER` |
| | **Meja & Area** | Tambah/edit/hapus area dan meja, ubah status meja, serta pindah order antar meja. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `WAITER` |
| | **Pelanggan** | Direktori pelanggan (nama, nomor telepon, email, persetujuan notifikasi, catatan). | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `CASHIER`, `WAITER` |
| **Persiapan** | **Kitchen Display (KDS)** | Antrean makanan *real-time*; ubah status (`QUEUED → PREPARING → READY`). | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `KITCHEN` |
| | **Bar Display (BDS)** | Antrean minuman *real-time* untuk station `BAR`. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `BAR` |
| **Katalog** | **Menu & Modifier** | Tambah/edit/hapus kategori & produk, kelola Modifier Group/Option, dan pasangkan modifier ke produk. | `SUPER_ADMIN`, `OWNER`, `MANAGER` |
| | **Resep & HPP** | Kelola resep berversi (BOM) per produk dengan estimasi HPP dan integrasi pengurangan stok otomatis. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `INVENTORY` |
| **Keuangan** | **Pembayaran** | Riwayat transaksi `CASH` & elektronik (`QRIS`/`DEBIT`/`CREDIT`), cek status, kedaluwarsa manual, dan refund parsial/penuh. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `CASHIER` |
| | **Shift Kasir** | Buka shift, catat kas masuk/keluar, tutup shift dengan selisih kas, dan persetujuan manager. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `CASHIER` |
| | **Struk** | Arsip struk *immutable* (CSS thermal `58mm`/`80mm`) dengan penghitung & alasan cetak ulang. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `CASHIER` |
| **Inventori** | **Stok & Mutasi** | Tambah/edit/hapus bahan baku, satuan, saldo stok, penyesuaian manual, peringatan stok menipis, dan opname. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `INVENTORY` |
| | **Supplier & PO** | Tambah/edit/hapus supplier dan catat penerimaan pembelian untuk menambah stok otomatis. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `INVENTORY` |
| **Loyalitas & Laporan** | **Member & Poin** | Daftar member, lihat buku besar poin (*earn/redeem*), dan penyesuaian (*adjust*) poin manual dengan alasan wajib. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `CASHIER` |
| | **Laporan** | Laporan penjualan, performa menu, rincian metode bayar, dan void/refund. | `SUPER_ADMIN`, `OWNER`, `MANAGER` |
| **Administrasi** | **User & Role** | Tambah user, ubah role (RBAC 8 role), nonaktifkan akun, dan reset password (mencabut sesi lama otomatis). | `SUPER_ADMIN`, `OWNER` |
| | **Audit Log** | Jejak audit permanen untuk login, diskon, pembatalan, refund, cetak ulang, persetujuan shift, dan perubahan pengaturan. | `SUPER_ADMIN`, `OWNER`, `MANAGER` |
| | **WhatsApp Gateway** | Status sandbox GOWA, konfigurasi perangkat, event notifikasi, uji kirim, log pengiriman, dan retry *dead-letter*. | `SUPER_ADMIN`, `OWNER`, `MANAGER` *(baca)* |
| | **Printer Hub** | Atur **1 printer `MASTER`** (struk kasir & failover) dan beberapa printer **`SLAVE`** (`KITCHEN`, `BAR`, `CHECKER`), `LAN` (`IP:9100`) / `USB`, lebar `58mm`/`80mm`, *auto-cut*, cash drawer, `Test Print`, dan riwayat print job. | `SUPER_ADMIN`, `OWNER` |
| | **Pengaturan** | Ubah **Identitas Outlet**, **PPN/Service Charge**, pemicu pengurangan stok (`PAYMENT_SUCCEEDED` / `ORDER_SUBMITTED`), dan kebijakan stok minus (`WARN` / `BLOCK` / `ALLOW`). | `SUPER_ADMIN`, `OWNER` |

---

## 🔁 Setup Multi-Perangkat (`MASTER`–`SLAVE`) & Printer Hub

```mermaid
flowchart LR
    S1["Tablet / PC SLAVE (Kasir 2)"] -->|WiFi / LAN / HTTPS| M["Server / PC MASTER"]
    S2["HP / Tablet SLAVE (Waiter)"] -->|WiFi / LAN / HTTPS| M
    S3["Layar SLAVE (KDS Dapur)"] -->|WiFi / LAN / HTTPS| M
    S4["Layar SLAVE (BDS Bar)"] -->|WiFi / LAN / HTTPS| M
    M --> API["pos-backend (:8080)"]
    M --> WEB["pos-frontend (:3000)"]
    API --> DB["PostgreSQL 16 (Internal, Port 5432 Tertutup)"]
    API --> PM["Printer MASTER (Kasir / Failover)"]
    API --> PS["Printer SLAVE (Dapur / Bar / Checker)"]
```

- **1 Perangkat (Standalone):** jalankan backend di PC utama, buka aplikasi desktop Reverside POS (Tauri), dan atur printer melalui menu **Printer Hub**.
- **Multi-Perangkat di LAN:** perangkat lain (`Kasir 2`, `Waiter`, `KDS`, `BDS`) **tidak perlu Docker atau database lokal** — cukup buka browser ke `http://IP_SERVER:3000` atau gunakan aplikasi `.exe`/`.msi` lalu arahkan lewat tombol **Pengaturan Server** di layar login.
- **Failover Printer:** bila printer `SLAVE` (`KITCHEN`/`BAR`/`CHECKER`) gagal dijangkau, job cetak otomatis dialihkan ke printer `MASTER` jika opsi `fallback_to_master` aktif.

---

## 🏗 Arsitektur Sistem

```mermaid
flowchart LR
    Client["Browser / Tauri v2 Desktop"] -->|HTTPS / REST + SSE| Caddy["Caddy HTTPS (Opsional Production)"]
    Caddy --> FE["Nginx / React 18 SPA"]
    FE -->|Proxy /api/v1| BE["POS Backend (Rust / Axum)"]
    BE --> PG["PostgreSQL 16 (Jaringan Internal)"]
    BE -->|Transactional Outbox| Worker["Notification Worker"]
    Worker -->|HTTP Internal| GOWA["GOWA v10.7.0 (SQLite Terisolasi)"]
    BE -->|Core API v2| Midtrans["Midtrans QRIS"]
    Midtrans -->|Webhook SHA-512| BE
```

---

## 🛠 Teknologi

- **Backend:** Rust, Axum 0.7, Tokio, SQLx 0.8, `rust_decimal`, Argon2id, Tracing
- **Frontend:** React 18, TypeScript, Vite, Tailwind CSS (Atomic Design)
- **Desktop:** Tauri v2 (`tauri-plugin-updater`, `tauri-plugin-process`)
- **Database:** PostgreSQL 16 (`postgres:16-alpine`), migrasi otomatis SQLx non-destruktif
- **Reverse Proxy Production:** Caddy 2 (HTTPS Let's Encrypt otomatis)
- **Testing:** Cargo unit tests (`53`), Vitest + Testing Library (`15`), Playwright E2E (`3`)

---

## 🚀 Instalasi Cepat

### Opsi 1 — Production Online (1 File Konfigurasi `reverside.conf`)

Cocok untuk **VPS Ubuntu** atau server Linux agar bisa diakses dari mana saja lewat HTTPS:

```bash
git clone https://github.com/ramadhan24021996/Reverside-POS.git
cd Reverside-POS
cp reverside.conf.example reverside.conf
nano reverside.conf    # cukup isi DOMAIN=pos.namatoko.com (Midtrans/GOWA opsional)
bash setup-prod.sh
```

Script `setup-prod.sh` otomatis:
- Membuat network Docker `pos_gowa_internal` jika belum ada.
- Menghasilkan `.env`, `.env.gowa`, dan `.env.midtrans` (mode `600`) dengan secret acak kuat (`APP_ENV=production`, `ENABLE_DEV_SEED=false`, `COOKIE_SECURE=true`).
- Menjalankan Docker Compose + **Caddy HTTPS otomatis** (SSL Let's Encrypt) jika `DOMAIN` diisi.
- Memasang cron backup harian PostgreSQL (`scripts/backup_postgres.sh`).
- Menampilkan layar **Setup Awal** saat pertama kali dibuka di `https://pos.namatoko.com` untuk membuat nama toko dan akun Super Admin pertama.

> **Jika memakai Mini PC di toko (tanpa IP publik):** biarkan `DOMAIN` kosong di `reverside.conf`, lalu hubungkan `http://127.0.0.1:3000` menggunakan **Cloudflare Tunnel** agar tetap bisa diakses dari luar toko dan printer LAN tetap terhubung langsung.

### Opsi 2 — Lokal / Development

**Linux / macOS:**
```bash
git clone https://github.com/ramadhan24021996/Reverside-POS.git
cd Reverside-POS
chmod +x setup.sh && ./setup.sh
```

**Windows (Docker Desktop + WSL 2, lewat PowerShell):**
```powershell
git clone https://github.com/ramadhan24021996/Reverside-POS.git
cd Reverside-POS
.\setup.ps1
```

> **Catatan data demo:** Data contoh (`Kopi Senja & Kitchen`, menu, meja, stok, member) telah dipisahkan ke `backend/seeds/dev_demo_data.sql` dan **hanya dimuat jika `ENABLE_DEV_SEED=true`**. Pada instalasi produksi (`ENABLE_DEV_SEED=false`), database dimulai bersih hanya dengan data referensi wajib (role, permission, satuan, station).

### Endpoint Layanan
| Layanan | URL Lokal |
|---|---|
| Frontend Web | `http://localhost:3000` |
| Backend API | `http://localhost:8080/api/v1` |
| Health Check | `http://localhost:8080/health` |
| Readiness Check | `http://localhost:8080/ready` |

---

## 🖥 Aplikasi Desktop (Tauri v2) & Akses dari HP/Tablet

### Unduh Installer Windows (`.exe` / `.msi`)
[![Unduh Installer Windows](https://img.shields.io/badge/Unduh-Installer%20Windows%20(.exe%20%2F%20.msi)-0078D6?style=for-the-badge&logo=windows)](https://github.com/ramadhan24021996/Reverside-POS/releases/latest)

### Build Installer Windows via GitHub Actions *(Direkomendasikan)*
Tidak perlu install Rust atau Visual Studio di PC Anda:
1. Buka tab **Actions** di repo GitHub.
2. Pilih **Build Windows Desktop (Tauri)** → **Run workflow**.
3. Isi `api_base_url` (opsional, misalnya `https://pos.namatoko.com` atau `http://192.168.1.10:8080`) dan `release_tag` (opsional, mis. `v1.0.0`) untuk menerbitkan ke **Releases**.
4. Unduh `.exe` (NSIS) atau `.msi` dari **Releases** atau artifact workflow.

### Mengubah Alamat Server Tanpa Rebuild
Di layar login aplikasi Windows (`.exe`/`.msi`), klik tombol **Pengaturan Server**, masukkan alamat server (mis. `https://pos.namatoko.com` atau `http://192.168.1.10:8080`), klik **Tes Koneksi**, lalu **Simpan**.

### Akses dari HP / Tablet (Android & iPhone)
- **Di jaringan WiFi toko:** buka `http://IP_SERVER:3000` (pastikan `FRONTEND_BIND=0.0.0.0` dan IP server masuk di `CORS_ALLOWED_ORIGINS`).
- **Dari mana saja:** buka `https://pos.namatoko.com` dari browser HP, lalu pilih **Tambahkan ke Layar Utama** (*Add to Home Screen*).

Panduan lengkap desktop & *auto-updater* ada di [docs/TAURI_DESKTOP_BUILD.md](docs/TAURI_DESKTOP_BUILD.md).

---

## 👤 Akun Demo (Khusus Development)

Hanya aktif saat **`ENABLE_DEV_SEED=true`**. Password default semua akun demo: **`demo1234`**.

> ⚠️ **Peringatan Keamanan:** Untuk production, gunakan `ENABLE_DEV_SEED=false` dan buat akun asli melalui layar **Setup Awal**.

| Username | Role | Cakupan |
|---|---|---|
| `admin` | `SUPER_ADMIN` | Administrasi sistem penuh |
| `owner` | `OWNER` | Dashboard, laporan, pengaturan outlet, integrasi |
| `manager` | `MANAGER` | Operasional harian, refund, persetujuan shift |
| `kasir` | `CASHIER` | POS checkout, pembayaran, shift, struk |
| `waiter` | `WAITER` | Meja dan order dine-in |
| `kitchen` | `KITCHEN` | Kitchen Display System (KDS) |
| `bar` | `BAR` | Bar Display System (BDS) |
| `inventory` | `INVENTORY` | Bahan baku, opname, supplier, resep |

---

## 🧪 Pengujian & Verifikasi

```bash
# Unit test backend Rust (locked)
docker run --rm -v "$(pwd)/backend:/app" -w /app rust:bookworm cargo test --lib --locked

# Unit test & typecheck frontend
cd frontend
npm test
npx tsc --noEmit

# E2E browser test (Playwright Chromium)
cd frontend
npx playwright test
```

| Suite Pengujian | Hasil Terverifikasi |
|---|---|
| Unit test Rust (`cargo test --lib --locked`) | `53 / 53 LULUS` |
| Unit & komponen Frontend (Vitest + Testing Library) | `15 / 15 LULUS` |
| Live API & Nginx Proxy Smoke Test | `11 / 11 LULUS` |
| E2E Browser (Playwright Chromium) | `3 / 3 LULUS` |

---

## 📂 Struktur Proyek

```text
Reverside-POS/
├── backend/                  # API Rust/Axum, service printing, migrasi SQLx
│   ├── migrations/           # Skema & data referensi wajib (tanpa data demo)
│   └── seeds/                # dev_demo_data.sql (hanya saat ENABLE_DEV_SEED=true)
├── frontend/                 # React 18 SPA (Atomic Design) + Vitest + Playwright
│   └── src-tauri/            # Wrapper desktop Tauri v2 & plugin updater
├── .github/workflows/        # CI build installer Windows Tauri
├── scripts/                  # Script monitor & utilitas operasional
├── docs/                     # Dokumentasi arsitektur, keamanan, & panduan production
├── reverside.conf.example    # Template konfigurasi tunggal production
├── .env.staging.example      # Template environment staging terisolasi
├── setup-prod.sh             # Script auto-setup production (Linux/VPS)
├── Caddyfile                 # Reverse proxy HTTPS otomatis (Let's Encrypt)
├── Caddyfile.staging         # Reverse proxy Caddy untuk stack staging
├── docker-compose.yml        # Stack utama (postgres, backend, frontend)
├── docker-compose.prod.yml   # Override production (Caddy HTTPS + GOWA guard)
└── docker-compose.staging.yml # Stack staging terisolasi
```

---

## 📚 Indeks Dokumentasi

- **Laporan Audit Keamanan Mendalam:** [docs/DEEP_SECURITY_AUDIT_REPORT.md](docs/DEEP_SECURITY_AUDIT_REPORT.md)
- **Panduan Perbaikan Production:** [docs/PRODUCTION_FIX_PLAN.md](docs/PRODUCTION_FIX_PLAN.md)
- **Laporan Kesiapan Production:** [docs/PRODUCTION_READINESS.md](docs/PRODUCTION_READINESS.md)
- **Arsitektur & Tech Stack:** [docs/02-architecture-and-stack.md](docs/02-architecture-and-stack.md) · [docs/04-api-and-database-mapping.md](docs/04-api-and-database-mapping.md)
- **Panduan Build Desktop Tauri:** [docs/TAURI_DESKTOP_BUILD.md](docs/TAURI_DESKTOP_BUILD.md)
- **Keamanan & Risiko:** [docs/06-risk-register-and-decisions.md](docs/06-risk-register-and-decisions.md)

---

## 🔒 Keamanan

- Seluruh secret (`.env*`, `reverside.conf`), *private signing key*, dan *backup dump* dikecualikan secara ketat melalui `.gitignore`.
- Konfigurasi produksi menerapkan prinsip *fail-closed* — backend menolak berjalan jika masih menggunakan password/secret default atau `ENABLE_DEV_SEED=true` pada `APP_ENV=production`.

---

<div align="center">
  <sub>Dibangun dengan fokus pada integritas transaksi, keamanan, dan keandalan operasional.</sub>
</div>
