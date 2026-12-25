#!/usr/bin/env bash
# Reverside POS — 1-Command Automatic Setup (Linux / macOS)
# Generates secure local .env / .env.gowa / .env.midtrans if missing (NEVER overwrites existing files).
set -euo pipefail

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

echo "=== Reverside POS Auto-Setup ==="

if [ ! -f .env ]; then
  if [ ! -f .env.example ]; then
    echo "ERROR: .env.example tidak ditemukan."
    exit 1
  fi
  cp .env.example .env
  PG_PASS="$(rand_secret)"
  WH_SECRET="$(rand_secret)"
  # Replace dev defaults with unique cryptographically random secrets
  sed -i.bak \
    -e "s|^POSTGRES_PASSWORD=.*|POSTGRES_PASSWORD=${PG_PASS}|" \
    -e "s|^PAYMENT_WEBHOOK_SECRET=.*|PAYMENT_WEBHOOK_SECRET=${WH_SECRET}|" \
    -e "s|^DATABASE_URL=postgres://\([^:]*\):[^@]*@|DATABASE_URL=postgres://\1:${PG_PASS}@|" \
    .env
  rm -f .env.bak
  chmod 600 .env
  echo "[OK] File .env dibuat otomatis dengan password & secret acak (mode 600)."
else
  echo "[SKIP] File .env sudah ada — tidak ditimpa."
fi

if [ ! -f .env.gowa ]; then
  GOWA_PASS="$(rand_secret)"
  GOWA_WH="$(rand_secret)"
  cat > .env.gowa <<EOF
GOWA_SRC_DIR=./vendor/gowa-v10.7.0
GOWA_BASIC_AUTH=pos_gowa:${GOWA_PASS}
GOWA_WEBHOOK_SECRET=${GOWA_WH}
EOF
  chmod 600 .env.gowa
  echo "[OK] File .env.gowa dibuat otomatis dengan secret acak (mode 600)."
else
  echo "[SKIP] File .env.gowa sudah ada — tidak ditimpa."
fi

if [ ! -f .env.midtrans ]; then
  cat > .env.midtrans <<EOF
PAYMENT_PROVIDER=sandbox
PAYMENT_ENV=sandbox
MIDTRANS_SANDBOX_SERVER_KEY=
MIDTRANS_SANDBOX_CLIENT_KEY=
MIDTRANS_HTTP_TIMEOUT_SECONDS=15
MIDTRANS_PAYMENT_EXPIRY_MINUTES=15
EOF
  chmod 600 .env.midtrans
  echo "[OK] File .env.midtrans dibuat (mode 600, mode sandbox)."
else
  echo "[SKIP] File .env.midtrans sudah ada — tidak ditimpa."
fi

echo ""
if ! docker network inspect pos_gowa_internal >/dev/null 2>&1; then
  docker network create pos_gowa_internal >/dev/null
  echo "[OK] Docker network 'pos_gowa_internal' dibuat."
else
  echo "[SKIP] Docker network 'pos_gowa_internal' sudah ada."
fi

echo "Menjalankan Docker Compose..."
docker compose up -d --build
echo ""
echo "=== Selesai! ==="
echo "Backend API  : http://localhost:8080/api/v1"
echo "Health Check : http://localhost:8080/health"
echo "Desktop App  : Hubungkan aplikasi Reverside POS (.exe/.msi) ke http://IP_SERVER:8080 (set BACKEND_BIND=0.0.0.0 di .env untuk akses LAN/NetBird)"
