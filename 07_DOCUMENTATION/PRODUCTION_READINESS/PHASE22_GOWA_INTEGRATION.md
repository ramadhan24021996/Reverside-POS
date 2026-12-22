# PHASE 22 — GOWA INTEGRATION

- **Status:** **`BLOCKED` (Root Cause Terkonfirmasi — Menunggu Persetujuan Start/Pairing)**
- **Verifikasi `docker-compose.gowa.sandbox.yml:19`:** `restart: "on-failure"`
- **Akar Masalah `Exited (0)`:** Graceful shutdown (`Received terminated — shutting down`) pada `2026-12-20T14:07:41Z` (`ExitCode=0`, `OOM=false`). Karena policy `on-failure` (bukan `unless-stopped`), Docker sengaja tidak me-restart container setelah host reboot.
- **Konfigurasi DB:** `whatsapp_device_configs` → `enabled=false|sandbox=true|jid_set=false`.
- **STOP Condition:** Tidak menyalakan container, tidak mengubah Compose, tidak melakukan pairing QR atau pengiriman pesan eksternal tanpa persetujuan operator.
