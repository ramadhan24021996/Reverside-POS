# GOWA INTEGRATION REPORT (PHASE 6)

- **Objective:** Memvalidasi pairing, messaging, webhook, dan notifikasi POS ↔ GOWA dengan perangkat uji.
- **Environment:** `pos-gowa-sandbox` (`pos-gowa_sandbox`, tanpa port host).
- **Actual Result & Evidence:**
  - Container `pos-gowa-sandbox`: **`Exited (0) 46 hours ago`** (sengaja tidak dinyalakan tanpa otorisasi).
  - Database `whatsapp_device_configs`: `enabled=false|sandbox=true|jid_set=false`.
- **Cakupan Internal yang Sudah PASS (sebelumnya):**
  - `16/16` unit test Rust `services::gowa` (signature v10, `device_id` fallback, monotonicity ACK, backoff/dead-letter).
  - Failure isolation saat GOWA mati (`CASH` & `QRIS` tetap `SUCCEEDED`).
- **Status:** **`BLOCKED`** *(menunggu perangkat/nomor uji dan persetujuan operator untuk menyalakan & pairing).*
- **Risk Level:** MEDIUM (non-blocking bagi transaksi inti POS karena isolasi outbox).
- **Recommendation:** Jalankan pairing dengan nomor pengujian terpisah dan kirim pesan hanya ke nomor whitelist sandbox.
