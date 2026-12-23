<div align="center">

<img src="docs/assets/reverside-logo.png" alt="Reverside POS Logo" width="110" />

# Reverside POS

**Modern Point of Sale (POS) System for Cafés & Restaurants**

Full-stack, multi-outlet-ready POS built with **Rust/Axum**, **React 18**, **PostgreSQL 16**, and **Tauri v2 Desktop**.

![Rust](https://img.shields.io/badge/Backend-Rust%20%2F%20Axum-orange?style=flat-square&logo=rust)
![React](https://img.shields.io/badge/Frontend-React%2018%20%2B%20TypeScript-3178C6?style=flat-square&logo=react)
![PostgreSQL](https://img.shields.io/badge/Database-PostgreSQL%2016-336791?style=flat-square&logo=postgresql)
![Tauri](https://img.shields.io/badge/Desktop-Tauri%20v2-FFC131?style=flat-square&logo=tauri)
![Docker](https://img.shields.io/badge/Deploy-Docker%20Compose-2496ED?style=flat-square&logo=docker)
![Status](https://img.shields.io/badge/Status-DEV%20READY%20%7C%20Sandbox-yellow?style=flat-square)

</div>

> **Sandbox Notice:** Electronic payments (**QRIS / Midtrans Core API v2**) and WhatsApp notifications (**GOWA v10.7.0**) are strictly isolated in **Sandbox Mode**. Production credentials and live transactions are disabled by default.

---

## ✨ Key Features

| Module | Capabilities |
|---|---|
| **POS Cashier & Cart** | Fast catalog search, modifier groups, `DINE_IN` (table lock), `TAKEAWAY` (no table), and `ONLINE` (`Web`, `GoFood`, `GrabFood`, `ShopeeFood`, `WhatsApp` + external ref) |
| **Kitchen & Bar Display (KDS / BDS)** | Real-time ticket routing via Server-Sent Events (SSE) with single-use tickets & status transitions |
| **Payments & Reconciliation** | Exact decimal math (`rust_decimal`), idempotent `CASH`, Midtrans Core API v2 `QRIS`, constant-time SHA-512 webhook verification, partial/full refunds, immutable receipts & audited reprints |
| **Inventory & Recipes** | Ingredient tracking, stock deduction triggers, opname, suppliers, purchase receipts, low-stock alerts |
| **Multi-Outlet & Dynamic Branding** | Tenant-scoped queries (`outlet_id`), editable store name & phone in **Settings → Outlet Identity** displayed live under **Reverside POS** |
| **Modern UX** | **Light / Night mode** toggle, collapsible sidebar, expressive feedback animations (`ActionFeedbackOverlay`), responsive layout |
| **Desktop App (Tauri v2)** | Lightweight native installers (`.deb`, `.rpm`, `.AppImage`, Windows `.exe`/`.msi`), dynamic backend URL, signed auto-updater banner (`tauri-plugin-updater`) |
| **Security & Reliability** | Argon2id password hashing, DB-backed sessions, 8-role RBAC, fail-closed production config, login/admin rate limiting, transactional outbox, hardened `pos-backend` container (`cap_drop: [ALL]`, `read_only: true`) |

---

## 🖥 Dashboard Overview & Why Reverside POS

### Live Preview

**Dashboard Operasional — Light Mode**
![Reverside POS Dashboard Light Mode](docs/assets/dashboard-light.png)

**Dashboard Operasional — Night Mode**
![Reverside POS Dashboard Night Mode](docs/assets/dashboard-dark.png)

**POS Kasir / Order — Multi-Channel (`DINE_IN` · `TAKEAWAY` · `ONLINE`)**
![Reverside POS Cashier Online Order](docs/assets/pos-cashier-online.png)

### What You See on the Dashboard
- **Real-Time KPI Cards:** Today's sales revenue, active orders (`DRAFT` / queued / preparing), table occupancy (`occupied / total`), and low-stock ingredient alerts.
- **Live Kitchen & Bar Queues (KDS / BDS):** Instant visibility into pending food and beverage items powered by single-use-ticket Server-Sent Events (SSE).
- **Payment Method & Top Products Summary:** Clear breakdown of `CASH` vs `QRIS` transactions and best-selling menu items.
- **Top Bar Controls:** Live `Realtime Aktif` indicator, **Light / Night mode** toggle (`localStorage`-persisted), active user role badge, and quick logout.
- **Dynamic Store Identity:** **Reverside POS** stays anchored at the top of the collapsible sidebar, with editable outlet name and phone number displayed live directly underneath.

### Detailed Menu & Configuration Guide

| Group | Menu | Function & Configuration Details | Primary Roles |
|---|---|---|---|
| **Overview** | **Dashboard** | Live KPI revenue, active orders, table occupancy, low-stock alerts, KDS/BDS queue counts, payment summary, and top products (auto-refresh via SSE). | `SUPER_ADMIN`, `OWNER`, `MANAGER` |
| **Front of House** | **POS Kasir / Order** | Product catalog search & category filter, modifier picker, cart notes, 3 order types (`DINE_IN` mandatory table, `TAKEAWAY` no table, `ONLINE` with channel `Web/GoFood/GrabFood/ShopeeFood/WhatsApp` & optional external ref), instant `CASH` / `QRIS` checkout, and exaggerated feedback overlays. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `CASHIER`, `WAITER` |
| | **Daftar Order** | Filter orders by status, inspect line items/modifiers/history, add items, apply audited discounts, redeem loyalty points, settle payments, cancel with mandatory reason, or mark served. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `CASHIER`, `WAITER` |
| | **Meja & Area** | Configure dining areas & tables (`table_code`, capacity), update status (`AVAILABLE`, `OCCUPIED`, `OUT_OF_SERVICE`), and transfer active orders between tables. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `WAITER` |
| | **Pelanggan** | Manage customer directory (name, phone for receipts/notifications, email, marketing consent, notes). | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `CASHIER`, `WAITER` |
| **Preparation** | **Kitchen Display (KDS)** | Real-time food preparation queue; transition item status (`QUEUED → PREPARING → READY`) and flag kitchen issues. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `KITCHEN` |
| | **Bar Display (BDS)** | Real-time beverage preparation queue; mirrors KDS controls scoped to `BAR` station. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `BAR` |
| **Catalog** | **Menu & Modifier** | Create/edit categories, products (SKU, price, station routing `KITCHEN`/`BAR`, availability), and modifier groups/options (size, sugar level, toppings, price delta). | `SUPER_ADMIN`, `OWNER`, `MANAGER` |
| | **Resep & HPP** | Versioned Bill of Materials (recipe ingredients & quantities per product) with automatic COGS/HPP estimation and stock deduction integration. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `INVENTORY` |
| **Finance** | **Pembayaran** | Audit log of all `CASH` & electronic (`QRIS` / `DEBIT` / `CREDIT`) transactions, status inquiry (`check`), manual expiry, and authorized partial/full refunds. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `CASHIER` |
| | **Shift Kasir** | Open shift with opening float, record cash-in/cash-out drawer movements, close shift with counted cash variance calculation, and manager variance approval. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `CASHIER` |
| | **Struk** | Immutable receipt snapshots (`58mm`/`80mm` thermal print CSS) with audited reprint counter & reason logging. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `CASHIER` |
| **Inventory** | **Stok & Mutasi** | Track raw ingredients, units & conversions, stock balances, manual adjustments, low-stock threshold alerts, and stock opname reconciliation. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `INVENTORY` |
| | **Supplier & PO** | Manage suppliers and record purchase receipts to restock ingredient balances automatically. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `INVENTORY` |
| **Loyalty & Reports** | **Member & Poin** | Register loyalty members, inspect immutable points ledger (earn/redeem), and perform authorized manual point adjustments. | `SUPER_ADMIN`, `OWNER`, `MANAGER`, `CASHIER` |
| | **Laporan** | Sales report, product performance, payment method breakdown, and voids/refunds reconciliation. | `SUPER_ADMIN`, `OWNER`, `MANAGER` |
| **Administration** | **User & Role** | Create/update users, assign 8-role RBAC permissions, inspect employees, and trigger password resets. | `SUPER_ADMIN`, `OWNER` |
| | **Audit Log** | Immutable audit trail of sensitive actions (logins, discounts, cancellations, refunds, reprints, shift approvals, settings changes). | `SUPER_ADMIN`, `OWNER`, `MANAGER` |
| | **WhatsApp Gateway** | Sandbox status for GOWA (`Online`/`Offline`), device config, allowed test recipients, notification toggles (`ORDER_CREATED`, `PAYMENT_SUCCESS`, `ORDER_READY`, `RECEIPT_ISSUED`, `LOW_STOCK`), connection test, delivery logs, and dead-letter retry (secrets never displayed). | `SUPER_ADMIN`, `OWNER`, `MANAGER` *(read)* |
| | **Printer Hub** | Configure **1 `MASTER` printer** (cashier receipt & auto-failover hub) and **`SLAVE` printers** (`KITCHEN`, `BAR`, `CHECKER`), `LAN` (`IP:9100`) / `USB` (auto-scan via Tauri `Scan Printer USB / OS`), `58mm`/`80mm`, auto-cut, cash drawer, `Test Print`, and print job history. No `d.conf` file required! | `SUPER_ADMIN`, `OWNER` |
| | **Pengaturan** | Edit **Identitas Outlet** (`outlet_name`, `outlet_address`, `outlet_phone`, `receipt_footer` — updates sidebar & receipts live), **PPN/Service Charge**, **stock deduction trigger** (`PAYMENT_SUCCEEDED` / `ORDER_SUBMITTED`), and **negative stock policy** (`WARN` / `BLOCK` / `ALLOW`). | `SUPER_ADMIN`, `OWNER` |

### Core Advantages
| Advantage | How Reverside POS Delivers |
|---|---|
| **Exact Financial Accuracy** | Zero floating-point rounding bugs using `rust_decimal` across pricing, taxes, service charges, loyalty points, and cash drawer reconciliation. |
| **Zero Double-Charge & Double-Booking** | Idempotency keys on checkout and row-level PostgreSQL locking on dining tables (verified under `10x` concurrent payments & `5x` concurrent table orders). |
| **Failure-Isolated Integrations** | GOWA WhatsApp runs via a transactional outbox worker on an isolated SQLite container — POS checkout succeeds even when messaging is offline. |
| **Multi-Channel Ready** | Supports `DINE_IN`, `TAKEAWAY`, and `ONLINE` (`Web`, `GoFood`, `GrabFood`, `ShopeeFood`, `WhatsApp` + external order reference) in one cashier workflow. |
| **Security by Default** | Argon2id password hashing, DB-backed sessions, 8-role backend-enforced RBAC, tenant-scoped `outlet_id` queries, constant-time SHA-512 webhook verification, and hardened `pos-backend` container (`cap_drop: [ALL]`, `read_only: true`). |
| **Lightweight Native Desktop** | Tauri v2 installer (~4.7 MB `.deb` vs 100+ MB Electron) with built-in signed auto-updater (`tauri-plugin-updater`) and cross-platform Windows `.exe`/`.msi` CI build. |
| **Expressive Cashier Feedback** | Clear visual pop/burst feedback on order & payment success and shake alerts on cancellations (`ActionFeedbackOverlay`) so cashiers never miss state changes. |

---

## 🔁 Master–Slave Setup (Gerai Multi-Perangkat & Printer Hub)

No manual `d.conf` or database replication config is required for standard store operations. Everything works automatically through Docker Compose and the **Administration → Printer Hub** UI.

### 1. Perangkat `MASTER` vs `SLAVE` (Jaringan Lokal Gerai)

```mermaid
flowchart LR
    S1["Tablet / PC SLAVE (Kasir 2)"] -->|WiFi / LAN| M["PC MASTER (192.168.1.10)"]
    S2["Tablet SLAVE (Waiter)"] -->|WiFi / LAN| M
    S3["Layar SLAVE (KDS Dapur)"] -->|WiFi / LAN| M
    S4["Layar SLAVE (BDS Bar)"] -->|WiFi / LAN| M
    M --> API["pos-backend (:8080)"]
    M --> WEB["pos-frontend (:3000)"]
    API --> DB["PostgreSQL 16 (Internal, Port 5432 Closed)"]
    API --> PM["Printer MASTER (Cashier / Failover)"]
    API --> PS["Printer SLAVE (Kitchen / Bar / Checker)"]
```

| Mode | Perangkat | Tugas & Cara Setup |
|---|---|---|
| **1 Perangkat (Standalone)** | 1 PC Kasir Windows / Linux | Jalankan `.\setup.ps1` (Windows) atau `./setup.sh` (Linux) di PC tersebut. Buka aplikasi desktop **Reverside POS (Tauri)**, colok printer thermal USB, klik **Scan Printer USB / OS**, simpan sebagai `MASTER`. |
| **Perangkat `MASTER` (Pusat Gerai)** | 1 PC / Mini PC Utama | Jalankan Docker Compose (`pos-postgres`, `pos-backend`, `pos-frontend`), beri IP LAN statis (mis. `192.168.1.10`), tambahkan origin LAN/Tauri ke `CORS_ALLOWED_ORIGINS`. **Port `5432` tetap tertutup** dari jaringan luar. |
| **Perangkat `SLAVE` (Client Gerai)** | Kasir 2, Waiter, KDS Dapur, BDS Bar | **Tidak perlu Docker atau database lokal.** Buka browser ke `http://192.168.1.10:3000` atau install Tauri desktop dengan `VITE_API_BASE_URL="http://192.168.1.10:8080"`. Semua transaksi & status KDS/BDS tersinkron real-time ke Master. |

### 2. Printer `MASTER` vs `SLAVE` (Pengaturan → Printer Hub)

| Role | Station | Fungsi | Failover |
|---|---|---|---|
| **`MASTER`** *(maks. 1 aktif per outlet)* | `CASHIER` | Mencetak **struk pelanggan**, **ringkasan shift**, **reprint**, dan membuka **cash drawer**. | Menjadi tujuan cadangan otomatis bila printer `SLAVE` mati / tidak terjangkau. |
| **`SLAVE`** *(bisa banyak)* | `KITCHEN`, `BAR`, `CHECKER` | Mencetak tiket pesanan khusus per station (`LAN IP:9100`, `USB` via Tauri, `Bluetooth`, atau `Browser`). | Jika `fallback_to_master = true` dan koneksi gagal saat `Test Print`, job otomatis dialihkan (`FALLBACK_MASTER`) ke `MASTER`. |

---

## 🏗 Architecture

```mermaid
flowchart LR
    Client["Web Browser / Tauri v2 Desktop"] -->|HTTPS / REST + SSE| FE["Nginx / React 18 SPA"]
    Client -->|API Requests| BE["POS Backend (Rust / Axum)"]
    FE -->|Proxy /api/v1| BE
    BE --> PG["PostgreSQL 16 (Internal Network)"]
    BE -->|Transactional Outbox| Worker["Notification Worker"]
    Worker -->|Internal HTTP| GOWA["GOWA v10.7.0 (Isolated SQLite)"]
    BE -->|Core API v2| Midtrans["Midtrans QRIS (Sandbox)"]
    Midtrans -->|SHA-512 Webhook| BE
```

---

## 🛠 Tech Stack

- **Backend:** Rust, Axum 0.7, Tokio, SQLx 0.8, `rust_decimal`, Argon2id, Tracing
- **Frontend:** React 18, TypeScript, Vite, Tailwind CSS (Atomic Design: `atoms`, `molecules`, `organisms`, `templates`, `pages`)
- **Desktop:** Tauri v2 (`tauri-plugin-updater`, `tauri-plugin-process`)
- **Database:** PostgreSQL 16 (`postgres:16-alpine`), automatic non-destructive SQLx migrations (`0001`–`0008`)
- **Testing:** Cargo unit tests (`43`), Vitest + Testing Library (`11`), Playwright Chromium E2E (`3`)
- **Infrastructure:** Docker Compose with isolated internal networks, healthchecks, resource limits, and log rotation

---

## 🚀 Quick Start (Docker Compose)

### Linux / macOS *(1-Command Auto-Setup)*
```bash
git clone https://github.com/ramadhan24021996/Reverside-POS.git
cd Reverside-POS
chmod +x setup.sh && ./setup.sh
```

### Windows (Docker Desktop + WSL 2) *(1-Command Auto-Setup)*
1. Install **Git for Windows** and **Docker Desktop for Windows** (with **WSL 2** enabled).
2. Open **PowerShell**:
   ```powershell
   git clone https://github.com/ramadhan24021996/Reverside-POS.git
   cd Reverside-POS
   .\setup.ps1
   ```

> Both scripts automatically generate `.env`, `.env.gowa`, and `.env.midtrans` with unique random secrets (never overwriting existing files) and launch Docker Compose. No manual `.env` editing or `d.conf` file is required!

### Service Endpoints
| Service | URL |
|---|---|
| Frontend UI | `http://localhost:3000` |
| Backend API | `http://localhost:8080/api/v1` |
| Health Check | `http://localhost:8080/health` |
| Readiness Check | `http://localhost:8080/ready` |

> **Optional Sandbox Integrations:**
> - **GOWA (WhatsApp):** Copy `.env.gowa.example` to `.env.gowa` (`chmod 600`) and run `docker compose -f docker-compose.gowa.sandbox.yml --env-file .env.gowa up -d`.
> - **Midtrans QRIS (Sandbox):** Create `.env.midtrans` (`chmod 600`) with `PAYMENT_PROVIDER=midtrans`, `PAYMENT_ENV=sandbox`, and your `MIDTRANS_SANDBOX_SERVER_KEY`. Never commit `.env*` files.

---

## 🖥 Desktop App (Tauri v2) & Mobile (HP / Tablet)

### Download Windows Installer (`.exe` / `.msi`)
[![Download Windows Installer](https://img.shields.io/badge/Download-Windows%20Installer%20(.exe%20%2F%20.msi)-0078D6?style=for-the-badge&logo=windows)](https://github.com/ramadhan24021996/Reverside-POS/releases/latest)

> **Catatan:** Jika halaman Releases belum muncul, jalankan workflow **Build Windows Desktop (Tauri)** di tab **Actions** dengan mengisi **`release_tag`** (mis. `v1.0.0`) untuk menerbitkan installer `.exe`, `.msi`, dan `latest.json` secara otomatis.

### Build Windows Installer via GitHub Actions *(Recommended)*
No local Rust or Visual Studio installation required:
1. Open the **Actions** tab on GitHub.
2. Select **Build Windows Desktop (Tauri)** → **Run workflow**.
3. Enter `api_base_url` (e.g., `http://192.168.1.10:8080` or `https://pos.yourdomain.com`) and optional `release_tag` (`v1.0.0`) to publish directly to GitHub Releases.
4. Download `.exe` (NSIS) and `.msi` from **Releases** or workflow artifacts.

### Menggunakan dari HP / Tablet (Android & iPhone)
HP Waiter, Kasir, atau Owner dapat langsung membuka Reverside POS di WiFi toko tanpa perlu install APK:
1. Di **PC Master**, pastikan `.env` mengizinkan akses LAN pada frontend saja:
   ```env
   FRONTEND_BIND=0.0.0.0
   CORS_ALLOWED_ORIGINS=http://localhost:3000,http://127.0.0.1:3000,http://192.168.1.10:3000,tauri://localhost,http://tauri.localhost,https://tauri.localhost
   ```
   *(Port `5432` PostgreSQL tetap tertutup dan API diakses aman melalui Nginx proxy di `:3000`.)*
2. Di **HP Android / iPhone** (WiFi yang sama), buka browser ke `http://192.168.1.10:3000` (ganti dengan IP PC Master).
3. Ketuk menu browser → **Add to Home Screen / Tambahkan ke Layar Utama** agar muncul sebagai ikon aplikasi di layar HP. *(Untuk akses dari luar toko, gunakan domain HTTPS.)*

### Build Locally on Windows (PowerShell)
**Prerequisites:** Node.js 20+, Rustup (MSVC), Visual Studio Build Tools 2022 (*Desktop development with C++*), WebView2 Runtime.
```powershell
cd frontend
npm ci
$env:VITE_API_BASE_URL="http://IP_SERVER_POS:8080"
npx @tauri-apps/cli@2 build --bundles nsis,msi
```
Output location:
- `frontend\src-tauri\target\release\bundle\nsis\Reverside POS_1.0.0_x64-setup.exe`
- `frontend\src-tauri\target\release\bundle\msi\Reverside POS_1.0.0_x64_en-US.msi`

### CORS Configuration for Desktop Clients
Ensure the backend includes Tauri origins:
```env
CORS_ALLOWED_ORIGINS=http://localhost:3000,http://127.0.0.1:3000,tauri://localhost,http://tauri.localhost,https://tauri.localhost
```

See full desktop & auto-updater signing guide in [docs/TAURI_DESKTOP_BUILD.md](docs/TAURI_DESKTOP_BUILD.md).

---

## 👤 Demo Accounts (Development Only)

Active when `ENABLE_DEV_SEED=true`. Default password for all demo accounts: **`demo1234`**.

> ⚠️ **Security Warning:** Disable `ENABLE_DEV_SEED` (`false`) and change all credentials before staging or production deployment.

| Username | Role | Scope |
|---|---|---|
| `admin` | `SUPER_ADMIN` | Full system administration |
| `owner` | `OWNER` | Dashboard, reports, outlet settings, integrations |
| `manager` | `MANAGER` | Daily operations, refunds, shift approvals |
| `kasir` | `CASHIER` | POS checkout, payments, shifts, receipts |
| `waiter` | `WAITER` | Tables and dine-in ordering |
| `kitchen` | `KITCHEN` | Kitchen Display System (KDS) |
| `bar` | `BAR` | Bar Display System (BDS) |
| `inventory` | `INVENTORY` | Ingredients, stock opname, suppliers, recipes |

---

## 🧪 Testing & Verification

```bash
# Backend Rust unit tests (locked)
docker run --rm -v "$(pwd)/backend:/app" -w /app rust:bookworm cargo test --lib --locked

# Frontend unit/component tests & typecheck
cd frontend
npm test
npx tsc --noEmit

# Frontend browser E2E tests (Playwright Chromium)
cd frontend
npx playwright test
```

| Suite | Latest Verified Result |
|---|---|
| Rust unit tests (`cargo test --lib --locked`) | `43 / 43 PASS` |
| Backend integration, RBAC & concurrency (`pos_dev_test`) | `67 / 67 PASS` |
| Frontend Vitest + Testing Library | `11 / 11 PASS` |
| Browser E2E (Playwright Chromium) | `3 / 3 PASS` |
| Runtime dependency audit (`npm audit --omit=dev`) | `0 vulnerabilities` |
| Isolated PostgreSQL restore drill | `PASS` (`7s`, `0` orphan payments) |

---

## 📂 Project Structure

```text
Reverside-POS/
├── backend/              # Rust/Axum API, services, SQLx migrations (0001–0008)
├── frontend/             # React 18 SPA (Atomic Design) + Vitest + Playwright E2E
│   └── src-tauri/        # Tauri v2 desktop wrapper & updater plugin
├── .github/workflows/    # Windows Tauri installer CI workflow
├── scripts/              # Read-only stability soak monitor
├── docs/                 # Architecture, security, and Tauri build guides
├── 07_DOCUMENTATION/     # Phase-by-phase audit, QA, and readiness reports
├── docker-compose.yml
├── docker-compose.gowa.sandbox.yml
└── docker-compose.staging.yml  # Isolated staging draft (not deployed)
```

---

## 📚 Documentation Index

- **Architecture & Design:** [docs/02-architecture-and-stack.md](docs/02-architecture-and-stack.md) · [docs/04-api-and-database-mapping.md](docs/04-api-and-database-mapping.md)
- **Desktop Build Guide:** [docs/TAURI_DESKTOP_BUILD.md](docs/TAURI_DESKTOP_BUILD.md)
- **Security & Risk:** [docs/06-risk-register-and-decisions.md](docs/06-risk-register-and-decisions.md)
- **Production Readiness:** [07_DOCUMENTATION/PRODUCTION_READINESS/FINAL_EXECUTIVE_SUMMARY.md](07_DOCUMENTATION/PRODUCTION_READINESS/FINAL_EXECUTIVE_SUMMARY.md) · [FINAL_BLOCKER_REGISTER.md](07_DOCUMENTATION/PRODUCTION_READINESS/FINAL_BLOCKER_REGISTER.md) · [ROLLBACK_RUNBOOK.md](07_DOCUMENTATION/PRODUCTION_READINESS/ROLLBACK_RUNBOOK.md)

---

## 🔒 Security & Status

- Secrets, `.env*` files, private signing keys, and database dumps are strictly excluded via `.gitignore`.
- Current operational status: **`DEV READY — PASS WITH CONDITIONS`** (see [FINAL_BLOCKER_REGISTER.md](07_DOCUMENTATION/PRODUCTION_READINESS/FINAL_BLOCKER_REGISTER.md) for remaining external Sandbox, GOWA pairing, staging infrastructure, and 24h soak-test gates before production release).

---

<div align="center">
  <sub>Built with focus on transaction integrity, security, and operational reliability.</sub>
</div>
