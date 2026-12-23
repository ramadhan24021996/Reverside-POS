# 03 — ATTACK SURFACE MAP (`88` Routes / `17` Modules)

| Modul | Jumlah Route | Auth / RBAC | Outlet Scope | Rate Limit Confirmed? | State-Changing | Evidence File |
|---|---:|---|---|---|---|---|
| `mod.rs` (`/health`, `/ready`) | 2 | Public | N/A | Not confirmed | No | `backend/src/routes/mod.rs` |
| `auth.rs` (`/login`, `/logout`, `/me`) | 3 | Mixed (`/login` public) | User/Outlet | **Confirmed** (`/login`) | Yes | `backend/src/routes/auth.rs` |
| `users.rs` | 8 | Auth + `user.manage` | Outlet | Admin limiter | Yes | `backend/src/routes/users.rs` |
| `audit.rs` (`/audit-logs`, `/settings`, `/outbox`) | 3 | Auth + Admin | Outlet | Admin limiter | Yes (`/settings`) | `backend/src/routes/audit.rs` |
| `catalog.rs` | 5 | Auth + Catalog perms | Outlet | Not confirmed | Yes | `backend/src/routes/catalog.rs` |
| `customers.rs` | 5 | Auth + Customer perms | Outlet | Not confirmed | Yes | `backend/src/routes/customers.rs` |
| `tables.rs` | 4 | Auth + Table perms | Outlet | Not confirmed | Yes | `backend/src/routes/tables.rs` |
| `orders.rs` | 9 | Auth + Order perms | Outlet | Not confirmed | Yes | `backend/src/routes/orders.rs` |
| `preparation.rs` (KDS/BDS) | 3 | Auth + Prep perms | Outlet | Not confirmed | Yes | `backend/src/routes/preparation.rs` |
| `payments.rs` | 11 | Auth (webhooks use HMAC/SHA-512) | Outlet | Not confirmed | Yes | `backend/src/routes/payments.rs` |
| `receipts.rs` | 3 | Auth + Receipt perms | Outlet | Not confirmed | Yes (`reprint`) | `backend/src/routes/receipts.rs` |
| `shifts.rs` | 6 | Auth + Shift perms | Outlet | Not confirmed | Yes | `backend/src/routes/shifts.rs` |
| `inventory.rs` | 8 | Auth + Inventory perms | Outlet | Not confirmed | Yes | `backend/src/routes/inventory.rs` |
| `reports.rs` | 5 | Auth + `report.view` | Outlet | Not confirmed | No | `backend/src/routes/reports.rs` |
| `integrations.rs` (GOWA) | 7 | Auth (webhook uses dual HMAC) | Outlet / Device | Admin limiter | Yes | `backend/src/routes/integrations.rs` |
| `printers.rs` (Master–Slave Hub) | 4 | Auth + `settings.manage` | Outlet | Not confirmed | Yes | `backend/src/routes/printers.rs` |
| `ws.rs` (SSE `/events/ticket`, `/stream`) | 2 | Auth / single-use ticket | Outlet | Not confirmed | No | `backend/src/routes/ws.rs` |
| **Total** | **88** | — | — | — | — | — |

> **Catatan Nginx:** `client_max_body_size 2m`, `server_tokens off`, SSE `/api/v1/events/stream` mematikan `access_log` agar single-use ticket tidak tercatat di log.
