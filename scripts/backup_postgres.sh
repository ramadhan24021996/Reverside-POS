#!/usr/bin/env bash
# Reverside POS — PostgreSQL Backup & Optional Off-Site Sync (rclone)
set -euo pipefail

BACKUP_DIR="${BACKUP_DIR:-/home/rama/backups/reverside-pos}"
CONTAINER_NAME="${POSTGRES_CONTAINER:-pos-postgres}"
DB_NAME="${POSTGRES_DB:-pos_cafe_resto}"
DB_USER="${POSTGRES_BACKUP_USER:-pos_user}"
RETENTION_DAYS="${BACKUP_RETENTION_DAYS:-14}"
RCLONE_REMOTE="${RCLONE_REMOTE:-}"

mkdir -p "$BACKUP_DIR"
TS="$(date +%Y%m%d_%H%M%S)"
DUMP_FILE="$BACKUP_DIR/pos_${DB_NAME}_${TS}.dump"

docker exec "$CONTAINER_NAME" pg_dump -U "$DB_USER" -d "$DB_NAME" -Fc > "$DUMP_FILE"
sha256sum "$DUMP_FILE" > "${DUMP_FILE}.sha256"

# Verify archive readability without touching active DB
pg_restore --list "$DUMP_FILE" >/dev/null 2>&1 || docker exec -i "$CONTAINER_NAME" pg_restore --list < "$DUMP_FILE" >/dev/null

# Optional off-site upload (e.g. RCLONE_REMOTE="gdrive:reverside-pos-backups")
if [ -n "$RCLONE_REMOTE" ] && command -v rclone >/dev/null 2>&1; then
  rclone copy "$DUMP_FILE" "$RCLONE_REMOTE" --quiet
  rclone copy "${DUMP_FILE}.sha256" "$RCLONE_REMOTE" --quiet
  echo "OFFSITE_SYNC=OK ($RCLONE_REMOTE)"
else
  echo "OFFSITE_SYNC=SKIPPED (set RCLONE_REMOTE & install rclone for off-site backup)"
fi

# Retention cleanup
find "$BACKUP_DIR" -maxdepth 1 -type f \( -name 'pos_*.dump' -o -name 'pos_*.dump.sha256' \) -mtime +"$RETENTION_DAYS" -delete

ls -lh "$DUMP_FILE" "${DUMP_FILE}.sha256"
