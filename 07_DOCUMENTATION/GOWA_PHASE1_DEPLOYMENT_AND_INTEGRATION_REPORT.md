# GOWA Phase 1 — Sandbox Deployment & Integration Verification Report

**Project:** POS Cafe & Resto ↔ GOWA v10.7.0  
**Tanggal:** 2026-12-20  
**Working Directory:** `/home/rama/Documents/POS`  
**Mode:** Controlled Sandbox Deployment + Non-Destructive Live Probes + Ephemeral Isolated Integration Stack  

---

## 1. Ringkasan Eksekusi

| Tahap | Status | Bukti Utama |
|---|---|---|
| **Backup sebelum deploy** | **PASS** | Binary aktif `pos-backend` (`15.6 MB`, SHA-256 `cfdc8d20...`) + `migrations/` (`61.4 kB`) + `pg_dump -Fc` (`168 KB`, `TOC_ENTRIES=334`). *(Catatan: `docker commit` gagal karena manifest image lama sudah ter-prune oleh containerd store; backup biner via `docker cp` berhasil.)* |
| **Deploy terkontrol (`backend` saja)** | **PASS** | `docker compose -f docker-compose.yml up -d --no-deps --build backend` selesai dalam `15s`. `pos-postgres`, `pos-frontend`, dan `pos-gowa-sandbox` **tidak di-restart** (timestamp `StartedAt` identik). |
| **Health & Readiness live** | **PASS** | `pos-backend` `running (healthy)`, `Restarts=0`, `/health` → `200`, `/ready` → `200 {"database":"connected","status":"ready"}`. |
| **M-01 Live Fail-Closed Probes** | **PASS** | Empty `GOWA_WEBHOOK_SECRET` → exit `101` (`PRODUCTION FAIL-CLOSED`); weak `GOWA_BASIC_AUTH` (`gowa:short`) → exit `101` (`PRODUCTION FAIL-CLOSED`). |
| **M-02 Live Env Parity** | **PASS** | `GOWA_BASE_URL='http://pos-gowa-sandbox:3000'`, `BASIC_AUTH` (`LEN=34`) & `WEBHOOK_SECRET` (`LEN=43`) **MATCH** dengan `.env.gowa` & `pos-gowa-sandbox` tanpa mencetak nilai secret. |
| **M-03 Live Negative Webhook Matrix** | **PASS (10/10)** | Missing header `401`, expired ts `401`, bad ts sig `401`, bad hub sig `401`, >256 KB `413`, `message.ack` tanpa `device_jid` `400`, `device.logged_out` tanpa identitas `400`, invalid `device_id` `400`, unknown `device_id` `403` (`device.disconnected` & `device.paired`). |
| **Isolated Integration Tests (2 Outlet, Replay, ACK, Retry, Recovery)** | **PASS (15/15 + Recovery)** | Dijalankan pada `pos-inttest-pg` + `pos-inttest-backend` sementara (`pos_inttest_net`, internal, sudah dibersihkan). |
| **Keutuhan Database Aktif `pos_cafe_resto`** | **PASS** | Baseline identik sebelum & sesudah: `orders=7`, `payments=6`, `outbox=5`, `inbox=2`. |

---

## 2. Bukti Uji Integrasi Terisolasi (Fokus yang Sebelumnya Belum Terbukti)

Dijalankan terhadap image hasil build terbaru **`pos-backend:latest`** (`sha256:b8394e4e621ac743...`) dengan PostgreSQL 16 terpisah dan `GOWA_BASE_URL=http://127.0.0.1:1` (simulasi GOWA mati total):

### A. Kontrak Identitas Perangkat (`M-03`) & Multi-Outlet (2 Outlet)
| Skenario | Expected | Actual | Status |
|---|---|---|---|
| `device.disconnected` tanpa `device_jid`, `device_id='wa-outlet-a'` | `200 RECEIVED` → `PROCESSED` (Outlet A) | `200 RECEIVED` → `PROCESSED` (`has_fp=t`) | **PASS** |
| `device.paired` dengan `device_jid=""`, `device_id='wa-outlet-b'` | `200 RECEIVED` → `PROCESSED` (Outlet B) | `200 RECEIVED` → `PROCESSED` (`has_fp=t`) | **PASS** |
| `device.connected` `device_jid` Outlet A + `device_id` Outlet B (mismatch) | `409 Conflict` | `409 CONFLICT` | **PASS** |
| `device.logged_out` dengan `device_jid` Outlet A | `200 RECEIVED` → `PROCESSED` (Outlet A) | `200 RECEIVED` → `PROCESSED` (`has_fp=t`) | **PASS** |
| Cross-outlet ACK: Outlet B mengirim `message.ack delivered` untuk `msg-iso-a-001` milik Outlet A | Outlet A tetap `SENT` | `status=SENT` (tidak tersentuh) | **PASS** |

### B. Replay Protection & Receipt Monotonicity
| Skenario | Expected | Actual | Status |
|---|---|---|---|
| Replay dengan `X-Webhook-Request-Id` sama | `200 duplicate_ignored:true` | `200 duplicate_ignored:true` | **PASS** |
| Replay dengan `request_id` baru tapi timestamp + body sama (`event_fingerprint`) | `200 duplicate_ignored:true` | `200 duplicate_ignored:true` | **PASS** |
| ACK `delivered` sah dari Outlet A | `DELIVERED`, `delivered_at` terisi | `DELIVERED\|true\|delivered` | **PASS** |
| ACK `read` sah dari Outlet A | `DELIVERED`, `read_at` terisi | `DELIVERED\|true\|read` | **PASS** |
| ACK `delivered` terlambat setelah `read` | Tidak regresi dari `read` | `DELIVERED\|true\|read` | **PASS** |

### C. Isolasi Kegagalan GOWA, Backoff/Dead-Letter & Stale-Lock Recovery
| Skenario | Hasil Aktual | Status |
|---|---|---|
| `GET /ready` saat GOWA mati total (`127.0.0.1:1`) | `200 {"database":"connected","status":"ready"}` | **PASS** |
| Outbox `PENDING` saat GOWA mati (`max_attempts=3`) | Retry dengan backoff hingga `DEAD_LETTER\|attempts=3\|max=3` | **PASS** |
| Stale outbox lock (`PROCESSING`, `locked_at = -5m`) + `docker restart` | Dipulihkan otomatis oleh worker → `DEAD_LETTER\|attempts=3` | **PASS** |
| Stale inbox lock (`PROCESSING`, `locked_at = -5m`) + `docker restart` | Dipulihkan otomatis oleh worker → `PROCESSED\|attempts=1` | **PASS** |

---

## 3. Status Container Aktif Pasca-Deploy

| Container | Status / Health | Restarts | Started (UTC) | Keterangan |
|---|---|---:|---|---|
| `pos-backend` | `running (healthy)` | `0` | `06:19:54Z` | Image baru `sha256:b8394e4e621ac743...` (Phase 1 aktif) |
| `pos-postgres` | `running (healthy)` | `0` | `04:10:31Z` | **Tidak disentuh** |
| `pos-frontend` | `running (healthy)` | `0` | `05:21:00Z` | **Tidak disentuh** |
| `pos-gowa-sandbox` | `running (healthy)` | `0` | `05:29:45Z` | **Tidak disentuh** |

Lokasi backup rollback: `/home/rama/.gemini/antigravity/brain/673843bb-25cf-4a08-99ce-f535192de914/scratch/backups/pre-phase1-deploy/` (`rollback-bin/pos-backend`, `rollback-bin/migrations`, `pos_pre_phase1_deploy.dump`).

---

## 4. Menuju Production — Apa yang Masih Tersisa

Phase 1 (`M-01`, `M-02`, `M-03`, dan rekonsiliasi versi `v3.8.0` vs `v10.7.0`) **kini aktif dan terverifikasi di sandbox**. Untuk menyatakan sistem benar-benar **Production Ready**, sisa langkah wajib yang **belum** diuji karena membutuhkan persetujuan operator / perangkat uji:

1. **WhatsApp Pairing & Live E2E (`BLOCKED`):** Pairing nomor test resmi ke slot `pos-sandbox-1`, bind `device_jid`, kirim 1 pesan test terkontrol → verifikasi `results.message_id` → verifikasi webhook `message.ack` asli dari WhatsApp (`delivered` → `read`) → verifikasi auto-reconnect setelah `pos-gowa-sandbox` restart.
2. **Transaksi Kasir Nyata → Outbox → GOWA:** Uji 1 alur `ORDER_CREATED` → `ORDER_READY` → `PAYMENT_SUCCESS` → `RECEIPT_ISSUED` (dan `LOW_STOCK`) di sandbox dengan GOWA aktif maupun mati.
3. **Production Hardening (P2/P3):**
   - Tambahkan unit test Go khusus `GOWA-014` (`ChatJID` mismatch pasca-eviction) & `GOWA-015` (empty `MessageIDs`).
   - Aktifkan `APP_ENV=production`, `ENABLE_DEV_SEED=false`, `COOKIE_SECURE=true`, secret produksi baru, `cap_drop`/`no-new-privileges`/`pids_limit`, hapus port publish `5432`, dan tangani `SIGTERM` + `await` worker `JoinHandle` di `main.rs`.
   - Perbaiki item minor: guard `played`→`read` overwrite, validasi `device_id`/`low_stock_recipient` di `update_config`, dan baca `gowa_max_attempts` dari `Config` di `pos_hub.rs`/`inventory.rs`.
