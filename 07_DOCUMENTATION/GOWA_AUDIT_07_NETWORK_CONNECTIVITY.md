# GOWA Audit 07 — Docker Network Connectivity Audit

**Tanggal Audit:** 2026-12-20  
**Metode:** Inspeksi Docker + ephemeral container `curlimages/curl:latest` pada network `pos_gowa_internal` (tanpa memasang `curl` pada container POS)

## 1. Keanggotaan Network `pos_gowa_internal`

```text
pos-backend        192.168.32.2/20
pos-gowa-sandbox   192.168.32.3/20
```
- Driver: `bridge`, `Internal=true`, Subnet: `192.168.32.0/20`.

## 2. Hasil Pengujian Berlapis

| Lapisan | Uji | Hasil | Status |
|---|---|---|---|
| **DNS Resolution** | `getent hosts pos-gowa-sandbox` dari `pos-backend` | `192.168.32.3 pos-gowa-sandbox` | **VERIFIED** |
| **TCP & HTTP Forward** | `curl -i --max-time 10 http://pos-gowa-sandbox:3000/health` | `HTTP/1.1 200 OK`, body: `OK` | **VERIFIED** |
| **TCP & HTTP Reverse** | `curl -i --max-time 10 http://pos-backend:8080/health` | `HTTP/1.1 200 OK`, body: `{"service":"pos-backend","status":"ok"}` | **VERIFIED** |
| **Auth Enforcement (`/devices`)** | Tanpa kredensial | `HTTP_CODE=401` | **VERIFIED** |
| **Auth Enforcement (`/statics`)** | `GET /statics/qrcode/test.png` tanpa kredensial | `STATICS_UNAUTH_HTTP=401` | **VERIFIED** |
| **Authenticated API Read** | `GET /devices` dengan Basic Auth dari `.env.gowa` (secret tidak dicetak) | `HTTP_CODE=200`, `{"code":"SUCCESS","message":"List devices","results":{"data":[],"pagination":{"limit":0,"offset":0,"total":0}}}` | **VERIFIED** |
| **Authenticated Device Status** | `GET /devices/pos-sandbox-1/status` dengan Basic Auth | `HTTP_CODE=404`, `{"code":"NOT_FOUND","message":"device not found"}` (wajar: device belum didaftarkan/pairing) | **VERIFIED** |
| **Host Port Isolation** | `docker inspect pos-gowa-sandbox` `Ports` / `PortBindings` | `map[]` (tidak ada port dipublikasikan ke host/LAN) | **VERIFIED** |

## 3. Catatan Keamanan Jaringan
- `pos-gowa-sandbox` memiliki 2 interface: `pos_gowa_internal` (`Internal=true` untuk komunikasi dengan `pos-backend`) dan `pos_gowa_egress` (`bridge` untuk koneksi keluar WhatsApp Web).
- `pos-gowa-sandbox` **tidak** berada pada `pos_pos_internal` sehingga terisolasi penuh dari PostgreSQL (`pos-postgres`).
- Tidak ditemukan kendala DNS, TCP, routing, maupun autentikasi antar container.
