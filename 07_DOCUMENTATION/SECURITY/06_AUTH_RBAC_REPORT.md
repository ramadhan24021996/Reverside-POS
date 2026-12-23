# 06 — AUTHENTICATION & RBAC REPORT (SEC-1)

| Test ID | Skenario | Expected | Actual | Status |
|---|---|---|---|---|
| `AUTH-001` | `GET /api/v1/orders` tanpa token | `401` | `401` | **`PASS`** |
| `AUTH-002` | `GET /api/v1/orders` token invalid | `401` | `401` | **`PASS`** |
| `AUTH-004a` | `kasir` akses `GET /users` | `403` | `403` | **`PASS`** |
| `AUTH-004b` | `kasir` akses `PUT /settings` | `403` | `403` | **`PASS`** |
| `AUTH-004c` | `kasir` akses `POST /printers` | `403` | `403` | **`PASS`** |
| `AUTH-004d` | `kitchen` akses `GET /payments` | `403` | `403` | **`PASS`** |
| `AUTH-005` | `POST /auth/logout` lalu `GET /auth/me` | `200` → `401` | `200` → `401` | **`PASS`** |
| `AUTH-006` | CORS origin tak dikenal (`https://evil.example`) | Tanpa `ACAO` | `BLOCKED_NO_ACAO` | **`PASS`** |
