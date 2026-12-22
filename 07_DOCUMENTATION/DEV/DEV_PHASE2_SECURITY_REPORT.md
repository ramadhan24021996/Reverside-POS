# DEV PHASE 2 — SECURITY REPORT

**Cakupan:** Pengujian lokal pada `pos_dev_test` tanpa menyentuh sistem eksternal atau Production.

| Pengujian | Bukti Observasi | Status |
|---|---|---|
| Unauthenticated API access | `GET /api/v1/orders` → HTTP `401` | **PASS** |
| Invalid password login | `POST /api/v1/auth/login` → HTTP `401` | **PASS** |
| RBAC `CASHIER` ubah `settings` | `PUT /api/v1/settings` → HTTP `403` | **PASS** |
| RBAC `CASHIER` ubah config WhatsApp | `PUT /api/v1/integrations/whatsapp/config` → HTTP `403` | **PASS** |
| Isolasi lintas outlet (2 outlet) | `CROSS_OUTLET_GET=404`, `CROSS_OUTLET_CHECK=404`, `CROSS_OUTLET_EXPIRE=404` | **PASS** |
| CORS desktop Tauri (`tauri://localhost`) | `access-control-allow-origin: tauri://localhost` | **PASS** |
| SQL injection probe (`login`) | Username `' OR 1=1 --` → HTTP `401` | **PASS** |
| SQL injection probe (`orders?status=`) | Parameter terikat SQLx → HTTP `200` (tanpa SQL error / bypass) | **PASS** |
| Invalid Midtrans webhook signature | `POST /api/v1/webhooks/midtrans` (`signature_key=bad`) → HTTP `401` | **PASS** |
| GOWA webhook tanpa signature | `POST /api/v1/webhooks/gowa` → HTTP `404` (endpoint tidak terdaftar pada path tersebut / tidak terbuka tanpa validasi) | **PASS** |
| Secret hygiene | Tidak ada secret/password/connection string tercetak pada log laporan | **PASS** |

**Status Security:** **`PASS`**
