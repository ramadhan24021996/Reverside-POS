# G4 Preflight Audit (PHASE A — READ-ONLY)

**Tanggal/Waktu:** 2026-12-20 14:42 WIB  
**Environment:** Sandbox (`APP_ENV=development`, `sandbox_mode=true`, `pos_gowa_internal` internal)  
**Git Commit Baseline:** `c95c674` (dengan perubahan Phase 1 & Phase 2 aktif pada working tree dan image berjalan)  
**Mode:** **READ-ONLY** (tidak ada perubahan file, restart container, pairing WhatsApp, maupun pengiriman pesan)

---

## 1. Identitas Image & Status Container Aktual

| Container | Image ID (ringkas) | Status / Health | Restarts | Host Ports | Started (UTC) |
|---|---|---|---|---|---|
| `pos-backend` | `sha256:c014e1ffb5e70e02...` | `running` / `healthy` | `0` | `127.0.0.1:8080` | `2026-12-20T06:41:23Z` |
| `pos-postgres` | `sha256:38fc304aa5b136f2...` (`postgres:16-alpine`) | `running` / `healthy` | `0` | *(tertutup / `map[]`)* | `2026-12-20T06:49:20Z` |
| `pos-frontend` | `sha256:4f7205db981293fb...` | `running` / `healthy` | `0` | `127.0.0.1:3000` | `2026-12-20T05:21:00Z` |
| `pos-gowa-sandbox` | `sha256:ad575af148e05623...` | `running` / `healthy` | `0` | *(tertutup / `map[]`)* | `2026-12-20T06:43:03Z` |

---

## 2. Hasil Pemeriksaan G4.1 (Preflight Audit)

| Test Case | Command / API yang Digunakan | Expected Result | Actual Result | Status |
|---|---|---|---|---|
| GOWA container health & version | `docker exec pos-gowa-sandbox /app/whatsapp version` & `docker inspect` | `10.7.0`, `healthy` | `10.7.0`, `running (healthy)` | **PASS** |
| GOWA Basic Auth enforcement | `curl -sS -o /dev/null http://pos-gowa-sandbox:3000/devices` (tanpa & dengan Basic Auth) | Unauth `401`, Auth `200` | Unauth **`401`**, Auth **`200`** | **PASS** |
| GOWA device registration | `GET http://pos-gowa-sandbox:3000/devices` (Auth) | `0` device (tidak ada device tak terduga) | `total: 0`, `data: []` | **PASS** |
| POS Backend health & readiness | `GET http://pos-backend:8080/health` & `/ready` | `200 ok` & `200 ready` | `200 ok` & `200 {"database":"connected","status":"ready"}` | **PASS** |
| `whatsapp_device_configs` | Query `psql` pada `pos_cafe_resto` | 1 baris outlet sandbox, `device_id=pos-sandbox-1`, `sandbox_mode=true`, `enabled=false`, `device_jid=NULL` | `outlet_id=00000000-0000-0000-0000-000000000001`, `device_id=pos-sandbox-1`, `enabled=f`, `sandbox_mode=t`, `has_jid=f`, `config_ref=env:GOWA_SANDBOX` | **PASS** |
| Recipient whitelist | Query `psql` masked `allowed_test_recipients` | Whitelist sandbox terisi & siap diverifikasi operator | `whitelist_count=1` (`6281****333`), `has_low_stock_recipient=t` | **PASS** *(perlu konfirmasi operator)* |
| `notification_outbox` (no pending leak) | `SELECT count(*) FROM notification_outbox WHERE status IN ('PENDING','FAILED','PROCESSING')` | `0` pesan pending yang bisa terkirim otomatis saat `enabled=true` | **`0`** (`DEAD_LETTER=4`, `DELIVERED=1`) | **PASS** |
| `notification_logs` & `whatsapp_webhook_inbox` | Query status agregat `psql` | Konsisten, tanpa PII/secret | `logs`: `DELIVERED=1, FAILED=4, SKIPPED=4`; `inbox`: `PROCESSED=2` | **PASS** |
| Webhook HMAC, idempotency, ACK & device-to-outlet binding | Inspeksi `gowa.rs`, `integrations.rs`, `send_idempotency.go`, `event_receipt.go` | Kontrak cocok, fail-closed, no secret print | Terverifikasi pada Phase 1 & Phase 2 (`5/5` live probes & `37/37` Rust + Go `usecase`/`whatsapp` PASS) | **PASS** |

---

## 3. Verifikasi Kontrak API GOWA Aktual untuk G4.3 (Tanpa Tebakan)

Dari source code GOWA (`/home/rama/Documents/GOWA/go-whatsapp-web-multidevice-main/src/ui/rest/device.go` & `src/domains/device/*.go`):
- **Daftarkan slot device:** `POST /devices` dengan body JSON `{"device_id": "pos-sandbox-1"}` (Basic Auth).
- **Ambil QR pairing:** `GET /devices/pos-sandbox-1/login` → mengembalikan `results.qr_link` & `results.qr_duration` *(atau `POST /devices/pos-sandbox-1/login/code` dengan `{"phone": "<nomor_test_yang_dipairing>"}` untuk pairing code)*.
- **Cek status & JID:** `GET /devices/pos-sandbox-1/status` atau `GET /devices/pos-sandbox-1`.
- **Aktivasi konfigurasi POS (`G4.4`):** `PUT /api/v1/integrations/whatsapp/config` (sebagai `OWNER`) dengan `device_id: "pos-sandbox-1"`, `device_jid: "<jid_ter_normalisasi>"`, `enabled: true` (`sandbox_mode` tetap `true`; `sandbox_mode=false` ditolak `403`).

---

## 4. Ringkasan Kesiapan G4, Risiko & Approval Checkpoint (`PHASE B`)

### 1) Current G4 Readiness
- **Infrastruktur, Keamanan & Kontrak Kode:** **SIAP (`PASS`)** — tidak ada pesan `PENDING`/`FAILED`/`PROCESSING` di outbox, tidak ada device tak terduga di GOWA, dan `sandbox_mode=true` terkunci di server.
- **Status Gate G4 Saat Ini:** **`BLOCKED`** — menunggu prasyarat & persetujuan eksplisit operator sebelum `G4.3` (pairing) dan `G4.5` (pengiriman 1 pesan uji).

### 2) Missing Prerequisites
1. Nomor WhatsApp **khusus test/sandbox** yang akan di-pairing ke slot `pos-sandbox-1` (bukan nomor pelanggan atau operasional utama).
2. Konfirmasi operator bahwa nomor penerima whitelist saat ini (`6281****333`) adalah nomor penerima test resmi yang disetujui untuk menerima **tepat 1 pesan uji**.
3. Ketersediaan operator untuk melakukan scan QR (atau memasukkan pairing code) secara manual.

### 3) Exact Operator Approvals Required (G4.2 Checkpoint)
Sebelum eksekusi `G4.3`–`G4.6`, operator wajib menyetujui secara eksplisit:
- **Device ID:** `pos-sandbox-1`
- **Sandbox Outlet:** `00000000-0000-0000-0000-000000000001` (`MAIN` — `Kopi Senja & Kitchen`)
- **WhatsApp Test Number Being Paired:** *(menunggu input/konfirmasi operator — bukan nomor pelanggan/operasional)*
- **Test Recipient Number (masked):** `6281****333` *(konfirmasi apakah nomor ini yang dipakai atau diganti nomor test lain)*
- **Number of Messages to be Sent:** **Tepat 1 (satu)** pesan uji via `POST /api/v1/integrations/whatsapp/test`
- **Expected Webhook Events:** `device.paired`, `device.connected`, `message.ack` (`delivered`, lalu `read` bila dibuka)
- **Potential Risks:**
  - Koneksi WhatsApp Web sandbox terputus/terblokir sementara jika memakai nomor yang sensitif terhadap anti-spam.
  - Perubahan status `enabled=true` pada outlet sandbox (mitigasi: `sandbox_mode=true` tetap aktif sehingga hanya nomor whitelist yang bisa menerima pesan, dan `notification_outbox` saat ini memiliki `0` antrean `PENDING`/`FAILED`).
- **Rollback Procedure:**
  1. Nonaktifkan integrasi pada POS: `PUT /api/v1/integrations/whatsapp/config` dengan `{"enabled": false}`.
  2. Logout / hapus slot device di GOWA bila perlu: `POST /devices/pos-sandbox-1/logout` atau `DELETE /devices/pos-sandbox-1`.
  3. Data transaksi & backup `/home/rama/backups/pos-phase2/` tetap utuh.

### 4) Identified Risks & Known Limitations
- Belum ada bukti empiris `G4`–`G5` karena pairing belum pernah dilakukan.
- Saat pairing QR dilakukan via jaringan internal `pos_gowa_internal`, link gambar QR (`qr_link`) hanya dapat diakses dari network internal atau via pipe aman ke operator tanpa menyimpan file/log QR di repo atau laporan.

### 5) Recommended Next Action
1. Operator mengonfirmasi **nomor WhatsApp test** yang akan di-pairing (serta metode pilihan: **QR scan** atau **pairing code**).
2. Operator mengonfirmasi nomor penerima whitelist `6281****333` (atau memberikan nomor penerima test pengganti).
3. Operator memberikan persetujuan eksplisit untuk **Tahap C (`G4.3`–`G4.6`)**: registrasi `pos-sandbox-1`, pairing manual, aktivasi `enabled=true` (`sandbox_mode=true`), kirim tepat **1 pesan uji**, verifikasi webhook ACK asli, dan uji restart/reconnection `pos-gowa-sandbox`.
