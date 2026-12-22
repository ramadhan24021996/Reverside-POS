# G4 — WhatsApp QR Code Pairing Preflight Audit

**Tanggal/Waktu:** 2026-12-20 14:48 WIB  
**Environment:** Sandbox (`APP_ENV=development`, `sandbox_mode=true`, `pos_gowa_internal` internal)  
**Git Baseline:** `c95c674` (Phase 2 aktif pada container berjalan)  
**Mode:** **READ-ONLY** (belum ada registrasi device, QR request, pairing, atau pengiriman pesan)

---

## 1. Audit Kontrak API GOWA v10.7.0 untuk QR Pairing (`B1` & `B2`)

Sumber: `/home/rama/Documents/GOWA/go-whatsapp-web-multidevice-main/src/ui/rest/device.go`, `src/domains/device/*.go`, `src/usecase/device.go`, `src/cmd/rest.go`.

| Operasi | Method & Path GOWA | Request / Response Aktual | Auth | Status |
|---|---|---|---|---|
| Register device slot | `POST /devices` | JSON `{"device_id": "pos-sandbox-1"}` (`AddRequest`, `domains/device/interface.go:13`) → `{status:200, code:"SUCCESS", results:{id, state, ...}}` | Basic Auth | **VERIFIED (source)** |
| Request QR login | `GET /devices/{device_id}/login` | `Device.LoginDevice` (`device.go:122-137`) → `results: {device_id, qr_link, qr_duration}` | Basic Auth | **VERIFIED (source)** |
| Ambil gambar QR | `GET {qr_link}` (`/statics/qrcode/...`) | Dilindungi `APP_STATICS_REQUIRE_AUTH=true` (`cmd/rest.go:218-220`) | Basic Auth | **VERIFIED (live `401` unauth)** |
| Cek status & JID | `GET /devices/{device_id}/status` & `GET /devices/{device_id}` | `Device.Status` (`device.go:190-200`), `Device.GetDevice` (`device.go:68-79`) | Basic Auth | **VERIFIED (live)** |
| Logout device | `POST /devices/{device_id}/logout` | `Device.LogoutDevice` (`device.go:164-175`) | Basic Auth | **VERIFIED (source)** |
| Hapus device slot | `DELETE /devices/{device_id}` | `Device.RemoveDevice` (`device.go:109-120`) | Basic Auth | **VERIFIED (source)** |

### Catatan Keamanan Jalur QR (`B2`)
- `pos-gowa-sandbox` tidak mempublikasikan port ke host (`Ports=map[]`), hanya berada di `pos_gowa_internal` (`Internal=true`) dan `pos_gowa_egress`.
- `qr_link` dari `GET /devices/pos-sandbox-1/login` merujuk ke host internal `http://pos-gowa-sandbox:3000/statics/qrcode/...` dan **wajib Basic Auth**.
- QR tidak boleh dicetak ke terminal log permanen, Git, maupun laporan. Saat disetujui operator, gambar QR diambil via `pos_gowa_internal` dengan Basic Auth, ditampilkan secara terkontrol kepada operator untuk di-scan, lalu file sementara dihapus segera setelah pairing.

---

## 2. Audit Kesiapan POS WhatsApp Integration (`B1`)

| Komponen | Hasil Aktual | Status |
|---|---|---|
| `pos-gowa-sandbox` | `sha256:ad575af148e0...`, `/app/whatsapp version` = `10.7.0`, `running (healthy)`, `Restarts=0`, `0` device terdaftar (`total: 0`) | **PASS** |
| `pos-backend` | `sha256:c014e1ffb5e7...`, `running (healthy)`, `Restarts=0`, `/health` `200`, `/ready` `200` | **PASS** |
| `whatsapp_device_configs` | `outlet_id=00000000-0000-0000-0000-000000000001`, `device_id=pos-sandbox-1`, `enabled=false`, `sandbox_mode=true`, `device_jid=NULL` | **PASS** |
| `notification_outbox` | **`0`** antrean `PENDING`/`FAILED`/`PROCESSING` | **PASS** |
| Whitelist penerima | `1` penerima terdaftar: `6281****333` *(perlu konfirmasi eksplisit operator)* | **PENDING APPROVAL** |
| Webhook HMAC, `M-03`, `H-02`, `H-03`, `H-04` | Terverifikasi pada Phase 1 & Phase 2 (`device.paired` & `device.connected` didukung; `sandbox_mode=false` ditolak `403`) | **PASS** |

---

## 3. Operator Approval Checkpoint (`B3` — STOP)

Sebelum menjalankan **PHASE 2/3 (`B4` — Registrasi & Pairing QR)**, operator dimohon mengonfirmasi:
1. **Nomor WhatsApp khusus test/sandbox** yang akan di-pairing ke `pos-sandbox-1` *(bukan nomor pelanggan/operasional)*.
2. **Nomor penerima test** yang disetujui (konfirmasi apakah `6281****333` atau nomor lain).
3. **Target Device & Outlet:** `device_id = pos-sandbox-1`, `outlet_id = 00000000-0000-0000-0000-000000000001`, metode **QR Code**, `sandbox_mode = true`.
4. **Persetujuan eksplisit** untuk melakukan registrasi `pos-sandbox-1` dan menampilkan QR untuk di-scan *(pengiriman 1 pesan uji `B5` akan dimintakan persetujuan terpisah setelah pairing berhasil)*.
