# 04 — SOURCE & CONFIGURATION REVIEW REPORT (SEC-0)

## Verified Strong Controls
- **Backend Memory & Panic Safety:** `0` `unsafe`, `0` `.unwrap()`, `0` `panic!` di `backend/src/routes/`.
- **SQL Injection Resistance:** `0` dynamic `format!` SQL query (seluruhnya SQLx parameterized binding).
- **Frontend XSS Defense:** `0` `dangerouslySetInnerHTML`, `innerHTML`, `eval`, `new Function`.
- **Nginx Security Headers (`frontend/nginx.conf`):** `X-Frame-Options: DENY`, `X-Content-Type-Options: nosniff`, `Referrer-Policy: strict-origin-when-cross-origin`, `Permissions-Policy`, `CSP`, `server_tokens off`, `client_max_body_size 2m`, `access_log off` pada SSE ticket stream.
- **Tauri Desktop (`frontend/src-tauri/tauri.conf.json`):** CSP ketat aktif (`921b9b4`), updater endpoint mengarah ke GitHub Releases resmi.
- **Printer Hub SSRF Guard (`backend/src/routes/printers.rs`):** Hanya IP literal + port `9100`/`9101`/`9102`; loopback, unspecified, link-local/metadata, dan hostname internal ditolak + audit log aktif (`921b9b4`).
- **Backend Container Hardening:** Non-root (`User=appuser`), `ReadOnly=true`, `CapDrop=[ALL]`, `Pids=128`, PostgreSQL `5432` tertutup dari host.

## Gaps Identified (Static Review Only)
1. **`pos_user` PostgreSQL memiliki hak `SUPERUSER`** (`POS-SEC-001`).
2. **`pos-gowa-sandbox` berjalan sebagai `root`** tanpa `CapDrop=[ALL]` / `ReadOnly=true` / `PidsLimit` (`POS-SEC-002`).
3. **Rate limiting** belum terkonfirmasi pada endpoint payment initiation (`CASH`/`QRIS`), webhook, dan SSE ticket (`POS-SEC-003`).
4. **`pos-frontend` (Nginx)** belum memakai `CapDrop=[ALL]`, `ReadOnly=true`, atau `PidsLimit` (`POS-SEC-004`).
5. **GitHub PAT** yang sempat ditempel di chat (di luar Git — wajib di-revoke operator) (`POS-SEC-005`).
6. **`devDependencies` `npm audit`:** `8` advisory build/test-time (runtime **`0` vulnerability**) (`POS-SEC-006`).
