# DEV PHASE 3 — BATCH A INTEGRATION & RELIABILITY REPORT

**Environment Uji:** Container terisolasi (`pos-dev-p3-be` + `pos-dev-p3-pg`, DB `pos_dev_test`, loopback `127.0.0.1:18083`, `GOWA_BASE_URL=http://127.0.0.1:1`, `PAYMENT_PROVIDER=sandbox`).  
**Integritas Sandbox Aktif:** `pos_cafe_resto` tidak tersentuh (`LIVE_ORDERS=8|PAYMENTS=7|RECEIPTS=6`).  
**Hasil Akhir:** **`67 / 67 PASS` (`0 FAIL`) + DB Disconnect/Recovery `PASS`**

---

## 1. Ringkasan Cakupan yang Dieksekusi

| Kategori | Jumlah Test | Hasil | Sorotan Bukti |
|---|---:|---|---|
| Health & Readiness | 2 | **2/2 PASS** | `GET /health` `200`, `GET /ready` `200` (`connected`) |
| 8-Role Auth & `/me` | 9 | **9/9 PASS** | `admin`, `owner`, `manager`, `kasir`, `waiter`, `kitchen`, `bar`, `inventory` seluruhnya `200` |
| RBAC Matrix | 8 | **8/8 PASS** | Negative `403` (`kasir`→`/users`, `/settings`; `waiter`→`/reports/sales`; `kitchen`→`/payments`; `bar`→`/inventory/ingredients`; `inventory`→`/users`), positive `200` (`admin`→`/users`, `manager`→`/reports/dashboard`) |
| Catalog, Tables, Customers, Members, Inventory, Admin GET | 23 | **23/23 PASS** | Seluruh 23 endpoint mengembalikan HTTP `200` |
| Full Workflow (`DINE_IN` & `ONLINE`) | 13 | **13/13 PASS** | `shift_open` → `draft` → `add_item` → `submit` → `detail (2 items)` → `KDS/BDS` → `ONLINE cancel` → `receipt_get` → `reprint` → `refund` (`PARTIALLY_REFUNDED`) → `shift_close` |
| Concurrency (`10x` CASH same key) | 1 | **PASS** | `ok=8`, `unique_pids=1`, `statuses=[409,200,200,200,200,200,200,200,200,409]` (**0 double-charge**) |
| Concurrency (`5x` DINE_IN same table) | 1 | **PASS** | `ok=1`, `statuses=[409,409,200,409,409]` (**0 double-booking**) |
| Reports (5 endpoint) | 5 | **5/5 PASS** | `dashboard`, `sales`, `products`, `payments`, `voids-refunds` seluruhnya `200` |
| SSE Ticket & Logout | 2 | **2/2 PASS** | `POST /events/ticket` `200`; `POST /auth/logout` `200` → `/auth/me` `401` |
| DB Disconnect & Recovery | 1 | **PASS** | `docker pause` → `TIMEOUT` (`000`), `docker unpause` → **`200`** otomatis |

---

## 2. Catatan Observasi (Low Severity Improvement)

- Pada uji **`10x` concurrent `CASH` dengan `Idempotency-Key` yang sama**, tidak ada transaksi ganda (`unique_pids=1`), namun `2` request yang masuk tepat saat insert pertama masih in-flight menerima HTTP `409 Conflict` (karena konflik row/order lock) alih-alih replay `200`. Secara integritas finansial **aman**; bila diinginkan UX replay `200` penuh, handler dapat melakukan re-select `idempotency_key` setelah menangani `409`.
- Tidak ada perubahan source code dilakukan pada Batch A ini sesuai prinsip DEV Phase 3.

---

## 3. Next Step (Menunggu Persetujuan)

- **Batch B:** Pasang `vitest` + `@testing-library/react` untuk unit/component test frontend kritis (`useTheme`, `apiFetch`, `ActionFeedbackOverlay`, `LoginPage`, `POSPage`).
- **Batch C:** Evaluasi & uji upgrade terkontrol `vite` (`CRITICAL` dev dependency).
