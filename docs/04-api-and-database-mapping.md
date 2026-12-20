# API & Database Mapping

Semua endpoint menggunakan prefix `/api/v1` (kecuali `/health` dan `/ready`). Semua endpoint terlindungi memverifikasi Bearer token terhadap tabel `sessions` yang masih aktif dan permission RBAC di backend.

## 1. Domain Database (`backend/migrations/0001_initial_schema.sql`)
| Domain | Tabel | Catatan Integritas |
|---|---|---|
| Outlet & Settings | `outlets`, `outlet_settings` | Multi-outlet ready; timezone `Asia/Jakarta`, pajak/service/stok configurable |
| Identity & RBAC | `users`, `roles`, `permissions`, `user_roles`, `role_permissions`, `sessions` | Soft deactivation `is_active`, Argon2id hash, revocation via `sessions` |
| Staff & Shifts | `employees`, `cashier_shifts`, `cash_drawer_movements` | Satu shift aktif per kasir; snapshot variance & lock setelah close |
| Customer & Loyalty | `customers`, `members`, `points_ledger` | Immutable ledger, unique `source_ref` untuk idempotensi earn/redeem/reverse |
| Seating | `dining_areas`, `dining_tables`, `table_sessions` | Status tervalidasi; mencegah konflik dua sesi aktif pada satu meja |
| Catalog | `stations`, `categories`, `products`, `modifier_groups`, `modifier_options`, `product_modifier_groups` | Soft delete via `is_active`; routing stasiun `KITCHEN`/`BAR` |
| Ordering | `orders`, `order_items`, `order_item_modifiers`, `order_status_history` | Snapshot harga/nama/pajak; state machine terpisah dari payment |
| Preparation | `preparation_tickets`, `preparation_items`, `preparation_status_history` | Item dipisah per stasiun (`KITCHEN` vs `BAR`) |
| Payment | `payments`, `payment_attempts`, `refunds`, `payment_reconciliations` | Exact `NUMERIC(14,2)`; unique `idempotency_key` & provider ref |
| Receipt | `receipts`, `receipt_delivery_logs` | Nomor struk unik, JSON snapshot transaksi, log reprint |
| Inventory | `units`, `ingredients`, `stock_balances`, `inventory_movements`, `stock_counts`, `stock_count_items` | Ledger movement idempotent via unique `source_ref`, exact `NUMERIC(14,4)` |
| Recipe | `recipes`, `recipe_versions`, `recipe_items` | Versioned; perubahan resep tidak mengubah histori |
| Supplier | `suppliers`, `purchase_receipts`, `purchase_receipt_items` | Menghasilkan `PURCHASE_IN` ke `inventory_movements` |
| Reliability & Audit | `idempotency_keys`, `outbox_events`, `audit_logs` | Idempotensi perintah, outbox transaksional, audit immutable |

## 2. Grup API Utama
| Grup | Prefix | Operasi |
|---|---|---|
| Health | `/health`, `/ready` | Liveness & readiness DB check |
| Auth | `/api/v1/auth` | `POST /login`, `POST /logout`, `GET /me` |
| Users/Roles | `/api/v1/users`, `/api/v1/roles`, `/api/v1/permissions` | CRUD user, assign role, kelola permission |
| Customers/Loyalty | `/api/v1/customers`, `/api/v1/members` | Profil, pencarian, registrasi member, points ledger, redeem |
| Tables | `/api/v1/dining-areas`, `/api/v1/tables` | Status meja, konfigurasi, transfer order antar meja |
| Catalog | `/api/v1/stations`, `/api/v1/categories`, `/api/v1/products`, `/api/v1/modifiers` | CRUD katalog, toggle availability, modifier groups |
| Orders & POS Hub | `/api/v1/orders` | Create draft, add item, submit ke POS Hub, cancel item/order, status, detail, history |
| Preparation | `/api/v1/preparation/{station}` | Queue `KITCHEN`/`BAR`, accept, start, ready, served, flag issue |
| Payments | `/api/v1/payments` | List, cash tender, initiate electronic (sandbox), webhook callback (HMAC verified), refund, reconcile |
| Shifts | `/api/v1/shifts` | Current, open, cash-in/out, close, approve variance |
| Receipts | `/api/v1/receipts` | List, detail by order/id, reprint (audited) |
| Inventory | `/api/v1/inventory` | Ingredients, units, balances, movements, manual adjust/waste, stock opname |
| Recipes & Suppliers | `/api/v1/recipes`, `/api/v1/suppliers`, `/api/v1/purchase-receipts` | Versi resep, kalkulasi estimasi HPP, supplier, penerimaan barang |
| Reports | `/api/v1/reports` | Dashboard, sales, products, payments, shifts, voids/refunds/discounts, inventory |
| Audit & Settings | `/api/v1/audit-logs`, `/api/v1/settings`, `/api/v1/outbox` | Search audit log, update konfigurasi outlet, status outbox |
| Realtime | `/api/v1/events/stream` | SSE stream terautentikasi dengan token & resync client |
