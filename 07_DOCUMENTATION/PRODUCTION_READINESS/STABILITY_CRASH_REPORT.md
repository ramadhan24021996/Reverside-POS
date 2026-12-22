# STABILITY & CRASH REPORT (PHASE 9)

- **Objective:** Mengukur stabilitas container, penggunaan resource, dan kesiapan uji soak `24h`/`72h`.
- **Commands Executed:** `docker inspect`, `docker stats --no-stream`, `df -h /`.
- **Snapshot Evidence (`2026-12-22T12:11Z`):**
  - `pos-frontend`: `running (healthy)`, `Restarts=0`, `OOM=false`, `CPU=0.00%`, `MEM=15.02MiB / 128MiB`
  - `pos-backend`: `running (healthy)`, `Restarts=0`, `OOM=false`, `CPU=0.06%`, `MEM=11.54MiB / 512MiB`
  - `pos-postgres`: `running (healthy)`, `Restarts=0`, `OOM=false`, `CPU=0.02%`, `MEM=39.64MiB / 512MiB`
  - `pos-gowa-sandbox`: `exited`, `Restarts=0`, `OOM=false`, `Exit=0`
  - Disk `/`: `154G / 915G` (`18%` terpakai, `715G` tersedia).
- **Uji Recovery & Crash:**
  - `docker pause` / `unpause` PostgreSQL → `/ready` timeout aman lalu pulih otomatis ke `200`.
  - Backend logs beban koncurrency → `ZERO_PANICS`.
- **Long-Running Soak Test (`24h` / `72h`):** **`INCOMPLETE`** (sesi interaktif tidak berjalan 24–72 jam penuh).
- **Status:** **`INCOMPLETE` (`PASS` untuk snapshot & recovery)**
- **Risk Level:** MEDIUM (memerlukan soak test terjadwal di staging sebelum go-live).
