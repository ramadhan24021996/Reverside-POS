# DEV PHASE 2 — BACKEND TEST REPORT

**Environment Uji:** Container terisolasi (`pos-dev-p2-be` + `pos-dev-p2-pg`, DB `pos_dev_test`, port loopback sementara `127.0.0.1:18082`) — `pos_cafe_resto` tidak disentuh.

## 1. Rust Unit Tests (`cargo test --lib --locked`)
- **Command:** `docker run --rm -v "$(pwd)/backend:/app" -w /app rust:bookworm cargo test --lib --locked`
- **Jumlah:** `41` test (`41 PASS`, `0 FAIL`, `0 IGNORED`) — waktu eksekusi test `0.00s` (kompilasi `49.75s`).
- **Cakupan modul:**
  - `config::tests`: `13/13 PASS` (termasuk fail-closed production, GOWA secrets, Midtrans config, `GOWA_MAX_ATTEMPTS` bounds).
  - `models::domain::tests`: `7/7 PASS` (order totals, state machine, prep item state machine, cash reconciliation, loyalty, unit conversion).
  - `services::gowa::tests`: `16/16 PASS` (signature v10, device lifecycle, `device_id` fallback, receipt monotonicity, backoff/dead-letter, templates, request/ACK ID validation).
  - `services::payments::midtrans::tests`: `3/3 PASS` (status mapping, SHA-512 constant-time verification, reject invalid signature).
  - `rate_limit::tests`: `1/1 PASS`, `realtime::tests`: `1/1 PASS`.

## 2. API Health, Auth & Validation Tests (`pos_dev_test`)
| Test | Endpoint | Hasil | Status |
|---|---|---|---|
| Health check | `GET /health` | HTTP `200` (`min=0.4ms`, `median=0.5ms`, `max=7.7ms`) | **PASS** |
| Readiness check | `GET /ready` | HTTP `200` (`{"database":"connected","status":"ready"}`) | **PASS** |
| Unauth protection | `GET /api/v1/orders` | HTTP `401` | **PASS** |
| Invalid login | `POST /api/v1/auth/login` | HTTP `401` | **PASS** |
| Owner & Cashier login | `POST /api/v1/auth/login` | `OWNER_LOGIN=PASS`, `CASHIER_LOGIN=PASS` | **PASS** |
| Input validation | `POST /api/v1/orders` (`DINE_IN` tanpa meja) | HTTP `400` | **PASS** |
| Input validation | `POST /api/v1/orders` (`ONLINE` channel invalid) | HTTP `400` | **PASS** |

**Status Backend:** **`PASS`**
