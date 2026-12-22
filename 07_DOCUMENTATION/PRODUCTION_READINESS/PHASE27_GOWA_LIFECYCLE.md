# PHASE 27 — GOWA LOCAL LIFECYCLE AUDIT

- **Status:** **`BLOCKED` (Lifecycle Root Cause Terverifikasi — Menunggu Persetujuan Start/Pairing)**
- **File Diperiksa:** [docker-compose.gowa.sandbox.yml](file:///home/rama/Documents/POS/docker-compose.gowa.sandbox.yml) (baris `1–71`).
- **Root Cause `Exited (0)`:**
  - Baris `19`: `restart: "on-failure"`
  - Container mengalami shutdown **graceful** (`ExitCode=0`, `OOM=false`, log `Received terminated — shutting down` pada `2026-12-20T14:07:41Z`).
  - Karena `pos-frontend`, `pos-backend`, dan `pos-postgres` memakai `unless-stopped`, ketiganya otomatis hidup kembali setelah host reboot; sedangkan `pos-gowa-sandbox` (`on-failure`) sengaja tetap berhenti setelah clean exit `0`.
- **Audit Keamanan Konfigurasi (PASS):**
  - Tidak ada port host terekspos (internal Docker network `pos_gowa_internal` + `gowa_egress`).
  - Database SQLite terpisah (`file:storages/whatsapp.db?_foreign_keys=on`).
  - `APP_STATICS_REQUIRE_AUTH="true"`, `APP_ALLOW_UNAUTHENTICATED="false"`, `APP_UI_ENABLED="false"`, `APP_UI_AUTO_UPDATE="false"`.
  - Send pacing aktif (`20,40,80`), resource limit `512m` / `1.0` CPU, log rotation `10m x 5`.
- **Rekomendasi Perubahan Terkecil (Belum Diterapkan Tanpa Persetujuan):**
  - Ubah baris `19` dari `restart: "on-failure"` → `restart: "unless-stopped"` agar sejajar dengan 3 service POS lain saat host reboot.
- **Dilarang / Belum Dilakukan:** Tidak menyalakan container, tidak pairing QR, tidak mengirim pesan WhatsApp.
