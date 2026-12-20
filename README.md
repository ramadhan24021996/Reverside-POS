# POS Cafe & Resto Management System — Kopi Senja & Kitchen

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
- Outlet awal: Single-outlet (`Kopi Senja & Kitchen`), skema siap multi-outlet.
- Zona waktu: `Asia/Jakarta` (WIB).
- Pajak & Service Charge: PPN **11%** + Service **5%** (bisa diubah ke 0% atau dimatikan).
- Trigger potong stok resep: `PAYMENT_SUCCEEDED` (bisa diubah ke `ORDER_SUBMITTED`).
- Kebijakan stok negatif: `WARN` (bisa diubah ke `BLOCK` atau `ALLOW`).
- Loyalty points: 1 poin per Rp10.000 nett; nilai tukar Rp100/poin.

## Menjalankan Unit Test Backend
```bash
docker run --rm -v "$(pwd)/backend:/app" -w /app rust:bookworm cargo test
```
