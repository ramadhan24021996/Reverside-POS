# FINAL BLOCKER REGISTER (AFTER PHASE 26–30)

*(Backup versi sebelumnya disimpan di `FINAL_BLOCKER_REGISTER.md.bak` & `FINAL_BLOCKER_REGISTER.md.p30.bak`.)*

| ID | Severity | Area | Status | Deskripsi / Tindak Lanjut |
|---|---|---|---|---|
| `PROD-B01` | **CRITICAL** | Midtrans Sandbox | **OPEN (`BLOCKED`)** | `MIDTRANS_SANDBOX_SERVER_KEY` kosong & belum ada webhook HTTPS tunnel |
| `PROD-B02` | **CRITICAL** | Infrastructure | **OPEN (`DESIGN READY`)** | Desain staging selesai (`P29`); perlu penyediaan DB Production terpisah, TLS/domain, dan secret manager |
| `PROD-B03` | **HIGH** | Stability | **OPEN (`INCOMPLETE`)** | Baseline & `scripts/soak_monitor.sh` siap (`P26`); eksekusi `24h`/`72h` belum selesai |
| `PROD-B04` | **HIGH** | GOWA WhatsApp | **OPEN (`BLOCKED`)** | Root cause `restart: "on-failure"` terkonfirmasi (`P27`); menunggu persetujuan start/pairing |
| `PROD-B05` | **MEDIUM** | Browser E2E | **`CLOSED (P20)`** | Playwright + Chromium **`3/3 passed (4.7s)`** terhadap `pos_dev_test` |
| `PROD-B06` | **MEDIUM** | Dev Dependencies | **`CLOSED`** | Upgrade `vite@8.4.5`, `@vitejs/plugin-react@6.4.0`, `vitest@5.1.2`, `jsdom@31.3.0` → `npm audit` **`0` vulnerabilities**, `11/11` Vitest PASS, Docker frontend build PASS |
| `PROD-B07` | **LOW** | Rust Safety | **`CLOSED (P13)`** | Seluruh `4` `.unwrap()` di `backend/src/routes/payments.rs` telah dihapus (`UNWRAP_COUNT_IN_ROUTES=0`) |
| `PROD-B08` | **LOW** | Tauri Updater | **OPEN** | `pubkey` terpasang; URL `latest.json` & signing `.sig` menunggu password key operator |
