# GOWA Phase 2 — Final Sandbox Verification & WhatsApp Live E2E Preparation

**Project:** POS Cafe & Resto ↔ GOWA v10.7.0  
**Tanggal:** 2026-12-20  
**Working Directory:** `/home/rama/Documents/POS`  
**Mode:** Read-Only Verification terhadap stack Sandbox Phase 2 yang sudah berjalan (tanpa pairing atau pengiriman pesan WhatsApp)

---

## 1. Final Verification POS Backend Phase 2 (`PASS`)

| Pemeriksaan | Bukti Aktual | Status |
|---|---|---|
| **Identitas Image & Binary** | `pos-backend` (`sha256:c014e1ffb5e70e02...`) memiliki binary `/app/pos-backend` dengan SHA-256 **`ed72f0002b1caa78907cddb3253f32264431a7d1695bdc6ff1b18e74542e22c1`**, **identik byte-per-byte** dengan `pos-backend:phase2-test`. | **PASS** |
| **Container Hardening (`H-07`)** | `Status=running`, `Health=healthy`, `Restarts=0`, `Readonly=true`, `Tmpfs={"/tmp":""}`, `CapDrop=[ALL]`, `SecOpt=[no-new-privileges:true]`, `PidsLimit=128`, `StopTimeout=15`. | **PASS** |
| **Liveness & Readiness** | `GET http://127.0.0.1:8080/health` → `200 {"service":"pos-backend","status":"ok"}`; `GET /ready` → `200 {"database":"connected","status":"ready"}`. | **PASS** |
| **Live Negative Probes (`H-02`, `M-03`)** | Unauth webhook `401`, `>256 KB` `413`, `empty_ack_ids` `400` (`EMPTY_ACK_IDS`), `whitespace_ack_ids` `400`, `unknown_device_id` `403` (**5/5 PASS**). | **PASS** |
| **Log Runtime** | Tidak ada panic, error DB, atau kebocoran secret pada log `pos-backend`. | **PASS** |

---

## 2. Verifikasi PostgreSQL, Volume & Penutupan Port 5432 (`H-08` — `PASS`)

| Pemeriksaan | Bukti Aktual | Status |
|---|---|---|
| **Status Container** | `pos-postgres` (`postgres:16-alpine@sha256:38fc30...`), `Status=running`, `Health=healthy`, `Restarts=0`, `Started=2026-12-20T06:49:20Z`. | **PASS** |
| **Penutupan Port Host `5432`** | `Ports=map[]`; uji socket host `127.0.0.1:5432` → **`CLOSED (ConnectionRefusedError)`** (port `8080` & `3000` tetap `OPEN`). | **PASS** |
| **Konektivitas Internal** | `pg_stat_activity` hanya menunjukkan koneksi internal `pos_user` dari `192.168.16.3` (`pos-backend` via `pos_pos_internal`), dan `/ready` `200`. | **PASS** |
| **Volume & Backup** | Volume `pos_postgres_data` utuh (`/var/lib/docker/volumes/pos_postgres_data/_data`). Backup `/home/rama/backups/pos-phase2/pos_pre_pg_port_close.dump` (`169K`, **`334` TOC entries**) terverifikasi `pg_restore -l`. | **PASS** |
| **Integritas Skema & Data** | `_sqlx_migrations` versi `1`–`5` seluruhnya `success=t`. Row counts identik: `orders=7`, `payments=6`, `notification_outbox=5`, `notification_logs=9`, `whatsapp_webhook_inbox=2`, `whatsapp_device_configs=1`. | **PASS** |

---

## 3. Final Sandbox Integration Verification (`G3` — `PASS`)

| Pemeriksaan | Bukti Aktual | Status |
|---|---|---|
| **GOWA Container (`H-01`/`H-02` Build)** | `pos-gowa-sandbox` (`sha256:ad575af148e0...`, created `13:42:54+07`), `running (healthy)`, `Restarts=0`, `Ports=map[]`, `/app/whatsapp version` = **`10.7.0`**. | **PASS** |
| **Konektivitas Internal Dua Arah** | `pos_gowa_internal`: `pos-gowa-sandbox:3000/health` → `200 OK`; `pos-backend:8080/ready` dari `pos_gowa_internal` → `200 {"database":"connected","status":"ready"}`. | **PASS** |
| **Auth & Statics GOWA** | Unauth `/devices` → `401`; unauth `/statics/qrcode/test.png` → `401`; Auth `/devices` → `200` (`total: 0`). | **PASS** |
| **Environment Parity (tanpa secret)** | `GOWA_BASE_URL='http://pos-gowa-sandbox:3000'`, `BASIC_AUTH` **MATCH** (`.env.gowa` ↔ `pos-backend` ↔ `pos-gowa-sandbox`), `WEBHOOK_SECRET` **MATCH**. | **PASS** |
| **Frontend** | `pos-frontend` (`sha256:4f7205db9812...`) `running (healthy)`, `GET http://127.0.0.1:3000/` → `200`. | **PASS** |

---

## 4. Status Release Gates (`G1`–`G8`)

| Gate | Nama | Status | Keterangan |
|---|---|---|---|
| `G1` | Code Readiness (`H-01`–`H-06`) | **PASS** | Rust `37/37`, Go `usecase` + `infrastructure/whatsapp` PASS, `SIGTERM` `ExitCode=0` |
| `G2` | Infrastructure Readiness (`H-07`/`H-08`) | **PASS** | Hardening aktif di `pos-backend`, port `5432` tertutup, env parity MATCH |
| `G3` | Sandbox Deployment | **PASS** | Seluruh 4 container Phase 2 berjalan sehat dan terverifikasi live |
| `G4` | WhatsApp Live E2E | **BLOCKED** | Menunggu persetujuan operator & nomor WhatsApp test resmi |
| `G5` | POS Transaction E2E | **BLOCKED** | Menunggu `G4` |
| `G6` | Recovery Readiness | **PARTIALLY VERIFIED** | `SIGTERM`, stale-lock, & rollback backup siap; reconnect GOWA live menunggu `G4` |
| `G7` | Security Review | **PASS (Sandbox scope)** | 0 `CRITICAL`, 0 `HIGH`, 0 secret leak |
| `G8` | Operator Approval Production | **BLOCKED** | Production tetap **`NOT APPROVED`** |

---

## 5. Persiapan WhatsApp Live E2E (Gate `G4` & `G5` — Belum Dieksekusi)

### Kondisi Awal Saat Ini
- `pos-gowa-sandbox`: `0` device terdaftar (`GET /devices` → `total: 0`).
- `whatsapp_device_configs` (`outlet_id=00000000-0000-0000-0000-000000000001`):
  - `device_id='pos-sandbox-1'`
  - `enabled=false`
  - `sandbox_mode=true` (terkunci di server; `sandbox_mode=false` ditolak `403`)
  - `device_jid=NULL`
  - `allowed_test_recipients`: sudah berisi `1` nomor whitelist uji.

### Prasyarat Sebelum Eksekusi `G4` & `G5`
1. Konfirmasi operator untuk **pairing nomor WhatsApp khusus test/sandbox** (bukan nomor pelanggan/operasional utama).
2. Konfirmasi operator atas **1 nomor penerima test** yang tercantum di `allowed_test_recipients`.
3. Persetujuan eksplisit operator untuk memulai langkah pairing & pengiriman **1 pesan uji** + **1 alur transaksi kasir sandbox** (`ORDER_CREATED` → `ORDER_READY` → `PAYMENT_SUCCESS` → `RECEIPT_ISSUED`).

### Rencana Langkah Eksekusi Saat Disetujui (Runbook Terkontrol)
1. **Daftarkan slot & pairing (`GOWA` internal network saja):**
   - `POST http://pos-gowa-sandbox:3000/devices` (`{"device_id": "pos-sandbox-1"}`, Basic Auth).
   - `GET http://pos-gowa-sandbox:3000/devices/pos-sandbox-1/login` (atau pairing code) untuk scan QR oleh operator tanpa mengekspos QR/secret ke log.
2. **Bind `device_jid` & aktifkan sandbox outlet (`POS`):**
   - Ambil `jid` ter-normalisasi dari `GET /devices/pos-sandbox-1/status`.
   - `PUT /api/v1/integrations/whatsapp/config` (sebagai `OWNER`) dengan `device_id: "pos-sandbox-1"`, `device_jid: "<jid>"`, `enabled: true` (`sandbox_mode` tetap `true`).
3. **Uji `G4` (1 pesan test + ACK + Reconnect):**
   - `POST /api/v1/integrations/whatsapp/test` ke nomor whitelist → verifikasi `notification_outbox` (`SENT` + `results.message_id`) → verifikasi webhook `message.ack` asli dari GOWA (`DELIVERED` / `read`) → restart `pos-gowa-sandbox` dan pastikan auto-reconnect berhasil tanpa kirim ulang duplikat.
4. **Uji `G5` (POS Transaction E2E):**
   - Jalankan 1 order sandbox penuh untuk pelanggan dengan nomor whitelist → verifikasi `ORDER_CREATED`, `ORDER_READY`, `PAYMENT_SUCCESS`, `RECEIPT_ISSUED` tercatat dan terkirim hanya ke device/outlet yang tepat.
   - Simulasikan 1 transaksi saat `pos-gowa-sandbox` berhenti sementara → pastikan pembayaran POS tetap `200`/commit normal, lalu outbox pulih saat GOWA nyala kembali.

> **STATUS SAAT INI: `G3 SANDBOX VERIFIED` — Menunggu persetujuan operator dan konfirmasi nomor WhatsApp test untuk memulai Gate `G4` (Pairing & Live E2E).**
