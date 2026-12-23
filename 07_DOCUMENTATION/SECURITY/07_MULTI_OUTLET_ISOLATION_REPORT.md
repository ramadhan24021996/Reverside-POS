# 07 — MULTI-OUTLET ISOLATION REPORT (SEC-1)

**Fixture:** 2 outlet terisolasi (`MAIN` & `OUT-SEC-B`) di DB sementara `pos_sec1_test`. Tidak ada outlet dibuat di `pos_cafe_resto`.

| Test ID | Skenario | Expected | Actual | Status |
|---|---|---|---|---|
| `TENANT-001` | Outlet B `GET /payments/:id` milik Outlet A | `403`/`404` | `404` | **`PASS`** |
| `TENANT-002` | Outlet B `POST /payments/:id/expire` milik Outlet A | `403`/`404` | `404` | **`PASS`** |
| `TENANT-003` | Outlet B `GET /receipts/:id` milik Outlet A | `403`/`404` | `404` | **`PASS`** |
| `TENANT-004` | Outlet B `GET /orders/:id` milik Outlet A | `403`/`404` | `404` | **`PASS`** |
| `TENANT-006` | Outlet B `POST /payments/:id/refund` milik Outlet A | `403`/`404` | `404` | **`PASS`** |

**Status Keseluruhan:** **`PASS`** (0 kebocoran data lintas outlet).
