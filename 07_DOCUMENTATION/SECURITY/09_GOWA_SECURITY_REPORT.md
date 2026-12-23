# 09 — GOWA SECURITY REPORT (SEC-1)

**Mode:** Non-invasive (tanpa pairing QR, logout, delete device, atau kirim pesan).

| Test | Endpoint | Actual | Status |
|---|---|---|---|
| Unauthenticated devices access | `GET http://pos-gowa-sandbox:3000/app/devices` | `401` | **`PASS`** |
| Invalid Basic Auth | `GET http://pos-gowa-sandbox:3000/app/devices` (`bad:creds`) | `401` | **`PASS`** |
| Unauthenticated statics/QR | `GET http://pos-gowa-sandbox:3000/statics/` | `401` | **`PASS`** |
| Invalid webhook HMAC | `POST /api/v1/integrations/whatsapp/webhook` (`sha256=deadbeef`) | `401` | **`PASS`** |
| Host port exposure | `docker inspect pos-gowa-sandbox` | `Ports=map[]` (internal only) | **`PASS`** |
| Container privilege | `docker inspect pos-gowa-sandbox` | `User=root`, `CapDrop=[]`, `RO=false`, `Pids=<nil>` | **`CONFIRMED` (`POS-SEC-002`)** |
