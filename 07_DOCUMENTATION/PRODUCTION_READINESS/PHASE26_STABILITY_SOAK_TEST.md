# PHASE 26 — STABILITY SOAK TEST (BASELINE & COLLECTOR)

- **Status:** **`INCOMPLETE`** *(baseline stabil & script kolektor siap; observasi `24h`/`72h` belum tercapai dalam sesi interaktif)*
- **Baseline Timestamp:** `2026-12-22T12:39:13Z`
- **Git HEAD:** `cb6969a`
- **Database Integrity (`pos_cafe_resto`):** `ORDERS=8|PAYMENTS=7|RECEIPTS=6|PG_CONNS=8` (tidak tersentuh)

## Baseline Snapshot

| Container | Status | Health | Restarts | OOM | Policy | CPU | MEM | PIDs |
|---|---|---|---:|---|---|---:|---|---:|
| `pos-frontend` | `running` | `healthy` | `0` | `false` | `unless-stopped` | `0.00%` | `14.12MiB / 128MiB` | `17` |
| `pos-backend` | `running` | `healthy` | `0` | `false` | `unless-stopped` | `0.15%` | `5.527MiB / 512MiB` | `2` |
| `pos-postgres` | `running` | `healthy` | `0` | `false` | `unless-stopped` | `0.03%` | `57.74MiB / 512MiB` | `13` |
| `pos-gowa-sandbox` | `exited` | `unhealthy` | `0` | `false` | `on-failure` | — | — | — |

- **Latency Baseline:** `/health` `200` (`0.692ms`), `/ready` `200` (`0.666ms`), frontend `/` `200` (`0.365ms`).
- **Disk `/`:** `156G / 915G` (`18%`, `713G` tersedia).

## Kolektor 24h–72h (Siap Dijalankan)
- Script read-only: [soak_monitor.sh](file:///home/rama/Documents/POS/scripts/soak_monitor.sh)
- Cara menjalankan `24 jam` di background (`tmux`/`nohup`):
  ```bash
  chmod +x scripts/soak_monitor.sh
  nohup bash scripts/soak_monitor.sh 60 24 > /tmp/soak.log 2>&1 &
  ```
- **Rollback / Dampak:** `0` dampak ke aplikasi/DB (hanya perintah `READ-ONLY`).
