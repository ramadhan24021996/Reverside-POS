#!/usr/bin/env bash
# ==============================================================================
# Reverside POS — 1-File Production Setup (Linux / Ubuntu / VPS / Mini PC)
# ==============================================================================
# Cukup edit `reverside.conf`, lalu jalankan: bash setup-prod.sh
# Aman dijalankan ulang (idempotent): secret PostgreSQL & GOWA yang sudah ada
# tidak akan ditimpa agar data database lama tetap bisa diakses.
set -euo pipefail

CONF_FILE="${CONF_FILE:-reverside.conf}"

trim() {
  local val="${1-}"
  val="${val#"${val%%[![:space:]]*}"}"
  val="${val%"${val##*[![:space:]]}"}"
  printf '%s' "$val"
}

rand_secret() {
  if command -v openssl >/dev/null 2>&1; then
    openssl rand -hex 24
  else
    python3 - <<'PY'
import secrets
print(secrets.token_hex(24))
PY
  fi
}

get_env_val() {
  local file="$1"
  local key="$2"
  if [ -f "$file" ]; then
    grep -E "^${key}=" "$file" | tail -n 1 | cut -d'=' -f2- || true
  fi
}

echo "=== Reverside POS — Production Auto-Setup ==="

if ! command -v docker >/dev/null 2>&1; then
  echo "ERROR: Docker belum terpasang. Pasang Docker Engine + Docker Compose terlebih dahulu."
  exit 1
fi

if [ ! -f "$CONF_FILE" ]; then
  if [ ! -f reverside.conf.example ]; then
    echo "ERROR: reverside.conf.example tidak ditemukan."
    exit 1
  fi
  cp reverside.conf.example "$CONF_FILE"
  chmod 600 "$CONF_FILE"
  echo "[INFO] File '$CONF_FILE' baru saja dibuat dari reverside.conf.example."
  echo "       Silakan edit DOMAIN (dan opsional Midtrans) di '$CONF_FILE', lalu jalankan ulang:"
  echo "       bash setup-prod.sh"
  exit 0
fi

# Baca konfigurasi sederhana key=value tanpa mengeksekusi shell arbitrer
DOMAIN=""
MIDTRANS_MODE="sandbox"
MIDTRANS_SERVER_KEY=""
MIDTRANS_CLIENT_KEY=""
GOWA_ENABLED="false"
GOWA_BASE_URL=""
BACKUP_ENABLED="true"
BACKUP_DIR="/var/backups/reverside-pos"
BACKUP_SCHEDULE="0 2 * * *"
BACKUP_KEEP_DAYS="14"

while IFS= read -r raw_line || [ -n "$raw_line" ]; do
  line="${raw_line%%$'\r'}"
  case "$line" in
    ''|'#'*) continue ;;
  esac
  key="$(trim "${line%%=*}")"
  val="$(trim "${line#*=}")"
  # Hapus tanda kutip pembungkus jika ada
  val="${val#\"}"
  val="${val%\"}"
  val="${val#\'}"
  val="${val%\'}"
  case "$key" in
    DOMAIN) DOMAIN="${val#https://}"; DOMAIN="${DOMAIN#http://}"; DOMAIN="${DOMAIN%%/*}" ;;
    MIDTRANS_MODE) MIDTRANS_MODE="$(printf '%s' "$val" | tr '[:upper:]' '[:lower:]')" ;;
    MIDTRANS_SERVER_KEY) MIDTRANS_SERVER_KEY="$val" ;;
    MIDTRANS_CLIENT_KEY) MIDTRANS_CLIENT_KEY="$val" ;;
    GOWA_ENABLED) GOWA_ENABLED="$(printf '%s' "$val" | tr '[:upper:]' '[:lower:]')" ;;
    GOWA_BASE_URL) GOWA_BASE_URL="$val" ;;
    BACKUP_ENABLED) BACKUP_ENABLED="$(printf '%s' "$val" | tr '[:upper:]' '[:lower:]')" ;;
    BACKUP_DIR) BACKUP_DIR="$val" ;;
    BACKUP_SCHEDULE) BACKUP_SCHEDULE="$val" ;;
    BACKUP_KEEP_DAYS) BACKUP_KEEP_DAYS="$val" ;;
  esac
done < "$CONF_FILE"

if [ "$MIDTRANS_MODE" != "sandbox" ] && [ "$MIDTRANS_MODE" != "production" ]; then
  echo "ERROR: MIDTRANS_MODE harus 'sandbox' atau 'production' (saat ini: '$MIDTRANS_MODE')."
  exit 1
fi

# Pertahankan secret lama jika file .env / .env.gowa sudah ada
PG_PASS="$(get_env_val .env POSTGRES_PASSWORD)"
WH_SECRET="$(get_env_val .env PAYMENT_WEBHOOK_SECRET)"
if [ -z "$PG_PASS" ] || [ "$PG_PASS" = "change_me_dev_password_only" ]; then
  PG_PASS="$(rand_secret)"
fi
if [ -z "$WH_SECRET" ] || [ "$WH_SECRET" = "dev_sandbox_webhook_secret_change_in_prod" ]; then
  WH_SECRET="$(rand_secret)"
fi

GOWA_BASIC="$(get_env_val .env.gowa GOWA_BASIC_AUTH)"
GOWA_WH="$(get_env_val .env.gowa GOWA_WEBHOOK_SECRET)"
if [ -z "$GOWA_BASIC" ]; then
  GOWA_BASIC="pos_gowa:$(rand_secret)"
fi
if [ -z "$GOWA_WH" ]; then
  GOWA_WH="$(rand_secret)"
fi

# Tentukan mode HTTPS/CORS berdasarkan DOMAIN
TAURI_ORIGINS="tauri://localhost,http://tauri.localhost,https://tauri.localhost"
if [ -n "$DOMAIN" ]; then
  COOKIE_SECURE="true"
  CORS_ORIGINS="https://${DOMAIN},${TAURI_ORIGINS}"
  FRONTEND_BIND="127.0.0.1"
  POS_URL="https://${DOMAIN}"
else
  COOKIE_SECURE="false"
  CORS_ORIGINS="http://localhost:3000,http://127.0.0.1:3000,${TAURI_ORIGINS}"
  FRONTEND_BIND="0.0.0.0"
  POS_URL="http://localhost:3000"
  echo "[PERINGATAN] DOMAIN kosong — mode LAN lokal HTTP (COOKIE_SECURE=false)."
  echo "             Untuk akses publik online & webhook Midtrans, isi DOMAIN di '$CONF_FILE'."
fi

# GOWA worker: hanya aktif jika GOWA_ENABLED=true dan GOWA_BASE_URL diisi
if [ "$GOWA_ENABLED" = "true" ] && [ -n "$GOWA_BASE_URL" ]; then
  NOTIF_ENABLED="true"
  EFFECTIVE_GOWA_URL="$GOWA_BASE_URL"
else
  NOTIF_ENABLED="false"
  EFFECTIVE_GOWA_URL=""
fi

# Tulis .env production (backup otomatis file lama jika ada)
[ -f .env ] && cp .env .env.prev
cat > .env <<EOF
# Dihasilkan otomatis oleh setup-prod.sh dari $CONF_FILE
APP_ENV=production
POSTGRES_DB=pos_cafe_resto
POSTGRES_USER=pos_user
POSTGRES_PASSWORD=${PG_PASS}
DATABASE_URL=postgres://pos_user:${PG_PASS}@postgres:5432/pos_cafe_resto
RUN_MIGRATIONS_ON_STARTUP=true
ENABLE_DEV_SEED=false
COOKIE_SECURE=${COOKIE_SECURE}
ALLOW_LEGACY_SSE_QUERY_TOKEN=false
VITE_SHOW_DEMO_ACCOUNTS=false
PAYMENT_WEBHOOK_SECRET=${WH_SECRET}
CORS_ALLOWED_ORIGINS=${CORS_ORIGINS}
FRONTEND_BIND=${FRONTEND_BIND}
FRONTEND_PORT=3000
BACKEND_PORT=8080
POS_DOMAIN=${DOMAIN}
GOWA_BASE_URL=${EFFECTIVE_GOWA_URL}
NOTIFICATION_WORKER_ENABLED=${NOTIF_ENABLED}
EOF
chmod 600 .env
echo "[OK] File .env produksi diperbarui (mode 600)."

# Tulis .env.gowa (wajib ada sesuai docker-compose.yml)
cat > .env.gowa <<EOF
# Dihasilkan otomatis oleh setup-prod.sh
GOWA_SRC_DIR=./vendor/gowa-v10.7.0
GOWA_BASIC_AUTH=${GOWA_BASIC}
GOWA_WEBHOOK_SECRET=${GOWA_WH}
EOF
chmod 600 .env.gowa
echo "[OK] File .env.gowa diperbarui (mode 600)."

# Tulis .env.midtrans
if [ -n "$MIDTRANS_SERVER_KEY" ]; then
  if [ "$MIDTRANS_MODE" = "production" ]; then
    cat > .env.midtrans <<EOF
PAYMENT_PROVIDER=midtrans
PAYMENT_ENV=production
MIDTRANS_PRODUCTION_SERVER_KEY=${MIDTRANS_SERVER_KEY}
MIDTRANS_PRODUCTION_CLIENT_KEY=${MIDTRANS_CLIENT_KEY}
MIDTRANS_HTTP_TIMEOUT_SECONDS=15
MIDTRANS_PAYMENT_EXPIRY_MINUTES=15
EOF
  else
    cat > .env.midtrans <<EOF
PAYMENT_PROVIDER=midtrans
PAYMENT_ENV=sandbox
MIDTRANS_SANDBOX_SERVER_KEY=${MIDTRANS_SERVER_KEY}
MIDTRANS_SANDBOX_CLIENT_KEY=${MIDTRANS_CLIENT_KEY}
MIDTRANS_HTTP_TIMEOUT_SECONDS=15
MIDTRANS_PAYMENT_EXPIRY_MINUTES=15
EOF
  fi
  echo "[OK] File .env.midtrans dikonfigurasi (midtrans / ${MIDTRANS_MODE})."
else
  cat > .env.midtrans <<EOF
PAYMENT_PROVIDER=sandbox
PAYMENT_ENV=sandbox
MIDTRANS_HTTP_TIMEOUT_SECONDS=15
MIDTRANS_PAYMENT_EXPIRY_MINUTES=15
EOF
  echo "[OK] File .env.midtrans diset ke mode sandbox internal (tanpa key)."
fi
chmod 600 .env.midtrans

# Pastikan Docker network eksternal tersedia
if ! docker network inspect pos_gowa_internal >/dev/null 2>&1; then
  docker network create pos_gowa_internal >/dev/null
  echo "[OK] Docker network 'pos_gowa_internal' dibuat."
else
  echo "[SKIP] Docker network 'pos_gowa_internal' sudah ada."
fi

# Jalankan Docker Compose (dengan Caddy HTTPS jika DOMAIN diisi)
echo ""
if [ -n "$DOMAIN" ]; then
  echo "Menjalankan Docker Compose (Production + HTTPS Caddy untuk ${DOMAIN})..."
  docker compose -f docker-compose.yml -f docker-compose.prod.yml up -d --build
else
  echo "Menjalankan Docker Compose (Production LAN lokal tanpa Caddy)..."
  docker compose up -d --build
fi

# Setup backup otomatis harian (cron)
if [ "$BACKUP_ENABLED" = "true" ] && command -v crontab >/dev/null 2>&1; then
  mkdir -p "$BACKUP_DIR" 2>/dev/null || true
  APP_DIR="$(pwd)"
  BACKUP_SCRIPT="${APP_DIR}/scripts/backup_postgres.sh"
  cat > "$BACKUP_SCRIPT" <<EOF
#!/usr/bin/env bash
set -euo pipefail
mkdir -p "${BACKUP_DIR}"
docker exec pos-postgres pg_dump -U pos_user pos_cafe_resto | gzip > "${BACKUP_DIR}/pos_\$(date +%F_%H%M).sql.gz"
find "${BACKUP_DIR}" -name "pos_*.sql.gz" -mtime +${BACKUP_KEEP_DAYS} -delete
EOF
  chmod +x "$BACKUP_SCRIPT"
  CRON_LINE="${BACKUP_SCHEDULE} ${BACKUP_SCRIPT} >> ${BACKUP_DIR}/backup.log 2>&1"
  (crontab -l 2>/dev/null | grep -v "backup_postgres.sh" || true; echo "$CRON_LINE") | crontab -
  echo "[OK] Cron backup harian aktif (${BACKUP_SCHEDULE} -> ${BACKUP_DIR})."
fi

echo ""
echo "=== Setup Production Selesai! ==="
echo "Akses Aplikasi : ${POS_URL}"
if [ -n "$DOMAIN" ] && [ -n "$MIDTRANS_SERVER_KEY" ]; then
  echo "Webhook Midtrans: https://${DOMAIN}/api/v1/webhooks/midtrans"
fi
echo "Langkah terakhir:"
echo "  1. Buka ${POS_URL} di browser."
echo "  2. Jika instalasi baru, selesaikan Setup Awal (buat nama toko & akun Super Admin pertama)."
echo "  3. Pada aplikasi Windows (.exe/.msi), klik 'Pengaturan Server' di layar login lalu isi: ${POS_URL}"
