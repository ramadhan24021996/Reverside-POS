# Reverside POS — POS Cafe & Resto Management System

Implementasi *end-to-end* sesuai **[PRD_POS_Cafe_Resto_v1.0.md](PRD_POS_Cafe_Resto_v1.0.md)**.

> **Pemberitahuan Penting:** Pembayaran elektronik (**QRIS, Debit Card, Credit Card**) saat ini berjalan melalui **Sandbox Provider Boundary** (dengan verifikasi tanda tangan webhook HMAC-SHA256) dan **bukan** koneksi live ke payment gateway produksi.

## Arsitektur & Tech Stack
- **Frontend:** React 18 + TypeScript + Vite + Tailwind CSS (**Atomic Design**: `atoms/`, `molecules/`, `organisms/`, `templates/`, `pages/`) disajikan melalui Nginx reverse proxy.
- **Backend:** Rust + Axum + Tokio + SQLx + `rust_decimal` (presisi eksak uang & stok), Argon2id password hashing, database-backed session tokens, RBAC backend-enforced, real-time Server-Sent Events (SSE).
- **Database:** PostgreSQL 16 (`postgres:16-alpine`), migrasi otomatis saat backend startup, skema siap *multi-outlet* (`outlet_id`).
- **Orkestrasi:** Docker Compose (`postgres`, `backend`, `frontend`).

## Dokumentasi Audit & Desain (`docs/`)
- [01-repository-audit.md](docs/01-repository-audit.md)
- [02-architecture-and-stack.md](docs/02-architecture-and-stack.md)
- [03-atomic-design-mapping.md](docs/03-atomic-design-mapping.md)
- [04-api-and-database-mapping.md](docs/04-api-and-database-mapping.md)
- [05-gap-analysis-and-traceability.md](docs/05-gap-analysis-and-traceability.md)
- [06-risk-register-and-decisions.md](docs/06-risk-register-and-decisions.md)

## Menjalankan Aplikasi
```bash
cp .env.example .env
# Edit secret di .env sebelum digunakan di luar development!
docker compose up -d --build
```

Akses aplikasi:
- **Frontend UI:** `http://localhost:3000`
- **Backend API:** `http://localhost:8080/api/v1`
- **Health / Ready Check:** `http://localhost:8080/health` & `http://localhost:8080/ready`

## Akun Demo Development (`ENABLE_DEV_SEED=true`)
Password semua akun demo: `demo1234` (**wajib diganti / nonaktifkan dev seed di produksi**).

| Username | Role | Akses Utama |
|---|---|---|
| `admin` | `SUPER_ADMIN` | Akses penuh seluruh sistem |
| `owner` | `OWNER` | Dashboard, laporan, pengaturan |
| `manager` | `MANAGER` | Operasional harian, refund, approve shift |
| `kasir` | `CASHIER` | POS, pembayaran, shift, struk |
| `waiter` | `WAITER` | Meja dan pemesanan dine-in |
| `kitchen` | `KITCHEN` | Kitchen Display System (KDS) |
| `bar` | `BAR` | Bar Display System (BDS) |
| `inventory` | `INVENTORY` | Stok bahan, opname, supplier, resep |

## Default Keputusan Bisnis (Configurable di Menu Pengaturan)
- Outlet awal: Single-outlet (`Reverside POS`), nama & nomor telepon toko bisa diubah kapan pun di menu **Pengaturan → Identitas Outlet** (langsung tampil dinamis di bawah brand `Reverside POS`).
- Tipe order: `DINE_IN` (wajib meja), `TAKEAWAY` (tanpa meja), dan `ONLINE` (channel Web/GoFood/GrabFood/ShopeeFood/WhatsApp + nomor referensi opsional).
- Tampilan: **Light / Night mode** toggle di kanan top bar, **hide/show sidebar** di sebelah `Reverside POS`, dan animasi feedback **exaggeration** saat order berhasil/dibatalkan.
- Desktop App: **Tauri v2** (`frontend/src-tauri/`) dengan dukungan URL server dinamis & plugin auto-updater (`tauri-plugin-updater`).

## Konfigurasi & Menjalankan di Windows

### Opsi A — Menjalankan Full Stack POS di Windows (Docker Desktop)
1. Install **Git for Windows** dan **Docker Desktop for Windows** (aktifkan backend **WSL 2**).
2. Buka **PowerShell** lalu clone & siapkan environment:
   ```powershell
   git clone https://github.com/ramadhan24021996/Reverside-POS.git
   cd Reverside-POS
   Copy-Item .env.example .env
   ```
3. *(Opsional integrasi WhatsApp / Midtrans Sandbox)*:
   - Salin `.env.gowa.example` menjadi `.env.gowa` dan isi secret yang kuat.
   - Buat `.env.midtrans` berisi `PAYMENT_PROVIDER=midtrans`, `PAYMENT_ENV=sandbox`, dan `MIDTRANS_SANDBOX_SERVER_KEY=SB-Mid-server-...`.
   - **Jangan** commit file `.env*` ke Git.
4. Jalankan container:
   ```powershell
   docker compose up -d --build
   ```
5. Buka di browser:
   - Frontend: `http://localhost:3000`
   - Backend API: `http://localhost:8080/api/v1`
   - Health / Ready: `http://localhost:8080/health` & `http://localhost:8080/ready`

### Opsi B — Build Installer Desktop Windows (`.exe` / `.msi`) dengan Tauri v2
1. Install prasyarat di Windows:
   - **Node.js LTS** (`v20+`)
   - **Rustup** (`https://rustup.rs`, toolchain `MSVC`)
   - **Visual Studio Build Tools 2022** → centang *Desktop development with C++*
   - **WebView2 Runtime** (biasanya sudah terpasang di Windows 10/11)
2. Buka **PowerShell** di folder `frontend`:
   ```powershell
   cd Reverside-POS\frontend
   npm ci
   $env:VITE_API_BASE_URL="http://IP_SERVER_POS:8080"
   npx @tauri-apps/cli@2 build
   ```
   *(Ganti `IP_SERVER_POS` dengan alamat server backend POS Anda, misalnya `http://127.0.0.1:8080` untuk lokal atau `https://pos.domainanda.com` untuk cloud.)*
3. Jika auto-updater (`createUpdaterArtifacts: true`) aktif, set signing key terlebih dahulu:
   ```powershell
   $env:TAURI_SIGNING_PRIVATE_KEY = Get-Content "$env:USERPROFILE\.tauri\reverside-pos.key" -Raw
   $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = "<password_key_anda>"
   npx @tauri-apps/cli@2 build
   ```
4. File installer `.exe` / `.msi` akan tersedia di:
   - **NSIS `.exe`:** `frontend\src-tauri\target\release\bundle\nsis\Reverside POS_1.0.0_x64-setup.exe`
   - **MSI `.msi`:** `frontend\src-tauri\target\release\bundle\msi\Reverside POS_1.0.0_x64_en-US.msi`
5. Pastikan `CORS_ALLOWED_ORIGINS` pada backend server menyertakan origin Tauri:
   ```env
   CORS_ALLOWED_ORIGINS=http://localhost:3000,http://127.0.0.1:3000,tauri://localhost,http://tauri.localhost,https://tauri.localhost
   ```

> **Alternatif Tanpa Install Rust/Visual Studio di PC Windows:** Jalankan workflow **Build Windows Desktop (Tauri)** pada tab **GitHub Actions** repositori ini untuk mengunduh `.exe` dan `.msi` langsung sebagai artifact.

Panduan teknis desktop lengkap: [docs/TAURI_DESKTOP_BUILD.md](docs/TAURI_DESKTOP_BUILD.md).

## Menjalankan Pengujian
```bash
# Backend Rust unit tests
docker run --rm -v "$(pwd)/backend:/app" -w /app rust:bookworm cargo test --lib --locked

# Frontend Vitest + TypeScript check
cd frontend && npm test && npx tsc --noEmit

# Frontend Browser E2E (Playwright)
cd frontend && npx playwright test
```
