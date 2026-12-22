# PHASE 34 — GOWA LIFECYCLE APPROVAL PACK (`PROD-B04`)

- **Status:** **`BLOCKED` (Menunggu Persetujuan Operator — Belum Diubah)**
- **File Diperiksa:** [docker-compose.gowa.sandbox.yml](file:///home/rama/Documents/POS/docker-compose.gowa.sandbox.yml) (baris `19`).
- **Audit Lifecycle:**
  - Container menjalankan server HTTP Fiber (`APP_PORT: 3000`, `190` handlers) — **bukan** proses one-shot.
  - Shutdown terakhir `ExitCode=0` (`Received terminated — shutting down` pada `2026-12-20T14:07:41Z`, `OOM=false`).
  - Karena `restart: "on-failure"`, Docker sengaja tidak menyalakannya ulang setelah host reboot.
- **Usulan Perubahan Terkecil (Menunggu Persetujuan):**
  ```diff
  -    restart: "on-failure"
  +    restart: "unless-stopped"
  ```
- **Dampak Perubahan:** `pos-gowa-sandbox` akan ikut menyala otomatis setelah host reboot (sejajar dengan `pos-postgres`, `pos-backend`, `pos-frontend`), **tetap** tanpa pairing/pesan karena `enabled=false` & `device_jid=NULL`.
- **Backup & Rollback:** `cp -p docker-compose.gowa.sandbox.yml docker-compose.gowa.sandbox.yml.pre-p34`; rollback cukup kembalikan ke `restart: "on-failure"` dan `docker compose stop gowa_sandbox`.
