# PRODUCTION BLOCKER REGISTER

| Blocker ID | Severity | Area | Deskripsi | Aksi Penutupan Wajib |
|---|---|---|---|---|
| `PROD-B01` | **CRITICAL** | Payment | Belum ada uji E2E resmi terhadap **Midtrans Sandbox** (`MIDTRANS_SANDBOX_SERVER_KEY` kosong, webhook HTTPS belum teruji). | Isi key sandbox lokal, aktifkan tunnel HTTPS, uji penuh `PENDING → SETTLEMENT → EXPIRE → REFUND`. |
| `PROD-B02` | **CRITICAL** | Infrastructure | Belum ada pemisahan **Production DB**, reverse proxy **HTTPS/TLS**, domain produksi, dan **secret manager**. | Siapkan environment staging/production terpisah dengan TLS valid & `APP_ENV=production`. |
| `PROD-B03` | **HIGH** | Stability | Soak test `24h`/`72h` belum selesai (`INCOMPLETE`). | Jalankan monitoring berkelanjutan minimal `24 jam` di staging sebelum go-live. |
| `PROD-B04` | **HIGH** | WhatsApp / GOWA | Pairing & messaging E2E perangkat uji belum dieksekusi (`pos-gowa-sandbox` `Exited`). | Jalankan Phase 6 menggunakan perangkat/nomor pengujian terisolasi. |
| `PROD-B05` | **MEDIUM** | Frontend E2E | Browser E2E (Playwright) belum terpasang (`0%` automated visual E2E). | Pasang `@playwright/test` dan jalankan smoke suite kasir desktop & mobile. |
| `PROD-B06` | **MEDIUM** | Dependencies | `8` advisory devDependencies (`vite`, `vitest`, `jsdom`) memerlukan major upgrade. | Upgrade terkontrol di branch khusus & re-test penuh. |
| `PROD-B07` | **LOW** | Rust Safety | `4` `.unwrap()` di `backend/src/routes/payments.rs` (baris `664`, `811`, `815`, `1055`). | Ganti dengan `ok_or_else`/`map_err` + regression test. |
| `PROD-B08` | **LOW** | Desktop Updater | Signing `.sig` auto-updater Tauri belum selesai & endpoint masih placeholder. | Jalankan build dengan password key operator & arahkan ke server rilis HTTPS. |
