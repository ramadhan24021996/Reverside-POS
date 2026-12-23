# 05 — API SECURITY REPORT (SEC-1)

- **Environment:** Isolated fixture `pos_sec1_test` (`127.0.0.1:18089`). `pos_cafe_resto` untouched (`orders=8|payments=7|receipts=6|outbox=5`).
- **Results:**
  - `AUTH-006` CORS evil origin (`https://evil.example`): **`BLOCKED_NO_ACAO`** (`PASS`).
  - `AUTH-006` CORS desktop (`tauri://localhost`): **`tauri://localhost`** (`PASS`).
  - `POS-SEC-007` SSRF retest on `/api/v1/printers`: `127.0.0.1:9100`, `::1:9100`, `0.0.0.0:9100`, `169.254.169.254:9100`, `postgres:5432`, `192.168.1.50:5432` → **`HTTP 400`**; valid LAN printer `192.168.1.50:9100` → **`HTTP 200`** (`PASS`).
  - Low-rate limiter check (`5x`): `POST /events/ticket` → `[200,200,200,200,200]`, `GET /payments/:id` → `[200,200,200,200,200]` (`POS-SEC-003` **`CONFIRMED`** as hardening gap for transaction/ticket rate limiting).
- **No source edits made.**
