# GOWA Audit 11 — WhatsApp Device Audit

**Tanggal Audit:** 2026-12-20  
**Mode:** READ-ONLY (tidak melakukan pairing/login tanpa persetujuan operator)

## 1. Bukti Aktual dari Container & API GOWA

Dari `docker logs pos-gowa-sandbox`:
```text
time="2026-12-20T05:29:45Z" level=info msg="[DEVICE_MANAGER] discovered 0 device records in registry"
time="2026-12-20T05:29:45Z" level=info msg="[DEVICE_MANAGER] discovered 0 device records in store"
time="2026-12-20T05:29:47Z" level=warning msg="auto-connect skipped: no devices available"
```
Dari `GET http://pos-gowa-sandbox:3000/devices` (Basic Auth):
```json
{"code":"SUCCESS","message":"List devices","results":{"data":[],"pagination":{"limit":0,"offset":0,"total":0}}}
```
Dari `GET http://pos-gowa-sandbox:3000/devices/pos-sandbox-1/status` (Basic Auth):
```json
{"code":"NOT_FOUND","message":"device not found"}
```
Dari PostgreSQL `whatsapp_device_configs`:
- `outlet_id=00000000-0000-0000-0000-000000000001`, `device_id='pos-sandbox-1'`, `enabled=false`, `sandbox_mode=true`, `device_jid=NULL`.

## 2. Kesimpulan Status Device

- Log `discovered 0 device records` dan `auto-connect skipped` **bukan error server** — ini kondisi normal karena **belum ada WhatsApp device yang didaftarkan atau di-pairing**.
- Pesan `Panic recovered in middleware: device not found` pada log GOWA (`05:41:29Z` dan `05:45:14Z`) berasal dari pola Fiber error handling GOWA (`utils.PanicIfNeeded`) ketika POS/audit memanggil `/devices/pos-sandbox-1/status` untuk slot yang belum dibuat. Tidak menyebabkan crash atau restart container.

## 3. Readiness Perilaku Multi-Device & Lifecycle

| Aspek | Implementasi di Source | Status Verifikasi |
|---|---|---|
| Device registry & persistent SQLite store | Volume `pos_gowa_sandbox_storages` (`whatsapp.db`, `chatstorage.db` mode `600`) | **IMPLEMENTED** |
| Slot creation (`POST /devices`) & QR pairing (`GET /devices/:id/login`) | `ui/rest/device.go:25, 30` (QR dilindungi `APP_STATICS_REQUIRE_AUTH=true`) | **BLOCKED** (menunggu persetujuan operator) |
| Auto-connect & reconnect | `event_handler.go:60-76` (`reconnectsByItself`) | **BLOCKED** (belum ada device paired) |
| Remote logout / disconnect handling | `event_handler.go:262-291`, `event_device.go:158-167` | **IMPLEMENTED** (gap: POS belum memproses event `device.*` tanpa `device_jid`) |
| Multiple devices → multi-outlet mapping | `whatsapp_device_configs` UNIQUE `device_id`, `device_jid`, `outlet_id` | **PARTIALLY VERIFIED** (skema siap, baru 1 outlet) |
| Device JID binding di POS | `PUT /api/v1/integrations/whatsapp/config` (`device_jid`) | **IMPLEMENTED** (belum terisi karena belum pairing) |
