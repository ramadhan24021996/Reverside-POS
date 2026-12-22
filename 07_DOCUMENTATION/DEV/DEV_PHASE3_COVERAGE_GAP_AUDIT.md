# DEV PHASE 3 — COVERAGE & QUALITY GAP AUDIT

**Mode:** **READ-ONLY** (tidak ada perubahan source code, database, container, maupun deployment).  
**Lingkungan aktif:** `pos_cafe_resto`, `pos-backend`, dan `pos-gowa-sandbox` tidak disentuh; tidak ada Midtrans Production.

---

## 1. Backend API Route Inventory & Coverage Gap

Total terdaftar: **`84` route registrations** di `16` modul (`backend/src/routes/`):

| Modul | Jumlah Route | Teruji di DEV Phase 2 | Gap Belum Teruji Otomatis |
|---|---:|---:|---|
| `mod.rs` (`/health`, `/ready`) | 2 | 2 | — |
| `auth.rs` (`/login`, `/logout`, `/me`) | 3 | 1 (`/login`) | `/logout`, `/me` |
| `orders.rs` | 9 | 2 (`POST /orders`, `GET /orders`) | `GET /orders/:id`, `add_item`, `discount`, `redeem-points`, `submit`, `cancel`, `items/:item_id/cancel`, `serve` |
| `payments.rs` | 11 | 5 (`cash`, `qris`, `sandbox-simulate`, `check`/`expire` auth, `midtrans` bad sig) | `GET /payments`, `initiate`, `payments/webhook`, `refund` (pada `pos_dev_test`), concurrent settlement |
| `shifts.rs` | 6 | 1 (`POST /shifts/open`) | `GET /shifts`, `/current`, `cash-movement`, `close`, `approve` |
| `integrations.rs` | 7 | 1 (`PUT /config` RBAC) | `webhook`, `status`, `metrics`, `GET /config`, `test`, `notifications`, retry |
| `catalog.rs` | 5 | 0 | Seluruh CRUD stations, categories, products, modifiers |
| `customers.rs` | 5 | 0 | Seluruh CRUD customers, members, ledger, adjust points |
| `inventory.rs` | 8 | 0 | Seluruh ingredients, movements, opname, recipes, suppliers, purchase-receipts, low-stock |
| `preparation.rs` | 3 | 0 | KDS/BDS queue, update status, flag issue |
| `receipts.rs` | 3 | 0 | `list`, `get`, `reprint` (audited) |
| `reports.rs` | 5 | 0 | `dashboard`, `sales`, `products`, `payments`, `voids-refunds` |
| `tables.rs` | 4 | 0 | `areas`, `tables`, `status`, `transfer` |
| `users.rs` | 8 | 0 | `users`, `roles`, `permissions`, `employees`, `reset-password` |
| `audit.rs` | 3 | 1 (`PUT /settings` RBAC) | `audit-logs`, `GET /settings`, `outbox` |
| `ws.rs` | 2 | 0 | `POST /events/ticket`, `GET /events/stream` |
| **Total** | **84** | **~13–16 (~15–19%)** | **~68–71 (~81–85%)** |

> **Catatan keamanan:** `41` Rust unit test sudah **PASS** (DEV Phase 2), namun belum ada integration test otomatis di `backend/tests/` yang mencakup seluruh 84 route secara repeatable.

---

## 2. Frontend Coverage Gap

- **Total komponen utama:** `16` halaman + `3` hooks (`useAuth`, `useRealtime`, `useTheme`) + `UpdateBanner` + `ActionFeedbackOverlay`.
- **Automated unit/component test (`vitest` / React Testing Library):** **`0%`** (belum ada framework terpasang).
- **Automated browser E2E test (`playwright`):** **`0%`** (belum ada test suite).
- **Static check saat ini:** Hanya `tsc --noEmit && npm run build` (`PASS`).

---

## 3. Dependency & Quality Gate Audit (READ-ONLY)

### Frontend (`npm audit`)
| Paket | Severity | Fix Available | Catatan |
|---|---|---|---|
| `vite` (`5.4.21`) | **`CRITICAL`** | `vite@8.4.5` (major) | Dependensi dev/build-time (tidak dieksekusi di container Nginx runtime, namun wajib dievaluasi & diuji upgrade terpisah) |
| `esbuild` | **`MODERATE`** | `vite@8.4.5` (major) | Dependensi transitif `vite` |

> **Rekomendasi:** Jangan jalankan `npm audit fix --force` secara buta karena berisiko memutus konfigurasi Vite/Tailwind. Jadwalkan upgrade terkontrol di branch/phase terpisah.

### Backend (`Cargo.lock`)
- Total paket terkunci: **`288` paket** (`--locked` build reproducible terverifikasi).
- `cargo-audit` belum terpasang di host; disarankan ditambahkan pada CI/quality gate.

---

## 4. Reliability & Workflow Gaps

1. **Database Connection Failure:** Belum ada automated test untuk perilaku `/ready` (`503`) dan recovery pool SQLx saat PostgreSQL terputus sementara.
2. **Concurrent Orders & Payments:** Belum ada stress/concurrency test (mis. 10–20 request paralel pada 1 meja / 1 order `CASH` & `QRIS`).
3. **Full End-to-End Business Workflow:** Siklus penuh `Create Order → Inventory Deduction → KDS/BDS Ready → Payment → Receipt Reprint → Refund → Shift Close Variance → Report Reconciliation` belum diotomasi dalam satu test suite `pos_dev_test`.
4. **Role Matrix Lengkap:** Baru `OWNER` dan `CASHIER` yang diuji; role `MANAGER`, `WAITER`, `KITCHEN`, `BAR`, `INVENTORY`, dan `SUPER_ADMIN` belum diuji otomatis.

---

## 5. Status & Usulan Tahap Eksekusi (Menunggu Persetujuan)

**Status Audit Gap:** **`COMPLETE (READ-ONLY)`**  
**Kesiapan Production:** **BELUM** (sesuai catatan DEV Phase 2: `PASS WITH CONDITIONS` ≠ Production Ready).

### Usulan Prioritas Implementasi DEV Phase 3
1. **Batch A (Backend API & Workflow Suite — tanpa ubah business logic):** Buat script integration test repeatable terhadap `pos_dev_test` yang mencakup seluruh `84` route, full workflow `order → inventory → KDS/BDS → payment → receipt → refund → shift → report`, matrix 8 role, dan uji concurrency.
2. **Batch B (Frontend Automated Testing):** Pasang `vitest` + `@testing-library/react` untuk unit/component test kritis (`useTheme`, `apiFetch`, `POSPage`, `ActionFeedbackOverlay`, `LoginPage`).
3. **Batch C (Dependency Upgrade Review):** Evaluasi patch/upgrade `vite` (`CRITICAL` dev dependency) secara terpisah dan tambahkan `cargo-audit` pada CI.

**STOP — menunggu persetujuan Anda** sebelum membuat file test atau memasang dependensi baru.
