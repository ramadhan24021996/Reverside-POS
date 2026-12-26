# Reverside POS — System Knowledge Graph Report

**Tanggal:** `2026-12-26`  
**Output Graphify:** `graphify-out/graph.json` · `graphify-out/GRAPH_REPORT.md` · `graphify-out/graph.html`  
**Cakupan Korpus Terpadu:** **`95` file** (`83` file kode `backend/src`, `frontend/src`, `frontend/src-tauri/src` + `12` dokumen arsitektur, PRD, DB/API, GOWA, Midtrans, Tauri, Security, dan QA)  
**Metrik Graph:** **`1.232` node · `4.405` edge · `44` komunitas**  
**God Nodes Utama:** `AppResult`, `AppState`, `AuthUser`, `apiFetch()`, `write_audit()`

> **Catatan Penting:** Graph Report ini adalah **peta arsitektur dan ketergantungan sistem**, bukan hasil audit keamanan dan bukan bukti bahwa sistem sudah *production-ready*. Setiap hubungan pada peta ini divalidasi terhadap source code aktual, hasil unit/integrasi test, dan laporan keamanan terpisah.

---

## 1. Dependency Mapping (Peta Ketergantungan Sistem)

```mermaid
flowchart LR
    WIN["Windows Client (Tauri v2 .exe)"] -->|"REST API + SSE (HTTP/HTTPS)"| AXUM["Ubuntu Server: pos-backend (Rust Axum :8080)"]
    AXUM -->|"SQLx 0.8 (pos_app / pos_migrator)"| PG["PostgreSQL 16 (Internal Network, :5432 Closed)"]
    AXUM -->|"d.conf Sync & ESC/POS TCP :9100-9102"| PRT["Printer LAN MASTER / SLAVE (config/d.conf)"]
    AXUM -->|"Core API v2 + SHA-512 Webhook"| MID["Midtrans QRIS (Sandbox / Prod)"]
    AXUM -->|"Transactional Outbox + HMAC Webhook"| GOWA["GOWA WhatsApp Gateway (Internal Network)"]
    AXUM -->|"lettre STARTTLS/TLS"| SMTP["SMTP Server (0009_smtp_settings)"]
    GH["GitHub Actions + Releases (latest.json)"] -->|"tauri-plugin-updater"| WIN
```

| Komponen | Bergantung Pada | Digunakan Oleh | Sumber Kebenaran |
|---|---|---|---|
| **Ubuntu Server (`pos-backend`)** | PostgreSQL 16, `.env`, `.env.gowa`, `.env.midtrans`, `config/d.conf` | Seluruh Windows Client, Midtrans webhook, GOWA webhook | `backend/src/main.rs`, `docker-compose.yml` |
| **Windows Client (Tauri v2)** | `pos-backend` (`VITE_API_BASE_URL`), `tauri.conf.json` CSP, GitHub Releases | Kasir, Waiter, KDS, BDS, Admin/Owner | `frontend/src/lib/api.ts`, `frontend/src-tauri/` |
| **PostgreSQL 16 (`pos_cafe_resto`)** | Volume `pos_postgres_data`, role `pos_app` & `pos_migrator` | `pos-backend` (semua modul transaksi & outbox) | `backend/migrations/0001`–`0009` |
| **SSE Realtime** | `RealtimeHub`, `SseTicketStore`, `useRealtime.ts` (`RESYNC`) | `DashboardPage`, `POSPage`, `OrdersPage`, `TablesPage`, `StationDisplayPage`, `PaymentsPage` | `backend/src/routes/ws.rs`, `frontend/src/hooks/useRealtime.ts` |
| **Printer Hub (`d.conf`)** | `config/d.conf`, tabel `printers` & `print_jobs`, jaringan LAN `9100–9102` | `pos_hub.rs` (tiket dapur/bar & struk), `PrintersPage.tsx` | `backend/src/services/printing.rs`, `d.conf.example` |

---

## 2. Impact Analysis (Analisis Dampak Perubahan & Insiden)

### 1) Jika backend Ubuntu (`pos-backend`) mati, modul apa saja yang terdampak?
- **Seluruh UI client Windows tidak dapat bertransaksi** (login, cart checkout, daftar order, shift, laporan, pembayaran, stok) karena client bersifat *stateless* tanpa database lokal dan seluruh panggilan melewati `apiFetch()` (`frontend/src/lib/api.ts`).
- **Stream SSE (`/api/v1/events/stream`) terputus:** `DashboardPage`, `POSPage`, `OrdersPage`, `TablesPage`, `StationDisplayPage` (KDS/BDS), dan `PaymentsPage` berhenti menerima pembaruan real-time hingga server hidup kembali dan `useRealtime.ts` mengirim event `RESYNC`.
- **Cetak LAN & notifikasi berhenti sementara:** worker `dispatch_pending_lan_print_jobs` dan `run_notification_worker` berada di dalam `pos-backend`. Data di PostgreSQL tetap aman karena transaksi bersifat ACID.

### 2) Jika API berubah, client Windows mana yang perlu diperbarui?
- **Seluruh PC Windows client** (`Kasir`, `Waiter`, `KDS`, `BDS`, `Admin`) yang mengakses endpoint/kontrak DTO tersebut harus diperbarui, terutama bila perubahan menyentuh:
  - `apiFetch()` (`frontend/src/lib/api.ts`) atau tipe di `frontend/src/types/index.ts`.
  - Kontrak SSE (`RealtimeMsg` di `useRealtime.ts` & `ws.rs`).
  - Endpoint `/health` (`P11`, kini mengembalikan `"version"`) atau halaman spesifik (`POSPage`, `OrdersPage`, `PrintersPage`, `AdminPages`).
- **Mekanisme distribusi:** build ulang via `.github/workflows/build-windows.yml` dengan `release_tag` baru agar `tauri-plugin-updater` menawarkan update otomatis ke seluruh client.

### 3) Jika PostgreSQL gagal, bagaimana pemulihan transaksi?
- **Proteksi saat runtime:** `/ready` mengembalikan `503 Service Unavailable`; write endpoint gagal atomik (tidak ada *partial commit* karena transaksi SQLx).
- **Mekanisme pemulihan:**
  1. Cek container & volume `pos_postgres_data` (`docker compose ps`, `docker compose logs postgres`).
  2. Gunakan backup `pg_dump -Fc` / `.sql.gz` (mis. `pos_pre_0009.dump` atau cron `backup_postgres.sh` di `/var/backups/reverside-pos`) untuk restore ke DB bersih sesuai runbook di `docs/Reverside-POS-Ubuntu-Server-Client.md` §8.
  3. Untuk integrasi eksternal (Midtrans/GOWA), `outbox_events`, `notification_outbox`, dan `idempotency_keys` mencegah transaksi/notifikasi ganda saat pemulihan.

### 4) Jika printer LAN tidak merespons, bagian mana yang perlu diperiksa?
- **Dampak terisolasi (`P9`):** karena `dispatch_pending_lan_print_jobs` sudah berjalan di `tokio::spawn` terpisah (`main.rs`), printer offline **tidak** memperlambat outbox/SSE.
- **Urutan pemeriksaan:**
  1. **Jaringan Ubuntu → Printer:** `nc -zv <IP_PRINTER> 9100` (port diizinkan hanya `9100`, `9101`, `9102`; validasi di `validate_lan_printer_target()`).
  2. **Status Job & Failover:** cek tabel `print_jobs` di **Printer Hub** (`FAILED` vs `FALLBACK_MASTER` jika `fallback_to_master = true` mengalihkan ke `MASTER`).
  3. **Konfigurasi terpusat:** cek `config/d.conf` / tombol **Lihat d.conf** & **Sync d.conf** di `PrintersPage.tsx`.
  4. *(Jika printer bertipe `USB`, job tetap `QUEUED` karena server Ubuntu hanya mengirim ESC/POS ke printer `LAN`.)*

### 5) Apakah perubahan pada updater memengaruhi proses deployment?
- **Ya, pada jalur distribusi client Windows (tidak memengaruhi server Ubuntu `pos-backend` / PostgreSQL):**
  - Mengubah `plugins.updater` (`pubkey`, `endpoints`) atau `version` di `frontend/src-tauri/tauri.conf.json` mengharuskan sinkronisasi dengan GitHub Secrets (`TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`) dan workflow `.github/workflows/build-windows.yml`.
  - Pastikan aset Release GitHub cocok dengan `latest.json` (`$exeFile.Name -replace ' ', '.'` — sudah diperbaiki di `P10`), dan repositori GitHub dapat diunduh client (publik).

---

## 3. Documentation Gap Detection (Celah Dokumentasi & Implementasi)

1. **Monitoring Server:** Netdata **tidak digunakan** sesuai keputusan proyek; monitoring berjalan ringan via `scripts/soak_monitor.sh` dan endpoint `/health` (dengan `"version"`) + `/ready`.
2. **Printer USB di Client Windows (`P3`):** beberapa dokumen menyebut `USB/LAN`, namun di kode aktual (`backend/src/services/printing.rs`), `USB` baru terdeteksi namanya di Tauri (`list_system_printers`) dan belum memiliki client print agent untuk mengeksekusi job `QUEUED`.
3. **Orphan `pos-frontend` & `docs/revew.md`:** `docker-compose.yml` sudah menghapus layanan web frontend (migrasi penuh ke Tauri client), namun dokumentasi lama dan container orphan `pos-frontend` masih ada; file `docs/revew.md` (typo nama) berdampingan dengan `docs/REVIEW.md`.
4. **Blocker Production Eksternal:** `PROD-B01` (Midtrans key & HTTPS tunnel), `PROD-B02` (HTTPS Caddy & `ENABLE_DEV_SEED=false`), `PROD-B03` (soak test 24–72 jam), dan `PROD-B04` (GOWA live) tetap terbuka di `FINAL_BLOCKER_REGISTER.md`.

---

## 4. Bukti Validasi Teknis Terakhir

- **Rust Backend (`cargo test --lib --locked && cargo check --bins --locked`):** `59 passed; 0 failed` (termasuk `test_parse_and_render_dconf_roundtrip` & SSRF guard).
- **Frontend (`npx tsc --noEmit && npm test && vite build`):** `6/6` file, `19/19` test PASS, build `1.590` modul bersih.
- **Security Hardening (`SEC-3`):** `POS-SEC-001`..`008` ditutup (`pos_app` least-privilege DB role, rate limiting payment/SSE, Docker `read_only` + `cap_drop: [ALL]`, `0` npm vulnerability).
- **Live Server & `d.conf` Sandbox:** `pos-backend` aktif di `100.100.10.95:8080` (`version: 0.1.0`), DB di migrasi `0009`, dan uji `POST /api/v1/printers/sync-dconf` (`200`, `403` RBAC, `400` SSRF) lulus.
