#!/usr/bin/env bash
# Read-only Stability Soak Test Collector (24h - 72h)
# Usage: bash scripts/soak_monitor.sh [interval_seconds] [duration_hours] [out_csv]
set -euo pipefail

INTERVAL="${1:-60}"
HOURS="${2:-24}"
OUT="${3:-logs/soak_metrics.csv}"
if ! [[ "$INTERVAL" =~ ^[0-9]+$ ]] || [ "$INTERVAL" -lt 1 ]; then
  echo "ERROR: interval harus bilangan bulat >= 1 detik (diterima: '$INTERVAL')." >&2
  exit 1
fi
if ! [[ "$HOURS" =~ ^[0-9]+$ ]] || [ "$HOURS" -lt 1 ]; then
  echo "ERROR: durasi jam harus bilangan bulat >= 1 (diterima: '$HOURS')." >&2
  exit 1
fi
SAMPLES=$(( (HOURS * 3600) / INTERVAL ))

mkdir -p "$(dirname "$OUT")"
if [ ! -f "$OUT" ]; then
  echo "timestamp_utc,be_status,be_restarts,be_oom,fe_status,fe_restarts,pg_status,pg_restarts,be_mem,pg_mem,fe_mem,pg_conns,health_http,health_ms,ready_http,ready_ms,disk_pct" > "$OUT"
fi

echo "Starting read-only soak monitor: interval=${INTERVAL}s target_hours=${HOURS} samples=${SAMPLES} out=${OUT}"
for i in $(seq 1 "$SAMPLES"); do
  TS="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  BE_ST="$(docker inspect pos-backend --format '{{.State.Status}}' 2>/dev/null || echo missing)"
  BE_RS="$(docker inspect pos-backend --format '{{.RestartCount}}' 2>/dev/null || echo -1)"
  BE_OOM="$(docker inspect pos-backend --format '{{.State.OOMKilled}}' 2>/dev/null || echo unknown)"
  FE_ST="$(docker inspect pos-frontend --format '{{.State.Status}}' 2>/dev/null || echo missing)"
  FE_RS="$(docker inspect pos-frontend --format '{{.RestartCount}}' 2>/dev/null || echo -1)"
  PG_ST="$(docker inspect pos-postgres --format '{{.State.Status}}' 2>/dev/null || echo missing)"
  PG_RS="$(docker inspect pos-postgres --format '{{.RestartCount}}' 2>/dev/null || echo -1)"
  BE_MEM="$(docker stats --no-stream --format '{{.MemUsage}}' pos-backend 2>/dev/null | awk '{print $1}' || echo NA)"
  PG_MEM="$(docker stats --no-stream --format '{{.MemUsage}}' pos-postgres 2>/dev/null | awk '{print $1}' || echo NA)"
  FE_MEM="$(docker stats --no-stream --format '{{.MemUsage}}' pos-frontend 2>/dev/null | awk '{print $1}' || echo NA)"
  PG_CONNS="$(docker exec pos-postgres sh -lc 'psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -Atc "SELECT count(*) FROM pg_stat_activity WHERE datname=current_database();"' 2>/dev/null || echo -1)"
  read -r H_CODE H_SEC < <(curl -sS -m 5 -o /dev/null -w '%{http_code} %{time_total}' http://127.0.0.1:8080/health || echo "000 0")
  read -r R_CODE R_SEC < <(curl -sS -m 5 -o /dev/null -w '%{http_code} %{time_total}' http://127.0.0.1:8080/ready || echo "000 0")
  DISK="$(df -h / | awk 'NR==2 {print $5}')"
  echo "${TS},${BE_ST},${BE_RS},${BE_OOM},${FE_ST},${FE_RS},${PG_ST},${PG_RS},${BE_MEM},${PG_MEM},${FE_MEM},${PG_CONNS},${H_CODE},${H_SEC},${R_CODE},${R_SEC},${DISK}" >> "$OUT"
  if [ "$i" -lt "$SAMPLES" ]; then sleep "$INTERVAL"; fi
done
echo "Completed ${SAMPLES} samples -> ${OUT}"
