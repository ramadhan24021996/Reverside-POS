# PHASE 17 — STABILITY & CRASH SOAK TEST

- **Status:** **`INCOMPLETE`** *(snapshot & recovery **PASS**, soak `24h`/`72h` belum selesai)*
- **Snapshot Container Aktif:**
  - `pos-frontend`: `healthy`, `Restarts=0`, `OOM=false`, `CPU=0.00%`, `MEM=15.02MiB / 128MiB`
  - `pos-backend`: `healthy`, `Restarts=0`, `OOM=false`, `CPU=0.06%`, `MEM=11.54MiB / 512MiB`
  - `pos-postgres`: `healthy`, `Restarts=0`, `OOM=false`, `CPU=0.02%`, `MEM=39.64MiB / 512MiB`
  - Disk `/`: `154G / 915G` (`18%` terpakai)
- **Uji Recovery:** PostgreSQL `pause`/`unpause` → `/ready` timeout aman lalu pulih **`200`**.
- **Catatan Jujur:** Sesi interaktif ini tidak menjalankan observasi berkelanjutan 24 atau 72 jam; dijadwalkan di environment staging.
