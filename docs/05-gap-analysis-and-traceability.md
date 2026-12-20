# Gap Analysis & Requirement Traceability

Dokumen ini memetakan kebutuhan PRD §7 dan §15 ke implementasi serta status verifikasinya.

## 1. Status Implementasi per Domain
| Domain PRD | Status | Bukti Path | Catatan |
|---|---|---|---|
| Auth, Users, RBAC (7.1) | `IMPLEMENTED` | `backend/src/auth.rs`, `routes/auth.rs`, `routes/users.rs` | Session DB, Argon2id, RBAC backend-enforced, audit log |
| Customers (7.2) | `IMPLEMENTED` | `backend/src/routes/customers.rs`, `CustomersPage.tsx` | CRUD, pencarian, walk-in default |
| Employee & Shift (7.3, 7.11) | `IMPLEMENTED` | `backend/src/routes/shifts.rs`, `ShiftsPage.tsx` | Open/close, cash-in/out, expected cash & variance approval |
| Tables & Areas (7.4) | `IMPLEMENTED` | `backend/src/routes/tables.rs`, `TablesPage.tsx` | Dining areas, occupancy guard, transfer meja |
| Catalog & Modifiers (7.5) | `IMPLEMENTED` | `backend/src/routes/catalog.rs`, `CatalogPage.tsx` | Kategori, produk, modifier, routing stasiun, snapshot harga |
| Orders (7.6) | `IMPLEMENTED` | `backend/src/routes/orders.rs`, `POSPage.tsx`, `OrdersPage.tsx` | Dine-in/takeaway, draft/submit/add/cancel, state machine terpisah |
| POS Hub (7.7) | `IMPLEMENTED` | `backend/src/services/pos_hub.rs` | Idempotency, split Kitchen/Bar, atomic tx, outbox events |
| KDS (7.8) | `IMPLEMENTED` | `backend/src/routes/preparation.rs`, `KitchenPage.tsx` | Hanya item `KITCHEN`, accept/preparing/ready/issue |
| BDS (7.9) | `IMPLEMENTED` | `backend/src/routes/preparation.rs`, `BarPage.tsx` | Hanya item `BAR`, independen dari KDS |
| Payments (7.10) | `PARTIAL (Sandbox)` | `backend/src/routes/payments.rs`, `PaymentsPage.tsx` | Cash live; QRIS/Debit/Kredit berupa **sandbox boundary** HMAC-verified (non-live) |
| Receipts (7.12) | `IMPLEMENTED` | `backend/src/routes/receipts.rs`, `ReceiptPreviewModal.tsx` | Nomor unik, snapshot, reprint audited, print CSS 58/80mm |
| Inventory (7.13) | `IMPLEMENTED` | `backend/src/services/inventory.rs`, `InventoryPage.tsx` | Ledger idempotent, warn negative stock, opname, low-stock alert |
| Recipes (7.14) | `IMPLEMENTED` | `backend/src/routes/inventory.rs`, `RecipesPage.tsx` | Versioned recipe, konversi unit, estimasi HPP, konsumsi saat paid |
| Suppliers (7.15) | `IMPLEMENTED` | `backend/src/routes/inventory.rs`, `SuppliersPage.tsx` | Supplier & purchase receipt menghasilkan `PURCHASE_IN` |
| Membership & Loyalty (7.16) | `IMPLEMENTED` | `backend/src/services/loyalty.rs`, `MembersPage.tsx` | Immutable `points_ledger`, idempotent earn/redeem/reverse |
| Dashboard & Reports (7.17) | `IMPLEMENTED` | `backend/src/routes/reports.rs`, `DashboardPage.tsx`, `ReportsPage.tsx` | Rekonsiliasi ke source ledger, gross/net/discount/tax/refund/void |
| Realtime (7.18) | `IMPLEMENTED` | `backend/src/realtime.rs`, `hooks/useRealtime.ts` | SSE terautentikasi + reconnect resync |
| Audit Log (7.19) | `IMPLEMENTED` | `backend/src/services/audit.rs`, `AuditLogPage.tsx` | Immutable audit entries dengan reason |
| Out of Scope (2.2) | `NOT IN SCOPE` | — | General ledger penuh, payroll, marketplace, mobile native, AI forecast |

## 2. Traceability Matrix (Contoh Inti)
| Requirement | Module | UI | API / Service | Data | Test |
|---|---|---|---|---|---|
| FR-AUTH-007 | Auth/RBAC | Semua halaman + `useAuth` | `auth.rs` RBAC guard | `sessions`, `role_permissions` | TEST-012 |
| FR-ORDER-006 | Order/Hub | `POSPage` | `POST /api/v1/orders/:id/submit` / `pos_hub.rs` | `orders`, `order_items` | TEST-001 |
| FR-KDS-001 | Kitchen | `KitchenPage` | `GET /api/v1/preparation/KITCHEN` | `preparation_items` | TEST-002/003 |
| FR-BAR-001 | Bar | `BarPage` | `GET /api/v1/preparation/BAR` | `preparation_items` | TEST-002/004 |
| FR-PAY-004 | Payment | `POSCheckoutPanel` | `POST /api/v1/payments/webhook` | `payments`, `payment_attempts` | TEST-005/006/007 |
| FR-INV-010 | Inventory | `InventoryPage` | `inventory.rs` (`source_ref` unique) | `inventory_movements` | TEST-008/009 |
| FR-SHIFT-005 | Shift | `ShiftsPage` | `POST /api/v1/shifts/:id/close` | `cashier_shifts`, `cash_drawer_movements` | TEST-010 |
| FR-PAY-007 | Refund | `PaymentsPage` | `POST /api/v1/payments/:id/refund` | `refunds`, `audit_logs` | TEST-011 |
| FR-REP-007 | Reports | `ReportsPage` | `GET /api/v1/reports/*` | source tables | TEST-014 |
