# Reverside POS — 1-Command Automatic Setup (Windows PowerShell)
# Generates secure local .env / .env.gowa / .env.midtrans if missing (NEVER overwrites existing files).
$ErrorActionPreference = "Stop"

function New-RandomHex([int]$Bytes = 24) {
    $buf = New-Object byte[] $Bytes
    $rng = [System.Security.Cryptography.RandomNumberGenerator]::Create()
    $rng.GetBytes($buf)
    $rng.Dispose()
    return ($buf | ForEach-Object { $_.ToString("x2") }) -join ""
}

Write-Host "=== Reverside POS Auto-Setup (Windows) ===" -ForegroundColor Cyan

if (-not (Test-Path ".env")) {
    if (-not (Test-Path ".env.example")) {
        Write-Error ".env.example tidak ditemukan."
        exit 1
    }
    $pgPass = New-RandomHex 24
    $whSecret = New-RandomHex 24
    $content = Get-Content ".env.example"
    $content = $content -replace '^POSTGRES_PASSWORD=.*', "POSTGRES_PASSWORD=$pgPass"
    $content = $content -replace '^PAYMENT_WEBHOOK_SECRET=.*', "PAYMENT_WEBHOOK_SECRET=$whSecret"
    $content = $content -replace '^DATABASE_URL=postgres://([^:]+):[^@]+@', "DATABASE_URL=postgres://`$1:$pgPass@"
    $content | Set-Content -Path ".env" -Encoding UTF8
    Write-Host "[OK] File .env dibuat otomatis dengan password & secret acak." -ForegroundColor Green
} else {
    Write-Host "[SKIP] File .env sudah ada — tidak ditimpa." -ForegroundColor Yellow
}

if (-not (Test-Path ".env.gowa")) {
    $gowaPass = New-RandomHex 24
    $gowaWh = New-RandomHex 24
    @(
        "GOWA_SRC_DIR=./vendor/gowa-v10.7.0"
        "GOWA_BASIC_AUTH=pos_gowa:$gowaPass"
        "GOWA_WEBHOOK_SECRET=$gowaWh"
    ) | Set-Content -Path ".env.gowa" -Encoding UTF8
    Write-Host "[OK] File .env.gowa dibuat otomatis dengan secret acak." -ForegroundColor Green
} else {
    Write-Host "[SKIP] File .env.gowa sudah ada — tidak ditimpa." -ForegroundColor Yellow
}

if (-not (Test-Path ".env.midtrans")) {
    @(
        "PAYMENT_PROVIDER=sandbox"
        "PAYMENT_ENV=sandbox"
        "MIDTRANS_SANDBOX_SERVER_KEY="
        "MIDTRANS_SANDBOX_CLIENT_KEY="
        "MIDTRANS_HTTP_TIMEOUT_SECONDS=15"
        "MIDTRANS_PAYMENT_EXPIRY_MINUTES=15"
    ) | Set-Content -Path ".env.midtrans" -Encoding UTF8
    Write-Host "[OK] File .env.midtrans dibuat (mode sandbox)." -ForegroundColor Green
} else {
    Write-Host "[SKIP] File .env.midtrans sudah ada — tidak ditimpa." -ForegroundColor Yellow
}

Write-Host ""
docker network inspect pos_gowa_internal *> $null
if ($LASTEXITCODE -ne 0) {
    docker network create pos_gowa_internal | Out-Null
    Write-Host "[OK] Docker network 'pos_gowa_internal' dibuat." -ForegroundColor Green
} else {
    Write-Host "[SKIP] Docker network 'pos_gowa_internal' sudah ada." -ForegroundColor Yellow
}

Write-Host "Menjalankan Docker Compose..." -ForegroundColor Cyan
docker compose up -d --build

Write-Host ""
Write-Host "=== Selesai! ===" -ForegroundColor Green
Write-Host "Backend API  : http://localhost:8080/api/v1"
Write-Host "Health Check : http://localhost:8080/health"
Write-Host "Desktop App  : Hubungkan aplikasi Reverside POS (.exe/.msi) ke http://IP_SERVER:8080 (set BACKEND_BIND=0.0.0.0 di .env untuk akses LAN/NetBird)"
