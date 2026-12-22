# Build Installer Desktop — Reverside POS (Tauri v2)

Kerangka **Tauri v2** sudah disiapkan di `frontend/src-tauri/`. Aplikasi desktop ini membungkus UI React/Vite dan terhubung ke backend `Rust/Axum` terpusat.

> **Penting:** Host Linux ini saat ini belum memiliki `node`, `rustc`, dan `webkit2gtk-4.1` secara native (build web selama ini berjalan di Docker). Untuk menghasilkan installer Windows (`.exe` / `.msi`), jalankan perintah build di mesin **Windows** atau lewat **CI (GitHub Actions Windows runner)**.

---

## 1. Prasyarat di PC Build Windows

1. **Node.js LTS** (v20+)
2. **Rustup + MSVC toolchain** (`https://rustup.rs`)
3. **Visual Studio Build Tools** (komponen *Desktop development with C++*)
4. **WebView2 Runtime** (biasanya sudah terpasang di Windows 10/11)

---

## 2. Konfigurasi URL Server Backend

Saat build installer, arahkan aplikasi desktop ke alamat server backend POS (ganti sesuai IP LAN toko atau domain HTTPS server Anda):

```powershell
# PowerShell
cd frontend
npm ci
$env:VITE_API_BASE_URL="http://192.168.1.10:8080"
```

> Untuk web Docker biasa, `VITE_API_BASE_URL` dibiarkan kosong sehingga tetap memakai relative `/api/v1`.

### Catatan CORS pada Server Backend
Tambahkan origin Tauri pada `CORS_ALLOWED_ORIGINS` di backend saat menggunakan desktop installer:
- Windows Tauri v2: `http://tauri.localhost` (dan `https://tauri.localhost`)

---

## 3. Generate Ikon & Build `.exe` / `.msi`

1. Siapkan 1 logo PNG persegi (`1024x1024`, mis. `logo.png`), lalu generate ikon:
   ```powershell
   npx @tauri-apps/cli@2 icon path\to\logo.png
   ```
2. Build installer Windows:
   ```powershell
   npx @tauri-apps/cli@2 build
   ```
3. Hasil installer akan muncul di:
   - **NSIS `.exe`:** `frontend/src-tauri/target/release/bundle/nsis/Reverside POS_1.0.0_x64-setup.exe`
   - **MSI `.msi`:** `frontend/src-tauri/target/release/bundle/msi/Reverside POS_1.0.0_x64_en-US.msi`

---

## 4. Notifikasi Auto-Update (`tauri-plugin-updater`)

Plugin **`tauri-plugin-updater`** & **`tauri-plugin-process`** serta komponen **`UpdateBanner`** sudah terpasang. Untuk mengaktifkan notifikasi update otomatis:

1. Generate keypair signing (simpan private key di luar Git, mis. `~/.tauri/`):
   ```bash
   cd frontend
   npx @tauri-apps/cli@2 signer generate -w ~/.tauri/reverside-pos.key
   ```
2. Salin isi **public key** (`~/.tauri/reverside-pos.key.pub`) ke `plugins.updater.pubkey` di `frontend/src-tauri/tauri.conf.json`.
3. Ganti `plugins.updater.endpoints` di `frontend/src-tauri/tauri.conf.json` dengan URL HTTPS file manifest `latest.json` Anda (mis. GitHub Releases atau server POS sendiri).
4. Saat build rilis baru, set environment variable signing key:
   ```bash
   export TAURI_SIGNING_PRIVATE_KEY="$(cat ~/.tauri/reverside-pos.key)"
   export TAURI_SIGNING_PRIVATE_KEY_PASSWORD="<password_key_anda>"
   VITE_API_BASE_URL="https://pos.domainanda.com" npx @tauri-apps/cli@2 build
   ```
5. Unggah artefak installer + `.sig` dan perbarui `latest.json`. Aplikasi desktop yang sedang berjalan akan otomatis memunculkan banner **"Update Tersedia (vX.X.X)"** dengan tombol **Perbarui & Restart**.

> Catatan: Selama `pubkey` masih kosong dan endpoint placeholder belum aktif, aplikasi desktop tetap berjalan normal tanpa error (cek update diabaikan secara diam-diam).
