<div align="center">

<img src="docs/assets/reverside-logo.png" alt="Logo Reverside POS" width="110" />

# Reverside POS

**Sistem Point of Sale (POS) Multi-Outlet untuk Kafe & Restoran**

Dibangun dengan **Rust/Axum**, **React 18**, **PostgreSQL 16**, dan **Tauri v2 Desktop**.

![Rust](https://img.shields.io/badge/Backend-Rust%20%2F%20Axum-orange?style=flat-square&logo=rust)
![React](https://img.shields.io/badge/Frontend-React%2018%20%2B%20TypeScript-3178C6?style=flat-square&logo=react)
![PostgreSQL](https://img.shields.io/badge/Database-PostgreSQL%2016-336791?style=flat-square&logo=postgresql)
![Tauri](https://img.shields.io/badge/Desktop-Tauri%20v2-FFC131?style=flat-square&logo=tauri)
![Docker](https://img.shields.io/badge/Deploy-Docker%20Compose-2496ED?style=flat-square&logo=docker)
![License](https://img.shields.io/badge/Lisensi-MIT-blue?style=flat-square)

</div>

> **Catatan Integrasi:** Pembayaran elektronik (**QRIS / Midtrans Core API v2**) dan notifikasi WhatsApp (**GOWA v10.7.0**) berjalan pada **Mode Sandbox** secara bawaan hingga kredensial produksi diaktifkan.

---

## Fitur Utama

| Modul | Kemampuan |
|---|---|
| **POS Kasir & Keranjang** | Pencarian menu cepat, modifier (ukuran, gula, topping), `DINE_IN` (kunci meja), `TAKEAWAY`, dan `ONLINE` (`Web`, `GoFood`, `GrabFood`, `ShopeeFood`, `WhatsApp` beserta referensi order eksternal) |
| **Setup Awal Otomatis** | Pada database kosong (`ENABLE_DEV_SEED=false`), wizard **Setup Awal** membuat identitas outlet dan akun `SUPER_ADMIN` pertama, lalu mengunci endpoint setup secara permanen (`HTTP 409`) |
| **Layar Dapur & Bar (KDS / BDS)** | Distribusi tiket *real-time* melalui Server-Sent Events (SSE) terisolasi per `outlet_id` dengan tiket sekali pakai, menampilkan channel, referensi order online, dan nama staf |
| **Pembayaran & Rekonsiliasi** | Kalkulasi presisi desimal (`rust_decimal`), pembayaran `CASH` idempoten, `QRIS` Midtrans Core API v2, cek status / kedaluwarsa QR, verifikasi webhook SHA-512 *constant-time*, refund penuh/parsial, *blind cash count* tutup shift, dan struk *immutable* |
| **Email Native SMTP** | Pengiriman struk digital langsung dari backend Rust (`lettre` + `rustls`, tanpa OpenSSL) dengan konfigurasi lewat UI **Pengaturan → Email SMTP** atau fallback `.env` (`SMTP_*`), mendukung `STARTTLS`/`TLS`/`NONE` dan uji kirim email |
| **Inventori, Resep & Master Data** | CRUD lengkap (*soft-delete* & proteksi relasi) untuk Kategori, Produk, Modifier Group/Option, Area, Meja, Bahan Baku, dan Supplier; resep/HPP berversi, opname stok, dan peringatan stok menipis |
| **Printer Thermal ESC/POS** | Format struk dan tiket dapur/bar (`58mm`/`80mm`, *auto-cut*, pembuka laci kasir khusus `CASH`, jam WIB tanpa UUID internal), antrean `print_jobs`, validasi anti-SSRF LAN, dan *failover* otomatis `SLAVE → MASTER` |
| **Multi-Outlet & Branding Dinamis** | Seluruh query, audit log, outbox, dan stream SSE terisolasi per `outlet_id`; pelaporan konsisten zona waktu `Asia/Jakarta` (WIB); nama dan telepon outlet tampil dinamis pada sidebar |
| **Aplikasi Desktop (Tauri v2)** | Installer Windows all-in-one (`.exe`/`.msi` mem-bundle `pos-backend.exe` dan PostgreSQL 16 Portable tanpa Docker/WSL) maupun mode klien; mendukung peralihan **Server Lokal / Klien**, opsi **LAN / VPN**, dan *auto-updater* bertanda tangan |
| **Keamanan & Keandalan** | Hash password Argon2id, sesi berbasis database, RBAC 8 role, validasi produksi *fail-closed*, *rate limiting* berlapis, *transactional outbox*, dan container backend terhardening (`cap_drop: [ALL]`, `read_only: true`) |

---

## Tampilan Aplikasi

**Dashboard Operasional — Mode Terang**
![Dashboard Reverside POS Mode Terang](docs/assets/dashboard-light.png)

**Dashboard Operasional — Mode Gelap**
![Dashboard Reverside POS Mode Gelap](docs/assets/dashboard-dark.png)

**POS Kasir / Order — Multi-Channel (`DINE_IN` · `TAKEAWAY` · `ONLINE`)**
![POS Kasir Reverside POS Online Order](docs/assets/pos-cashier-online.png)

### Ringkasan Modul & Akses

| Grup | Menu | Fungsi Utama | Role |
|---|---|---|---|
| **Ringkasan** | **Dashboard** | KPI omzet harian, order aktif, okupansi meja, stok menipis, antrean KDS/BDS, ringkasan pembayaran, dan produk terlaris | `SUPER_ADMIN`, `OWNER`, `MANAGER` |
| **Operasional Depan** | **POS Kasir / Order** | Katalog menu, filter kategori, modifier, catatan item, order `DINE_IN` / `TAKEAWAY` / `ONLINE`, checkout `CASH` / `QRIS` | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `CASHIER`, `WAITER` |
| | **Daftar Order** | Filter status, tambah/batal item satuan beralasan wajib, kirim ke dapur/bar, diskon teraudit, *redeem* poin, cek/batalkan QRIS, pelunasan | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `CASHIER`, `WAITER` |
| | **Meja & Area** | Kelola area dan meja, ubah status meja, serta pindah order antar meja | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `WAITER` |
| | **Pelanggan** | Direktori pelanggan, kontak, persetujuan notifikasi, dan catatan | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `CASHIER`, `WAITER` |
| **Persiapan** | **Kitchen Display (KDS)** | Antrean makanan *real-time* (`QUEUED → PREPARING → READY`) | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `KITCHEN` |
| | **Bar Display (BDS)** | Antrean minuman *real-time* untuk station `BAR` | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `BAR` |
| **Katalog** | **Menu & Modifier** | CRUD kategori, produk, Modifier Group/Option, dan pemetaan modifier ke produk | `SUPER_ADMIN`, `OWNER`, `MANAGER` |
| | **Resep & HPP** | Resep berversi (BOM) per produk dengan estimasi HPP dan pemotongan stok otomatis | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `INVENTORY` |
| **Keuangan** | **Pembayaran** | Riwayat transaksi `CASH` & elektronik, cek status, kedaluwarsa manual, dan refund parsial/penuh | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `CASHIER` |
| | **Shift Kasir** | Buka shift, kas masuk/keluar, *blind cash count* tutup shift, dan persetujuan manager | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `CASHIER` |
| | **Struk** | Arsip struk *immutable* (`58mm`/`80mm`), cetak ulang teraudit, dan kirim struk via email | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `CASHIER` |
| **Inventori** | **Stok & Mutasi** | CRUD bahan baku, satuan, saldo stok, penyesuaian manual, peringatan stok minimum, dan opname | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `INVENTORY` |
| | **Supplier & PO** | CRUD supplier dan penerimaan barang untuk penambahan stok otomatis | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `INVENTORY` |
| **Loyalitas & Laporan** | **Member & Poin** | Manajemen member, buku besar poin (*earn/redeem*), dan penyesuaian poin beralasan wajib | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `CASHIER` |
| | **Laporan** | Laporan penjualan, performa menu, rincian metode bayar, dan void/refund | `SUPER_ADMIN`, `OWNER`, `MANAGER` |
| **Administrasi** | **User & Role** | Manajemen akun, RBAC 8 role, aktivasi/nonaktivasi, dan reset password (mencabut sesi aktif) | `SUPER_ADMIN`, `OWNER` |
| | **Audit Log** | Jejak audit permanen atas login, diskon, void, refund, cetak ulang, shift, dan perubahan konfigurasi | `SUPER_ADMIN`, `OWNER`, `MANAGER` |
| | **WhatsApp Gateway** | Status sandbox GOWA, konfigurasi perangkat, event notifikasi, log pengiriman, dan retry *dead-letter* | `SUPER_ADMIN`, `OWNER`, `MANAGER` *(baca)* |
| | **Printer Hub** | Konfigurasi 1 printer `MASTER` dan beberapa `SLAVE` (`KITCHEN`, `BAR`, `CHECKER`), `LAN` (`IP:9100`) / `USB`, `Test Print`, dan riwayat job cetak | `SUPER_ADMIN`, `OWNER` |
| | **Pengaturan** | Identitas outlet, PPN/service charge, kebijakan stok, dan konfigurasi **Email SMTP** beserta uji kirim | `SUPER_ADMIN`, `OWNER` |

---

## Arsitektur Sistem

```mermaid
flowchart LR
    Client["Aplikasi Desktop (Tauri v2 .exe/.msi)"] -->|HTTPS / REST + SSE| Caddy["Caddy HTTPS (Opsional Production / Webhook)"]
    Caddy --> BE["POS Backend (Rust / Axum :8080)"]
    BE --> PG["PostgreSQL 16 (Internal)"]
    BE -->|Transactional Outbox| Worker["Notification Worker"]
    Worker -->|HTTP Internal| GOWA["GOWA v10.7.0 (SQLite Terisolasi)"]
    BE -->|Core API v2| Midtrans["Midtrans QRIS"]
    BE -->|Native SMTP / rustls| SMTP["Server SMTP"]
    Midtrans -->|Webhook SHA-512| BE
```

### Topologi Multi-Perangkat & Printer Hub

```mermaid
flowchart LR
    S1["PC Kasir Utama (Tauri)"] -->|LAN / VPN / HTTPS| M["Server / Mode Server Lokal"]
    S2["PC Kasir 2 / Waiter (Tauri)"] -->|LAN / VPN / HTTPS| M
    S3["Layar Dapur KDS (Tauri)"] -->|LAN / VPN / HTTPS| M
    S4["Layar Bar BDS (Tauri)"] -->|LAN / VPN / HTTPS| M
    M --> API["pos-backend (:8080)"]
    API --> DB["PostgreSQL 16 (Port Tertutup)"]
    API --> PM["Printer MASTER (Kasir / Failover)"]
    API --> PS["Printer SLAVE (Dapur / Bar / Checker)"]
```

- **Standalone (1 PC):** gunakan installer Windows all-in-one; database PostgreSQL 16 Portable (`%LOCALAPPDATA%\ReversidePOS\pgdata`) dan `pos-backend.exe` dikelola otomatis oleh aplikasi desktop.
- **Multi-Perangkat (LAN / VPN):** PC utama mengaktifkan opsi *Izinkan akses LAN / NetBird* (atau menjalankan server Docker dengan `BACKEND_BIND=0.0.0.0`); perangkat lain memilih **Mode Klien (Server Lain)** dan mengarah ke `http://IP_SERVER:8080` atau `https://pos.namatoko.com`.
- **Failover Printer:** apabila printer `SLAVE` tidak terjangkau, job cetak otomatis dialihkan ke printer `MASTER` bila `fallback_to_master` diaktifkan.

---

## Teknologi

- **Backend:** Rust, Axum 0.7, Tokio, SQLx 0.8, `rust_decimal`, Argon2id, `lettre` (Native SMTP + rustls), Tracing
- **Frontend:** React 18, TypeScript, Vite, Tailwind CSS (Atomic Design)
- **Desktop:** Tauri v2 (`tauri-plugin-updater`, `tauri-plugin-process`, opsi bundel `pos-backend.exe` + PostgreSQL 16 Portable)
- **Database:** PostgreSQL 16 (`postgres:16-alpine` untuk Docker / EDB Portable untuk installer Windows), migrasi otomatis SQLx non-destruktif
- **Reverse Proxy:** Caddy 2 (HTTPS Let's Encrypt otomatis untuk server produksi)
- **Pengujian:** Cargo unit tests, Vitest + Testing Library, Playwright E2E

---

## Instalasi & Deployment

### Opsi 1 — Installer Windows All-in-One

1. Unduh installer `.exe` atau `.msi` terbaru dari [GitHub Releases](https://github.com/ramadhan24021996/Reverside-POS/releases/latest) atau build melalui GitHub Actions (`bundle_local_server = true`).
2. Jalankan installer hingga selesai.
3. Pada pembukaan pertama, aplikasi otomatis menginisialisasi PostgreSQL 16 Portable dan `pos-backend.exe` di `%LOCALAPPDATA%\ReversidePOS`, lalu menampilkan layar **Setup Awal** untuk pembuatan outlet dan akun `SUPER_ADMIN`.
4. Data dan konfigurasi tersimpan di `%LOCALAPPDATA%\ReversidePOS` sehingga tetap aman saat pembaruan versi installer.

### Opsi 2 — Server Produksi (Linux / Docker Compose)

Gunakan `reverside.conf` sebagai berkas konfigurasi tunggal:

```bash
git clone https://github.com/ramadhan24021996/Reverside-POS.git
cd Reverside-POS
cp reverside.conf.example reverside.conf
nano reverside.conf    # isi DOMAIN=pos.namatoko.com (Midtrans/GOWA opsional)
bash setup-prod.sh
```

`setup-prod.sh` menjalankan langkah berikut secara otomatis:
- Membuat network Docker `pos_gowa_internal` apabila belum tersedia.
- Menghasilkan `.env`, `.env.gowa`, dan `.env.midtrans` (izin `600`) dengan secret acak kuat (`APP_ENV=production`, `ENABLE_DEV_SEED=false`, `COOKIE_SECURE=true`).
- Menjalankan Docker Compose beserta **Caddy HTTPS otomatis** (Let's Encrypt) apabila `DOMAIN` diisi.
- Memasang jadwal backup harian PostgreSQL (`scripts/backup_postgres.sh`).

> Untuk deployment lokal tanpa IP publik, kosongkan `DOMAIN` pada `reverside.conf` (`BACKEND_BIND=0.0.0.0`) dan hubungkan klien desktop melalui LAN/VPN (`http://IP_SERVER:8080`) atau **Cloudflare Tunnel**.

### Opsi 3 — Pengembangan Lokal (Docker)

**Linux / macOS:**
```bash
git clone https://github.com/ramadhan24021996/Reverside-POS.git
cd Reverside-POS
chmod +x setup.sh && ./setup.sh
```

**Windows (PowerShell, Docker Desktop + WSL 2):**
```powershell
git clone https://github.com/ramadhan24021996/Reverside-POS.git
cd Reverside-POS
.\setup.ps1
```

### Endpoint Layanan
| Layanan | URL Lokal |
|---|---|
| Backend API | `http://localhost:8080/api/v1` |
| Health Check | `http://localhost:8080/health` |
| Readiness Check | `http://localhost:8080/ready` |

---

## Aplikasi Desktop (Tauri v2)

[![Unduh Installer Windows](https://img.shields.io/badge/Unduh-Installer%20Windows%20(.exe%20%2F%20.msi)-0078D6?style=for-the-badge&logo=windows)](https://github.com/ramadhan24021996/Reverside-POS/releases/latest)

### Build Installer Windows melalui GitHub Actions
1. Buka tab **Actions** pada repositori GitHub.
2. Pilih workflow **Build Windows Desktop (Tauri)** → **Run workflow**.
3. Parameter yang tersedia:
   - `bundle_local_server`: `false` *(bawaan)* untuk installer klien tipis terhubung ke server Ubuntu, atau `true` untuk installer all-in-one (`pos-backend.exe` + PostgreSQL 16 Portable + DLL runtime VC++).
   - `api_base_url`: alamat server bawaan untuk mode klien (bawaan: `http://100.100.10.95:8080`, atau ganti dengan domain HTTPS / IP LAN server Anda).
   - `release_tag`: opsional (misalnya `v1.1.0`) untuk menerbitkan artefak ke **Releases**.

### Pengaturan Mode & Alamat Server
Pada layar login aplikasi desktop, klik **Pengaturan Server** untuk beralih antara **Server Lokal (PC Ini)** *(dengan opsi akses LAN/VPN)* dan **Klien (Server Lain)** tanpa perlu melakukan *build* ulang.

Dokumentasi lanjutan tersedia di [docs/TAURI_DESKTOP_BUILD.md](docs/TAURI_DESKTOP_BUILD.md).

---

## Panduan Konfigurasi Awal Setelah Instalasi

### 1. Persiapan Sebelum Membuka Aplikasi
- Pada PC baru tanpa Docker, langsung buka **Reverside POS**.
- Apabila pada PC yang sama masih terdapat container Docker `pos-backend` yang aktif pada port `8080`, aplikasi desktop akan terhubung ke backend Docker tersebut. Untuk menjalankan mode *all-in-one portable* secara terpisah, hentikan container terlebih dahulu melalui `docker compose down`.

### 2. Inisialisasi Pertama & Akun Administrator
1. Pada pembukaan pertama, tunggu proses inisialisasi PostgreSQL 16 Portable (`%LOCALAPPDATA%\ReversidePOS\pgdata`) dan `pos-backend.exe` beserta migrasi otomatis selesai. Izinkan akses jaringan **Private** apabila diminta oleh Windows Defender Firewall.
2. Pada layar **Setup Awal Reverside POS**, lengkapi identitas outlet (**Nama Outlet**, **Alamat**, **Telepon**) serta kredensial akun **`SUPER_ADMIN`** pertama (**Username**, **Nama Lengkap**, **Email** opsional, dan **Password** minimal 8 karakter), lalu pilih **Simpan & Masuk ke Sistem**.

### 3. Konfigurasi Modul Inti
1. **Pengaturan → Identitas Outlet, Pajak & Stok:** atur footer struk, tarif PPN (contoh `0.11` untuk 11%), *service charge*, pemicu pemotongan stok (`PAYMENT_SUCCEEDED` atau `ORDER_SUBMITTED`), dan kebijakan stok minus (`WARN`, `BLOCK`, atau `ALLOW`).
2. **Pengaturan → Email SMTP** *(opsional):* aktifkan konfigurasi SMTP aplikasi, isi `Host`, `Port` (`587` untuk `STARTTLS` / `465` untuk `TLS`), `Email Pengirim`, `Username`, dan `Password` *(untuk Gmail gunakan **App Password**)*, simpan, lalu verifikasi melalui **Kirim Email Tes**.
3. **Administrasi → Printer Hub** *(opsional):* daftarkan satu printer `MASTER` (struk kasir dan *failover*) serta printer `SLAVE` (`KITCHEN`, `BAR`, `CHECKER`) melalui `LAN` (`IP:9100`) atau `USB`, pilih lebar kertas `58mm`/`80mm`, lalu jalankan **Test Print**.
4. **Administrasi → User & Role:** tambahkan akun staf sesuai tugas masing-masing.
5. **Katalog & Operasional:** lengkapi **Menu & Modifier**, **Meja & Area**, serta **Stok & Mutasi / Resep & HPP**.

### 4. Konfigurasi Multi-Perangkat (LAN / VPN)
- **PC Utama (Server):** buka **Pengaturan Server** di layar login, pertahankan mode **Server Lokal (PC Ini)**, aktifkan opsi *Izinkan akses dari PC kasir lain (LAN / NetBird)*, simpan, dan izinkan **TCP Port `8080`** (*Inbound Rule*) pada Windows Firewall.
- **PC Kasir Lain / KDS / BDS (Klien):** buka **Pengaturan Server**, pilih **Klien (Server Lain)**, masukkan alamat PC utama (misalnya `http://192.168.1.10:8080` atau alamat VPN), jalankan **Tes Koneksi**, lalu **Simpan**.

> **Data & Diagnostik:** Seluruh database, konfigurasi, dan log lokal disimpan di `%LOCALAPPDATA%\ReversidePOS` (log tersedia pada subfolder `logs\`). Jangan menghapus folder tersebut agar data tetap aman saat pembaruan installer.

---

## Konfigurasi Printer Master–Slave

Pengaturan printer dilakukan melalui menu **Administrasi → Printer Hub** (role `SUPER_ADMIN` atau `OWNER`) dan **tersinkron otomatis dua arah** dengan file terpusat **`config/d.conf`** di server (template: [d.conf.example](d.conf.example)), sehingga seluruh PC klien menggunakan konfigurasi printer yang sama.

- **`MASTER` (1 printer per outlet):** printer utama kasir untuk struk pembayaran, pembuka laci kasir (`CASH`), sekaligus tujuan *failover*.
- **`SLAVE` (satu atau lebih):** printer khusus station (`KITCHEN`, `BAR`, atau `CHECKER`) untuk tiket pesanan otomatis sesuai kategori menu.

### Langkah Pengaturan
1. **Tambahkan Printer `MASTER`:** pada form **Tambah Printer**, isi **Nama Printer**, pilih **Role** `MASTER (Kasir / Hub)` (**Station** `CASHIER`), pilih koneksi **`LAN / IP (ESC/POS)`** (isi IP statis dan port `9100`) atau **`USB (Tauri Desktop)`** (klik **Scan Printer USB / OS**), pilih lebar kertas (`80 mm` / `58 mm`), centang **Auto-Cut** dan **Cash Drawer** bila terhubung, lalu klik **Simpan Printer**.
2. **Tambahkan Printer `SLAVE`:** pilih **Role** `SLAVE (Station)`, pilih **Station** (`KITCHEN`, `BAR`, atau `CHECKER`), isi IP statis printer station dan port `9100`, centang **Auto-Cut** dan **Fallback ke Master**, lalu klik **Simpan Printer**.
3. **Uji Koneksi:** klik **Test Print** pada tiap printer dan periksa tabel **Riwayat Print Job**:
   - `SENT` — tiket terkirim langsung ke printer target.
   - `FALLBACK_MASTER` — printer `SLAVE` tidak terjangkau, tiket dialihkan ke `MASTER`.
   - `QUEUED` — masuk antrian (normal untuk koneksi non-LAN: `USB`, `BLUETOOTH`, `BROWSER`).
   - `FAILED` — koneksi gagal; periksa IP, port, jaringan LAN, atau kolom **Catatan**.

### Ketentuan Koneksi Printer LAN
- Wajib menggunakan **alamat IP langsung** (misalnya `192.168.1.50`), bukan hostname/domain.
- Port yang diizinkan: **`9100`**, **`9101`**, atau **`9102`**.
- Alamat IP *loopback* (`127.0.0.1`), *unspecified*, *link-local*, dan *multicast* ditolak oleh validasi keamanan backend.
- Gunakan **IP Statis / DHCP Reservation** pada router dan pastikan PC utama (`pos-backend.exe`) dapat menjangkau jaringan LAN printer tersebut.
- Untuk menyalin konfigurasi printer lewat file di server, salin `d.conf.example` ke `config/d.conf` lalu klik **Sync d.conf** (atau klik **Lihat / Unduh d.conf** di **Printer Hub**).

---

## Pembuatan Akun & Hak Akses (Role)

Mode produksi tidak menyertakan akun bawaan (`ENABLE_DEV_SEED=false`). Seluruh akun dibuat secara mandiri:

1. **Akun Pertama (`SUPER_ADMIN`):** dibuat melalui layar **Setup Awal** saat aplikasi pertama kali diakses (identitas outlet, username, nama lengkap, email opsional, dan password minimal 8 karakter). Setelah berhasil, endpoint setup terkunci permanen (`HTTP 409`).
2. **Akun Staf:** dikelola oleh `SUPER_ADMIN` atau `OWNER` melalui **Administrasi → User & Role**, termasuk perubahan role, penonaktifan akun, dan reset password yang otomatis mencabut seluruh sesi lama.

| Role | Cakupan Akses |
|---|---|
| `SUPER_ADMIN` | Administrasi sistem penuh (user, printer, SMTP, audit log, pengaturan) |
| `OWNER` | Dashboard, laporan, pengaturan outlet, integrasi, manajemen user |
| `MANAGER` | Operasional harian, diskon, void/refund, persetujuan selisih shift |
| `CASHIER` | POS checkout, pembayaran, buka/tutup shift, cetak/email struk |
| `WAITER` | Denah meja, pencatatan order dine-in/takeaway |
| `KITCHEN` | Kitchen Display System (KDS) |
| `BAR` | Bar Display System (BDS) |
| `INVENTORY` | Bahan baku, resep/HPP, supplier, penerimaan barang, stok opname |

---

## Pengujian & Verifikasi

```bash
# Unit test backend Rust (locked)
docker run --rm -v "$(pwd)/backend:/app" -w /app rust:bookworm cargo test --lib --locked

# Unit test, typecheck, dan build frontend
cd frontend
npm test
npx tsc --noEmit
npm run build

# E2E browser test (Playwright Chromium)
npx playwright test
```

| Suite Pengujian | Status |
|---|---|
| Unit test Rust backend (`cargo test --lib --locked`) | `59 / 59 Lulus` |
| Unit & lifecycle test Tauri (`local_server.rs`) | `6 / 6 Lulus` |
| Unit & komponen Frontend (Vitest + Testing Library) | `19 / 19 Lulus` |
| Production build Frontend (`tsc && vite build`) | `Lulus` |
| Validasi parser PowerShell CI (`build-windows.yml`) | `5 / 5 Lulus` |
| E2E Browser (Playwright Chromium) | `3 / 3 Lulus` |

---

## Struktur Proyek

```text
Reverside-POS/
├── backend/                   # API Rust/Axum, printing ESC/POS, Native SMTP (lettre), migrasi SQLx
│   ├── migrations/            # Skema & data referensi wajib (0001–0009)
│   └── seeds/                 # Seed opsional khusus development (ENABLE_DEV_SEED=true)
├── frontend/                  # Aplikasi React 18 (Atomic Design) + Vitest + Playwright
│   └── src-tauri/             # Wrapper Tauri v2, local_server.rs, & tauri.bundled.conf.json
├── .github/workflows/         # CI build installer Windows Tauri
├── scripts/                   # Skrip operasional, backup, dan monitoring
├── docs/                      # Dokumentasi arsitektur, keamanan, & panduan deployment
├── reverside.conf.example     # Template konfigurasi tunggal produksi
├── d.conf.example             # Template konfigurasi printer terpusat (config/d.conf di server)
├── .env.staging.example       # Template environment staging
├── setup-prod.sh              # Otomasi deployment produksi (Linux/VPS)
├── Caddyfile                  # Reverse proxy HTTPS otomatis (produksi)
├── Caddyfile.staging          # Reverse proxy HTTPS otomatis (staging)
├── docker-compose.yml         # Stack utama (postgres, backend via BACKEND_BIND)
├── docker-compose.prod.yml    # Override produksi (Caddy HTTPS + GOWA guard)
└── docker-compose.staging.yml # Stack staging terisolasi
```

---

## Dokumentasi Terkait

- [Laporan Knowledge Graph & Impact Analysis](docs/REVERSIDE_POS_KNOWLEDGE_GRAPH_REPORT.md)
- [Matriks Kegagalan & Pemulihan Sistem (Runbook)](docs/REVERSIDE_POS_SYSTEM_FAILURE_RECOVERY_MATRIX.md)
- [Panduan Server Ubuntu + Client Installer Tauri](docs/Reverside-POS-Ubuntu-Server-Client.md)
- [Laporan Audit Keamanan Mendalam](docs/DEEP_SECURITY_AUDIT_REPORT.md)
- [Panduan Perbaikan Production](docs/PRODUCTION_FIX_PLAN.md)
- [Laporan Kesiapan Production](docs/PRODUCTION_READINESS.md)
- [Arsitektur & Tech Stack](docs/02-architecture-and-stack.md)
- [Pemetaan API & Database](docs/04-api-and-database-mapping.md)
- [Panduan Build Desktop Tauri](docs/TAURI_DESKTOP_BUILD.md)
- [Register Risiko & Keputusan Teknis](docs/06-risk-register-and-decisions.md)

---

## Keamanan

- Seluruh secret (`.env*`, `reverside.conf`), *private signing key*, dan *backup dump* dikecualikan melalui `.gitignore`.
- Konfigurasi produksi menerapkan prinsip *fail-closed*: backend menolak start apabila secret/password default masih digunakan atau `ENABLE_DEV_SEED=true` pada `APP_ENV=production`.

---

## Lisensi

Proyek ini dirilis di bawah **MIT License** — hak cipta **© 2026 Muhammad Ramadhan**. Lihat berkas [LICENSE](LICENSE) untuk ketentuan lengkap.
