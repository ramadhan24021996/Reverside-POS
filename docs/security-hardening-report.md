# Laporan Security Hardening POS Cafe & Resto

- **Tanggal:** 20 Desember 2026
- **Repository:** `/home/rama/Documents/POS`
- **Baseline commit (sebelum hardening):** `cde2fa0` (`main`)
- **Backup DB pra-perubahan:** `pos_pre_hardening_20261220.dump` (`140K`, di luar repo)
- **Acuan:** [audit.md](../audit.md), [security.md](security.md), [PRD_POS_Cafe_Resto_v1.0.md](../PRD_POS_Cafe_Resto_v1.0.md)

## 1. Executive Summary
Seluruh temuan keamanan prioritas **HIGH** (`FINDING-001` s/d `FINDING-003`) dan **MEDIUM** (`FINDING-004` s/d `FINDING-009`) pada POS Cafe & Resto telah diperbaiki secara minimal, non-destruktif, dan terverifikasi (`VERIFIED`) melalui unit test, build reproducibility, fail-closed startup check, Docker inspection, dan full API regression test. Tidak ada perubahan pada source code GOWA dan integrasi GOWA **belum** dijalankan.

## 2. Temuan Sebelum Perbaikan
| ID | Severity | Status Awal | Status Akhir |
|---|---|---|---|
| `FINDING-001` | High | `OPEN` | `VERIFIED` |
| `FINDING-002` | High | `OPEN` | `VERIFIED` |
| `FINDING-003` | High | `OPEN` | `VERIFIED` |
| `FINDING-004` | Medium | `OPEN` | `VERIFIED` |
| `FINDING-005` | Medium | `OPEN` | `VERIFIED` |
| `FINDING-006` | Medium | `OPEN` | `VERIFIED` |
| `FINDING-007` | Medium | `OPEN` | `VERIFIED` |
| `FINDING-008` | Medium | `OPEN` | `VERIFIED` |
| `FINDING-009` | Medium | `OPEN` | `VERIFIED` |
| `FINDING-011` | Low | `OPEN` | `VERIFIED` (Git initialized + baseline commit `cde2fa0`) |

## 3. Root Cause & Ringkasan Perbaikan
- **`FINDING-001` (Rate Limiting):** Tidak ada pembatasan percobaan login/admin. → Ditambahkan `backend/src/rate_limit.rs` (sliding window per IP+username / admin user, configurable via env), HTTP `429` + header `Retry-After`, serta audit log `auth.rate_limited` tanpa password/token.
- **`FINDING-002` (SSE Token Security):** Session token jangka panjang dikirim via `?token=...`. → Login menerbitkan cookie `pos_sse_session` (`HttpOnly; SameSite=Lax; Path=/api/v1/events`, `Secure` bila `COOKIE_SECURE=true`); ditambahkan `POST /api/v1/events/ticket` (one-time, TTL 30s, SHA-256 hashed in-memory). Legacy `?token=` ditolak (`401`) secara default, `Origin` divalidasi, dan `access_log off` pada endpoint stream SSE di Nginx.
- **`FINDING-003` (Production Fail-Closed):** Fallback dev secret & `ENABLE_DEV_SEED=true` aktif diam-diam. → Ditambahkan `APP_ENV` dan `Config::validate()` yang menolak startup bila `APP_ENV=production` memakai `ENABLE_DEV_SEED=true`, password DB default, webhook secret lemah/default (<24 char), atau `ALLOW_LEGACY_SSE_QUERY_TOKEN=true`. UI demo accounts di `LoginPage.tsx` disembunyikan pada production build (`VITE_SHOW_DEMO_ACCOUNTS=false`).
- **`FINDING-004` (`outbox_events` Reliability):** Event ditulis langsung `status='PUBLISHED'` tanpa worker. → Migrasi non-destruktif `0003_outbox_reliability.sql` menambah kolom retry metadata; `write_outbox` menulis `PENDING` dengan `published_at=NULL`; background dispatcher `run_outbox_dispatcher` men-claim `FOR UPDATE SKIP LOCKED`, mem-publish ke `RealtimeHub`, lalu memperbarui `PUBLISHED` (`attempts=1`).
- **`FINDING-005` (Nginx & Docker Hardening):** Tidak ada security headers, resource limits, log rotation, dan network segmentation. → Nginx menambah `X-Frame-Options: DENY`, `X-Content-Type-Options: nosniff`, `Referrer-Policy`, `Permissions-Policy`, `CSP`, `server_tokens off`, `client_max_body_size 2m`. Compose menambah `mem_limit`, `cpus`, log rotation (`10m × 5`), dan jaringan terpisah `pos_internal` (`internal: true`) + `pos_edge`.
- **`FINDING-006` (Port Conflict):** `pos-frontend` bind `0.0.0.0:3000` bentrok dengan default GOWA `3000:3000`. → Diubah ke `${FRONTEND_BIND:-127.0.0.1}:${FRONTEND_PORT:-3000}:80` (configurable).
- **`FINDING-007` (Reproducibility):** Tidak ada `package-lock.json` dan tag image mengambang. → `frontend/package-lock.json` dibuat + `npm ci`, `cargo build --release --locked`, dan seluruh base image (`postgres`, `rust`, `debian`, `node`, `nginx`) dipin dengan SHA-256 digest.
- **`FINDING-008` (Pagination):** Endpoint list hanya `LIMIT` tetap. → Ditambahkan `offset`/`limit` terbatas + header `X-Total-Count` (backwards-compatible JSON array) pada `/orders`, `/payments`, `/receipts`, `/audit-logs`.
- **`FINDING-009` (Timeout & State Machine):** `apiFetch` tanpa timeout & `can_transition_order` belum dipanggil pada mutasi order. → Ditambahkan `AbortController` timeout (`15s`) di `frontend/src/lib/api.ts` dan penegakan `can_transition_order` di `routes/orders.rs` & `services/pos_hub.rs`.

## 4. File yang Berubah / Ditambahkan
- Baru: `backend/src/rate_limit.rs`, `backend/migrations/0003_outbox_reliability.sql`, `frontend/src/vite-env.d.ts`, `frontend/package-lock.json`, `docs/security-hardening-report.md`
- Diperbarui: `backend/src/{config.rs,error.rs,lib.rs,auth.rs,realtime.rs,main.rs}`, `backend/src/services/{audit.rs,pos_hub.rs}`, `backend/src/routes/{auth.rs,ws.rs,users.rs,orders.rs,audit.rs,payments.rs,receipts.rs}`, `backend/Dockerfile`, `frontend/src/hooks/useRealtime.ts`, `frontend/src/lib/api.ts`, `frontend/src/components/pages/LoginPage.tsx`, `frontend/nginx.conf`, `frontend/Dockerfile`, `docker-compose.yml`, `.env.example`, `.gitignore`, `audit.md`, `docs/06-risk-register-and-decisions.md`.

## 5. Pengujian Sebelum & Sesudah
| Pengujian | Sebelum | Sesudah |
|---|---|---|
| `cargo test --lib --locked` | `7 passed` | **`13 passed; 0 failed`** (0 warnings) |
| `cargo fmt --check` | Belum dicek | `BLOCKED` (komponen `rustfmt` tidak ada di image `rust:bookworm`) |
| `npm run build` (`tsc && vite build`) | Lulus (`npm install`) | **Lulus** (`npm ci` + `package-lock.json`) |
| `APP_ENV=production` + dev seed | Tetap start (tidak aman) | **Fail-closed (exit panic)** |
| Login brute force (12× gagal) | Semua `401` | `10× 401`, lalu **`429` (`Retry-After: 59s`)** |
| SSE `?token=<session>` | `200` (berisiko bocor) | **`401` ditolak** |
| SSE one-time `?ticket=` | Belum ada | **1× `200 text/event-stream`, replay `401`** |
| SSE `HttpOnly` cookie | Belum ada | **`200 text/event-stream`** |
| Outbox event status | Langsung `PUBLISHED` | **`PENDING` → dispatched `PUBLISHED` (`attempts=1`)** |
| Pagination `/orders, /payments, /receipts, /audit-logs` | Tanpa count/offset | **`limit`/`offset` + `X-Total-Count`** |
| Security headers Nginx | Tidak ada | **Lengkap (`DENY`, `nosniff`, `CSP`, `Referrer`, `Permissions`)** |

## 6. Hasil Docker & Regresi API
- `pos-postgres`: `healthy`, `mem_limit=512m`, `log=10m×5`, network `pos_pos_internal` (`internal: true`).
- `pos-backend`: `healthy`, `mem_limit=512m`, `log=10m×5`, network `pos_pos_internal` + `pos_pos_edge`.
- `pos-frontend`: `healthy`, `mem_limit=128m`, `log=10m×5`, network `pos_pos_edge`, port `127.0.0.1:3000->80`.
- Regresi API: Login 8 role, logout revocation (`401`), RBAC (`401`/`403`), order create + idempotency replay, KDS/BDS routing, cash payment, inventory deduction (`-18g`), webhook HMAC invalid (`401`), refund RBAC (`403`/`200`), report `reconciled == true` → **SEMUA `PASS`**.

## 7. Git Baseline
- Repository diinisialisasi pada branch `main` dengan baseline pra-hardening commit `cde2fa0`.
- `.gitignore` melindungi `.env`, `*.dump`, `*.bak`, `*.sql.gz`, `target/`, `node_modules/`, `dist/`.
- Tidak ada remote yang diubah atau push yang dilakukan.

## 8. Temuan Terbuka & Risiko Residual
- **`FINDING-010` (Low):** *Doc drift* minor pada `docs/03-atomic-design-mapping.md` dan `docs/04-api-and-database-mapping.md`.
- **`FINDING-012` (Info):** Log *slow statement* migrasi awal `0001_initial_schema.sql`.
- **`FINDING-013` (Info):** Pembayaran elektronik masih `SANDBOX` (bukan live provider).
- **`FINDING-014`..`FINDING-017` (GOWA):** Belum diubah sesuai aturan — wajib ditangani saat tahap integrasi GOWA disetujui.
- **Risiko residual:**
  - `RateLimiter` dan `SseTicketStore` bersifat in-memory (cocok untuk single-instance; perlu Redis bila nanti horizontal scaling multi-replica).
  - TLS termination (`HTTPS`) belum aktif di lingkungan dev lokal; `COOKIE_SECURE=true` wajib diaktifkan di balik reverse proxy TLS produksi.

## 9. Production Readiness Assessment
**POS Baseline (internal/staging):** **MEMADAI** setelah hardening `FINDING-001`..`FINDING-009` terverifikasi.  
**Production Go-Live:** **BELUM** sampai TLS/HTTPS produksi, secret nyata, penonaktifan `ENABLE_DEV_SEED=false`, provider pembayaran live (jika dibutuhkan), serta penutupan `FINDING-014`..`FINDING-017` untuk GOWA selesai dan disetujui Product Owner.
