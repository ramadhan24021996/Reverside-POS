# PHASE 3.5 — DEPLOYMENT REPORT (CONTROLLED SANDBOX)

**Project:** POS Cafe & Resto  
**Phase:** 3.5 — Controlled Sandbox Deployment (`pos-backend`, `pos-frontend`, Migration `0006`)  
**Mode:** `PAYMENT_PROVIDER=sandbox`, `PAYMENT_ENV=sandbox` (`APP_ENV=development`)  
**Git HEAD Baseline:** `c95c674ac27a23545500a085f9243a760ad49e62`

---

## 1. Ringkasan Eksekusi

Deployment terkontrol Phase 3.5 ke lingkungan sandbox POS telah dilaksanakan sesuai persetujuan operator:
- Hanya `pos-backend` dan `pos-frontend` yang di-deploy ulang menggunakan `docker compose -f docker-compose.yml up -d --no-deps --no-build backend frontend`.
- `pos-postgres` dan `pos-gowa-sandbox` **tidak** di-recreate atau disentuh.
- Tidak ada transaksi Midtrans live, tidak ada pairing WhatsApp, tidak ada pengiriman pesan WhatsApp, dan Production tidak diaktifkan.

---

## 2. Identitas Image & Tag Rollback

| Komponen | Role | Image / Tag | SHA-256 Image ID |
|---|---|---|---|
| `pos-backend` | Sebelum Phase 3.5 (Rollback Tag) | `pos-backend:pre-phase35` | `sha256:c014e1ffb5e70e028526a02b91b35634b32abf5dc2908c2bc84b6d162a8ba8e4` |
| `pos-backend` | Phase 3 Tested (Aktif) | `pos-backend:phase3-test` / `pos-backend:latest` | `sha256:1716044766f15b3c3ac5be9dfaaf6c7bde9ff94de8e7f4c4609d0130a3d08096` |
| `pos-frontend` | Sebelum Phase 3.5 (Rollback Tag) | `pos-frontend:pre-phase35` | `sha256:4f7205db981293fb9b5e7b72870858249636560c83028e3783cbff673f0ebf65` |
| `pos-frontend` | Phase 3 Build (Aktif) | `pos-frontend:phase3-deploy` / `pos-frontend:latest` | `sha256:e19f977f9d19c5c32e231c8a51e58e802438f99cde672361ed4bcb95c70dff0c` |
| `pos-postgres` | Tetap (Unchanged) | `postgres:16-alpine` | `sha256:38fc304aa5b136f221507ef048367b45c83eb46f171b72bb944de128966a79d6` |
| `pos-gowa-sandbox` | Tetap (Unchanged) | `pos-gowa_sandbox:latest` | `sha256:ad575af148e0562343d8ab30ee10d19596508ed8f8d701cc496a9f259067f13b` |

> **Catatan `pos-gowa-sandbox`:** Saat deployment awal dilakukan (`2026-12-20`), `pos-gowa-sandbox` terverifikasi `healthy` dengan container ID `52d8b9a29c2766d42ad09f5511a562227c8d276194ad2d23ee353ca5a487d6bf` (`Started=2026-12-20T06:43:03.734725502Z`). Setelah host server restart pada sesi lanjutan (`2026-12-22`), `pos-gowa-sandbox` berstatus `Exited (0)` dan sengaja tidak disentuh sesuai aturan larangan menyentuh/me-recreate container GOWA.

---

## 3. Verifikasi Post-Deployment

| Pemeriksaan | Hasil | Bukti |
|---|---|---|
| `pos-backend` container health | **PASS** | `Up ... (healthy)`, `Restarts=0`, `CapDrop=[ALL]`, `ReadOnly=true`, `PidsLimit=128`, `SecurityOpt=[no-new-privileges:true]` |
| `pos-frontend` container health | **PASS** | `Up ... (healthy)`, `Restarts=0`, `127.0.0.1:3000->80/tcp` |
| `pos-postgres` untouched & health | **PASS** | Container ID tetap `612ff01374460a407b4a4bb78f285e577637e18767bc16bc8700d8e79ad98478`, `PG_PORTS=map[5432/tcp:[]]` (port host tetap tertutup) |
| `GET /health` | **PASS** | HTTP `200` |
| `GET /ready` | **PASS** | HTTP `200` — `{"database":"connected","status":"ready"}` |
| `GET http://127.0.0.1:3000/` | **PASS** | HTTP `200` |
| Log `pos-backend` | **PASS** | Tidak ada panic, tidak ada SQL error, tidak ada secret leakage; `app_env=development dev_seed=true cookie_secure=false notif_worker=true` |
| Environment mode | **PASS** | `APP_ENV=development`, `GOWA_BASE_URL=http://pos-gowa-sandbox:3000`, tidak ada `MIDTRANS_*` override (default `PAYMENT_PROVIDER=sandbox`, `PAYMENT_ENV=sandbox`) |
