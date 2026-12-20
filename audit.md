# Audit Teknis POS Cafe & Resto dan Integrasi GOWA

- **Dokumen:** `docs/audit.md`
- **Versi:** 1.0
- **Tanggal penyusunan:** 20 Desember 2026
- **Repository POS:** `/home/rama/Documents/POS`
- **Repository pembanding:** `go-whatsapp-web-multidevice` (GOWA)
- **Status:** Audit baseline POS (static/build/test/runtime/security) & audit statis GOWA selesai — **integrasi & deployment produksi belum lulus Gate C/D**

> **Tujuan:** menjadi satu dokumen kerja untuk mengaudit implementasi POS hasil Antigravity, memeriksa GOWA, dan menilai kelayakan integrasi WhatsApp. Dokumen ini membedakan bukti statis dari hasil pengujian runtime. Status `IMPLEMENTED` pada dokumen lain tidak otomatis berarti fitur telah teruji atau siap produksi.

---

## 1. Aturan dan Prinsip Audit

1. **Evidence First:** setiap temuan harus memiliki bukti berupa path file, simbol/kode, konfigurasi, log, atau hasil pengujian.
2. **Read-only terlebih dahulu:** tahap inventarisasi tidak boleh mengubah source code, database, volume, atau konfigurasi aktif.
3. **No Guessing:** jangan menyimpulkan fitur berfungsi hanya karena file atau route tersedia.
4. **Preserve Existing Behavior:** jangan menghapus menu, route, schema, event, atau business logic tanpa analisis dampak dan persetujuan.
5. **No Production Mock:** data mock/seed hanya boleh digunakan pada lingkungan development/test dan harus diberi batas yang jelas.
6. **Separate Systems:** database dan lifecycle POS tidak digabung dengan database/session GOWA.
7. **Failure Isolation:** gangguan WhatsApp tidak boleh menggagalkan transaksi POS.
8. **Secrets Protection:** jangan menyalin nilai `.env`, token, password, QR pairing, session WhatsApp, atau data pelanggan ke laporan.
9. **Rollback First:** setiap perubahan integrasi wajib memiliki rencana rollback.
10. **Human Approval:** deployment produksi dan tindakan yang berdampak pada transaksi memerlukan persetujuan operator berwenang.

## 2. Status Audit

Gunakan status berikut secara konsisten:

| Status | Arti |
|---|---|
| `NOT_STARTED` | Belum diperiksa |
| `IN_PROGRESS` | Pemeriksaan sedang berlangsung |
| `PASS` | Bukti memenuhi kriteria |
| `PARTIAL` | Sebagian kriteria terpenuhi |
| `FAIL` | Tidak memenuhi kriteria |
| `BLOCKED` | Tidak dapat diperiksa karena dependensi/akses |
| `NOT_APPLICABLE` | Tidak relevan, disertai alasan |
| `NEEDS_DECISION` | Membutuhkan keputusan Product Owner |

**Jenis bukti:**

- `STATIC`: inspeksi source code, konfigurasi, dokumentasi, migration.
- `BUILD`: hasil compile/build.
- `TEST`: unit, integration, contract, atau E2E test.
- `RUNTIME`: pemeriksaan service aktif, endpoint, log, dan perilaku aktual.
- `SECURITY`: hasil pemeriksaan keamanan.
- `MANUAL`: verifikasi alur oleh pengguna/operator.

---

## 3. Ruang Lingkup Audit

### 3.1 POS Cafe & Resto

- Repository hygiene dan struktur folder.
- Frontend React/TypeScript dan Atomic Design.
- Backend Rust/Axum/SQLx.
- PostgreSQL, migration, constraint, transaksi, dan data integrity.
- Authentication, session, RBAC, dan audit log.
- Order, POS Hub, meja, KDS, BDS, pembayaran, struk, shift.
- Inventory, recipe, supplier, loyalty, dashboard, dan reporting.
- Realtime SSE, error handling, idempotency, dan outbox.
- Docker Compose, network, volume, healthcheck, secrets, backup, dan restore.
- Build, automated test, runtime, dan kesiapan deployment.

### 3.2 GOWA

- Versi/tag/commit dan lisensi.
- Go module, dependency, build, dan automated test.
- REST API dan OpenAPI contract.
- Authentication/authorization dan pembatasan akses.
- Device lifecycle, pairing, reconnect, dan multi-device.
- Webhook delivery, payload, signature, timestamp, retry, dan duplicate event.
- Media storage dan batas ukuran file.
- Database/storage GOWA dan backup.
- Docker image, Compose, network, volume, healthcheck, dan resource.
- Logging, observability, rate limit, dan keamanan operasional.

### 3.3 Integrasi POS–GOWA

- Use case dan pemilik business logic.
- API contract dan webhook contract.
- Mapping customer/nomor telepon.
- Notification outbox, delivery log, retry, idempotency, dan dead-letter handling.
- Template pesan, consent/opt-out, pembatasan pengiriman, dan audit.
- Isolasi kegagalan, keamanan, privasi, serta rollback.

---

## 4. Inventaris dan Baseline Repository

### 4.1 POS — baseline dari arsip yang diterima

| Area | Temuan statis awal | Status verifikasi |
|---|---|---|
| Frontend | React 18, TypeScript, Vite, Tailwind | `PASS` (`BUILD`, `RUNTIME` — container `pos-frontend` healthy di `:3000`) |
| Design system | `atoms/`, `molecules/`, `organisms/`, `templates/`, `pages/` | `PARTIAL` (`STATIC` — lihat `FINDING-010` doc drift) |
| Backend | Rust, Axum, Tokio, SQLx | `PASS` (`BUILD`, `TEST` 7/7 unit test, `RUNTIME` healthy di `:8080`) |
| Database | PostgreSQL 16; migration tersedia | `PASS` (`RUNTIME` 50 tabel, `AUD-018` backup/restore teruji) |
| Realtime | Server-Sent Events (SSE) | `PARTIAL` (`RUNTIME` `200 text/event-stream`; lihat `FINDING-002` query token) |
| Deployment | Docker Compose; service postgres/backend/frontend | `PARTIAL` (`RUNTIME` healthy; lihat `FINDING-005`, `FINDING-006`, `FINDING-007`) |
| Payment elektronik | Sandbox boundary; bukan live provider | `PASS` sebagai sandbox (`TEST`/`SECURITY` — HMAC validasi & replay ok; bukan live) |
| Git metadata | Belum berupa Git repository (`fatal: not a git repository`) | `FAIL` (`RUNTIME` — lihat `FINDING-011`) |

Path awal yang perlu diperiksa:

```text
POS/
├── docs/
├── backend/
│   ├── migrations/
│   └── src/
│       ├── models/
│       ├── services/
│       └── routes/
├── frontend/
│   └── src/
│       ├── components/
│       │   ├── atoms/
│       │   ├── molecules/
│       │   ├── organisms/
│       │   ├── templates/
│       │   └── pages/
│       ├── hooks/
│       └── lib/
├── docker-compose.yml
├── .env.example
├── README.md
└── PRD_POS_Cafe_Resto_v1.0.md
```

### 4.2 GOWA — inventaris yang harus dikonfirmasi

| Area | Bukti yang harus dikumpulkan | Status |
|---|---|---|
| Source version | `v10.7.0` (`src/config/settings.go:10`), MIT (`LICENCE.txt`); arsip `/home/rama/Downloads/go-whatsapp-web-multidevice-main.zip` (commit SHA tidak tersedia di ZIP) | `PARTIAL` (`STATIC`) |
| Runtime | `go 1.27.5` (`src/go.mod:3`); Go toolchain & image `golang` belum tersedia di host | `BLOCKED` (`AUD-012`) |
| API | `docs/openapi.yaml` (`3.0.0`, v`10.7.0`), route `src/ui/rest/send.go` (`/send/message`, `/send/file`, `/send/image`, dll.), `X-Device-Id`, `/health` | `PASS` (`STATIC`) |
| Auth | `APP_BASIC_AUTH` (tolak start non-loopback jika kosong), `BrowserOriginGuard()`, `Idempotency-Key` middleware; **catatan:** `APP_STATICS_REQUIRE_AUTH=false` default (`FINDING-014`) | `PARTIAL` (`STATIC`) |
| Webhook | `src/infrastructure/whatsapp/webhook.go`: `X-Hub-Signature-256`, `X-Webhook-Timestamp` (signed `ts.body`), `X-Webhook-Request-Id` (dedup), `X-Webhook-Attempt`, backoff jitter 1s–60s (5 attempts, 10s timeout, 65s budget) | `PASS` (`STATIC`) |
| Storage | Default SQLite (`file:storages/whatsapp.db`) atau PostgreSQL terpisah (`DB_URI`); media `local` (`./statics`, `./storages`) atau `s3` | `PASS` (`STATIC`) |
| Device | Multi-device via `X-Device-Id`, `device.paired/connected/disconnected/logged_out/temporary_ban/reachout_timelock`, opt-in send pacing (`429 SEND_PACING_LIMITED`) | `PARTIAL` (`STATIC` — belum diuji pairing runtime) |
| Container | `docker/golang.Dockerfile` pinned SHA-256 digest, non-root `gowauser` (UID `20001`/GID `20000`), rotasi log `200k × 10`; **catatan:** port default `3000:3000` bentrok dengan `pos-frontend` (`FINDING-006`) | `PARTIAL` (`STATIC`) |
| Security | `APP_UI_AUTO_UPDATE=true` default (`FINDING-015`), `WHATSAPP_WEBHOOK_SECRET` kosong menghasilkan random key per restart (`FINDING-016`), `APP_STATICS_REQUIRE_AUTH=false` (`FINDING-014`) | `PARTIAL` (`STATIC`) |

**Catatan:** jangan mengasumsikan detail GOWA hanya dari nama file atau README. Catat versi dan kontrak aktual dari source yang diaudit.

---

## 5. Checklist Audit POS

### 5.1 Repository dan konfigurasi

- [ ] Struktur folder sesuai dokumentasi. *(Sebagian — doc drift pada nama komponen/tabel, lihat `FINDING-010`.)*
- [x] Tidak ada file rahasia yang masuk repository. *(Hanya `.env.example`; `.env` tidak ada di repo.)*
- [x] `.gitignore` melindungi `.env`, build output, dan data lokal.
- [x] `.env.example` hanya berisi placeholder aman.
- [ ] Tidak ada credential default yang aktif pada production profile. *(`FINDING-003`: fallback secret dev & `ENABLE_DEV_SEED=true` default.)*
- [x] Dokumentasi perintah build/test sesuai dengan konfigurasi aktual.
- [ ] Tidak ada dependency atau file duplikat yang tidak terpakai. *(`frontend/package-lock.json` belum ada — `FINDING-007`.)*

### 5.2 Frontend dan Atomic Design

- [x] Atoms hanya menangani elemen UI dasar.
- [x] Molecules menggabungkan atoms untuk satu fungsi kecil.
- [x] Organisms menangani bagian UI yang lebih kompleks.
- [x] Templates mengatur layout.
- [x] Pages menghubungkan UI dengan alur aplikasi.
- [x] Tidak ada business rule kritis yang hanya divalidasi di frontend.
- [x] Loading, empty, error, dan permission state tersedia.
- [x] Form memiliki validasi dan aksesibilitas yang memadai.
- [ ] API client menangani timeout, error, token, dan idempotency dengan benar. *(`FINDING-009`: belum ada `AbortController` timeout di `frontend/src/lib/api.ts`.)*
- [ ] SSE reconnect dan resync tidak membuat data duplikat atau stale. *(Auto-reconnect aktif, tetapi token di URL query string — `FINDING-002`.)*

### 5.3 Backend dan API

- [x] Semua route yang didokumentasikan benar-benar diregistrasikan.
- [x] Authentication diterapkan pada endpoint yang memerlukannya. *(Terbukti `401` tanpa token.)*
- [x] RBAC diperiksa di backend untuk setiap aksi sensitif. *(Terbukti `403` untuk waiter/kitchen/cashier.)*
- [x] Input divalidasi di server.
- [x] Query menggunakan parameter binding. *(SQLx runtime parameterized queries.)*
- [x] Transaksi database dipakai untuk operasi multi-tabel yang harus atomik.
- [ ] State transition order/payment/preparation divalidasi. *(`can_transition_prep_item` aktif; `can_transition_order` belum dipanggil di `routes/orders.rs` — `FINDING-009`.)*
- [x] Idempotency diterapkan pada operasi yang dapat dikirim ulang. *(Terbukti pada order create, cash payment, inventory movement, loyalty points, dan webhook replay.)*
- [x] Error response tidak membocorkan stack trace atau secret.
- [x] Health dan readiness endpoint menguji dependensi yang relevan. *(`/health`, `/ready` cek `SELECT 1`.)*
- [ ] Pagination dan batas request diterapkan pada endpoint list. *(Hanya `LIMIT` tetap tanpa offset/cursor — `FINDING-008`.)*

### 5.4 Database dan integritas data

- [x] Migration dapat dijalankan pada database kosong.
- [x] Migration berurutan dan dapat diulang sesuai mekanisme migration tool. *(SQLx migrate.)*
- [x] Foreign key, unique constraint, check constraint, dan index sesuai kebutuhan.
- [x] Nilai uang/stok tidak dihitung menggunakan floating point. *(0 kemunculan `f32`/`f64` di backend; menggunakan `rust_decimal` & `NUMERIC(14,2)`/`(14,4)`.)*
- [x] Snapshot harga/pajak/label tersimpan untuk histori transaksi.
- [x] Audit log tidak dapat diubah melalui API aplikasi. *(Tidak ada UPDATE/DELETE `audit_logs`.)*
- [ ] Outbox dan business write berada dalam transaksi yang konsisten. *(Ditulis dalam transaksi, tetapi langsung berstatus `PUBLISHED` tanpa worker nyata — `FINDING-004`.)*
- [x] Retensi, backup, dan restore diuji. *(`AUD-018` lulus: `pg_dump`/`pg_restore` 50/50 tabel & 3/3 order; kebijakan retensi otomatis belum dijadwalkan.)*
- [ ] Tidak ada data development seed pada production profile. *(`ENABLE_DEV_SEED=true` default — `FINDING-003`.)*

### 5.5 Domain POS

- [x] Auth, user, role, dan permission.
- [x] Customer dan membership.
- [x] Employee dan cashier shift.
- [x] Dining area dan table.
- [x] Catalog, modifier, dan station routing.
- [x] Order lifecycle dan cancellation.
- [x] POS Hub dan atomic order submission.
- [x] KDS dan BDS terpisah sesuai station.
- [x] Payment dan refund.
- [x] Receipt dan reprint audit.
- [x] Inventory ledger dan stock opname.
- [x] Recipe version dan stock consumption.
- [x] Supplier dan purchase receipt.
- [x] Loyalty ledger.
- [x] Dashboard dan laporan direkonsiliasi ke sumber transaksi.
- [x] Audit log dan reason untuk aksi sensitif.

### 5.6 Pembayaran

- [x] Cash flow diuji dari awal sampai receipt.
- [x] QRIS/debit/kredit diberi label sandbox jika belum ada provider live.
- [x] Webhook sandbox memverifikasi signature. *(HMAC salah ditolak `401`.)*
- [x] Duplicate callback tidak menggandakan pembayaran.
- [x] Refund memiliki permission dan audit trail.
- [x] Status pembayaran tidak disamakan dengan status KDS/BDS.
- [x] Rekonsiliasi nominal dan status diuji.

---

## 6. Checklist Audit GOWA

### 6.1 Build dan dependency

- [ ] Tag/commit GOWA dicatat.
- [ ] Versi Go sesuai dengan `go.mod` dan build configuration.
- [ ] Build berhasil dari source bersih.
- [ ] Test suite dijalankan dan hasilnya dicatat.
- [ ] Dependency dan lisensi diperiksa.
- [ ] Image container menggunakan versi/tag tetap, bukan tag mengambang tanpa kontrol.

### 6.2 API dan akses

- [ ] Daftar endpoint diambil dari OpenAPI dan route aktual.
- [ ] Endpoint pengiriman pesan membutuhkan autentikasi.
- [ ] Endpoint administrasi/device tidak terbuka ke jaringan publik tanpa kontrol.
- [ ] CORS dan trusted origin dibatasi.
- [ ] Rate limit dan batas ukuran request diperiksa.
- [ ] Error API tidak membocorkan secret/session.
- [ ] API key/token dapat dirotasi.

### 6.3 Device dan sesi WhatsApp

- [ ] Alur pairing diuji pada akun uji yang diotorisasi.
- [ ] QR dan session tidak dicatat ke log.
- [ ] Reconnect dan device disconnect ditangani.
- [ ] Session tersimpan pada volume persisten yang sesuai.
- [ ] Multi-device isolation diuji.
- [ ] Prosedur logout/revoke device terdokumentasi.
- [ ] Risiko pemblokiran/limit penggunaan dan kepatuhan kebijakan WhatsApp dievaluasi.

### 6.4 Webhook dan event

- [ ] URL webhook hanya dapat diakses melalui jalur yang direncanakan.
- [ ] Signature diverifikasi menggunakan secret yang benar.
- [ ] Timestamp dan toleransi waktu diverifikasi.
- [ ] Replay event ditolak atau di-idempotent-kan.
- [ ] Duplicate delivery tidak menggandakan proses.
- [ ] Timeout dan retry delivery dipahami.
- [ ] Payload divalidasi sebelum diproses.
- [ ] Pesan masuk dan pesan keluar dapat dibedakan.
- [ ] PII dan isi pesan tidak dicatat berlebihan.

### 6.5 Storage dan operasional

- [ ] Database GOWA terpisah dari database POS.
- [ ] Volume database dan media persisten.
- [ ] Backup dan restore diuji.
- [ ] Healthcheck dan restart policy sesuai.
- [ ] Log memiliki redaction untuk secret dan data sensitif.
- [ ] Kapasitas media dan retensi ditentukan.
- [ ] Monitoring device, API, webhook, dan storage tersedia.

---

## 7. Audit Kelayakan Integrasi POS–GOWA

### 7.1 Prinsip batas tanggung jawab

| Fungsi | Pemilik |
|---|---|
| Harga, pajak, diskon, order, pembayaran | POS |
| Customer master dan consent komunikasi | POS |
| Status KDS/BDS dan kesiapan pesanan | POS |
| Pengiriman dan penerimaan pesan WhatsApp | GOWA |
| Mapping event bisnis ke notifikasi | Notification Service POS |
| Delivery state dan correlation ID | Notification Service POS |
| Pairing dan lifecycle perangkat WhatsApp | GOWA |

GOWA tidak boleh menjadi sumber kebenaran untuk order, pembayaran, stok, atau receipt POS.

### 7.2 Use case yang dinilai

| ID | Use case | Trigger POS | Kriteria penerimaan | Status |
|---|---|---|---|---|
| INT-WA-001 | Konfirmasi order | Order berhasil disubmit | Satu notifikasi untuk satu event valid | `NOT_STARTED` |
| INT-WA-002 | Konfirmasi pembayaran | Payment berstatus sukses | Hanya dikirim setelah status authoritative POS sukses | `NOT_STARTED` |
| INT-WA-003 | Pesanan siap | Semua item relevan berstatus ready | Pesan sesuai order dan penerima yang benar | `NOT_STARTED` |
| INT-WA-004 | Struk digital | Receipt tersedia | Tautan/file aman dan tidak membocorkan transaksi lain | `NOT_STARTED` |
| INT-WA-005 | Stok menipis | Threshold inventory tercapai | Notifikasi hanya ke role/penerima yang berwenang | `NOT_STARTED` |
| INT-WA-006 | Pesan masuk pelanggan | Webhook GOWA diterima | Pesan divalidasi dan ditautkan ke customer bila cocok | `NOT_STARTED` |

### 7.3 Rancangan komponen integrasi

Nama service usulan: `pos-whatsapp-gateway` atau `notification-service`.

Tanggung jawab minimal:

- Membaca event dari outbox POS.
- Memetakan event ke template pesan.
- Memeriksa consent, nomor tujuan, dan aturan pengiriman.
- Memanggil GOWA REST API.
- Menyimpan hasil pengiriman dan correlation ID.
- Melakukan retry terkontrol.
- Menerima webhook GOWA dan memvalidasi signature.
- Menyimpan audit tanpa menyimpan isi pesan sensitif secara berlebihan.

### 7.4 Data model usulan — belum disetujui untuk migration

| Tabel | Tujuan | Catatan |
|---|---|---|
| `notification_outbox` | Antrian event notifikasi transaksional | Ditulis dalam transaksi bisnis POS |
| `notification_logs` | Status pengiriman dan hasil | Simpan correlation ID dan error teredaksi |
| `notification_templates` | Template pesan per event/bahasa | Hindari hardcoded copy di business logic |
| `customer_contact_preferences` | Consent, opt-out, dan kanal komunikasi | Hormati pilihan pelanggan |
| `webhook_inbox` | Idempotency event masuk dari GOWA | Unique provider event ID bila tersedia |

Sebelum migration dibuat, periksa schema yang sudah ada agar tidak membuat tabel atau fungsi duplikat.

### 7.5 Failure handling wajib

- GOWA down: transaksi POS tetap berhasil; notifikasi masuk retry queue.
- Timeout: jangan langsung mengirim ulang tanpa idempotency/correlation check.
- Duplicate webhook: diproses paling banyak satu kali secara efektif.
- Invalid signature: ditolak dan dicatat sebagai security event.
- Nomor tidak valid/opt-out: tidak dikirim; alasan tercatat.
- GOWA mengembalikan error: status notifikasi berubah, bukan status order/payment.
- Retry habis: masuk dead-letter/manual review; tidak retry tanpa batas.

---

## 8. Security, Privacy, dan Compliance

- [ ] Semua secret disimpan melalui secret manager/environment aman.
- [ ] Tidak ada secret di source, dokumentasi, log, atau screenshot.
- [ ] POS dan GOWA memakai credential yang berbeda.
- [ ] Koneksi service-to-service dibatasi pada Docker network yang diperlukan.
- [ ] GOWA tidak dipublikasikan ke internet kecuali memang diperlukan dan dilindungi.
- [ ] Webhook memakai TLS saat melewati jaringan tidak tepercaya.
- [ ] Signature dan timestamp diverifikasi sesuai kontrak GOWA.
- [ ] PII pelanggan dibatasi berdasarkan kebutuhan.
- [ ] Consent/opt-out pelanggan dihormati.
- [ ] Retensi pesan, media, dan log ditetapkan.
- [ ] Akses admin/device dibatasi dan diaudit.
- [ ] Backup terenkripsi dan akses backup dibatasi.
- [ ] Incident response dan rotasi credential terdokumentasi.

---

## 9. Rencana Pengujian

| ID | Pengujian | Jenis | Kriteria lulus | Status |
|---|---|---|---|---|
| AUD-001 | Frontend production build | BUILD | Exit code 0 | `PASS` (`docker compose build frontend` — `tsc && vite build`) |
| AUD-002 | Backend compile | BUILD | Compile tanpa error | `PASS` (`docker compose build backend` — Rust release) |
| AUD-003 | Backend unit tests | TEST | Semua test wajib lulus | `PASS` (`cargo test --lib` — 7/7 passed) |
| AUD-004 | Database migration fresh | RUNTIME | Semua migration berhasil | `PASS` (50 tabel terbentuk, seed idempotent) |
| AUD-005 | API health/readiness | RUNTIME | Status sesuai dependensi | `PASS` (`/health` ok, `/ready` DB connected) |
| AUD-006 | Login dan RBAC | TEST/RUNTIME | Akses sesuai role | `PASS` (8 role login, 401/403, logout revokes token) |
| AUD-007 | Order submit idempotency | TEST | Retry tidak menggandakan order | `PASS` (`Idempotency-Key` replay mengembalikan order sama) |
| AUD-008 | Payment callback replay | TEST | Callback duplikat tidak menggandakan pembayaran | `PASS` (`duplicate_ignored: true`, bad HMAC `401`) |
| AUD-009 | KDS/BDS state flow | TEST/MANUAL | Transisi valid dan terpisah | `PASS` (API E2E; verifikasi visual browser opsional) |
| AUD-010 | Inventory ledger | TEST | Movement konsisten dan idempotent | `PASS` (`-36g` kopi, replay tidak memotong ganda) |
| AUD-011 | SSE reconnect/resync | TEST | Client pulih tanpa kehilangan konsistensi | `PARTIAL` (HTTP `200 text/event-stream` terverifikasi; token query string `FINDING-002`) |
| AUD-012 | GOWA build/test | BUILD/TEST | Hasil tercatat dan lulus kriteria | `BLOCKED` (Go `1.27.5` / image `golang` belum tersedia lokal) |
| AUD-013 | GOWA API auth | SECURITY | Request tanpa credential ditolak | `PARTIAL` (`STATIC` — default tolak non-loopback tanpa auth; `/statics` belum auth default `FINDING-014`) |
| AUD-014 | Webhook invalid signature | SECURITY | Event ditolak | `PASS` (POS webhook HMAC; GOWA `X-Hub-Signature-256` & timestamp verified static) |
| AUD-015 | Duplicate webhook | TEST | Tidak diproses ganda | `PASS` (POS webhook; GOWA menyediakan `X-Webhook-Request-Id`) |
| AUD-016 | GOWA unavailable | TEST | POS tetap dapat melakukan transaksi | `NOT_STARTED` (Integrasi belum diimplementasikan) |
| AUD-017 | Notification retry | TEST | Retry terbatas dan dapat diaudit | `NOT_STARTED` (Integrasi belum diimplementasikan) |
| AUD-018 | Backup/restore | RUNTIME | Data dapat dipulihkan | `PASS` (`pg_dump -Fc` 139.9K → `pg_restore` 50/50 tabel, 3/3 order) |

---

## 10. Deployment dan Infrastruktur

### 10.1 Target topologi — usulan, bukan konfigurasi aktif

```text
                    Browser / POS Client
                            |
                         POS Nginx
                            |
                    POS Rust Backend
                      /           \
             POS PostgreSQL    Notification Worker
                                      |
                                Internal Network
                                      |
                                  GOWA API
                                      |
                                WhatsApp Network

GOWA Storage/Database: terpisah dari POS PostgreSQL
```

### 10.2 Pemeriksaan Docker

- [ ] Nama service dan container tidak bentrok dengan stack lain. *(`FINDING-006`: host port `3000` bentrok dengan default GOWA `3000:3000`.)*
- [x] Port host hanya dibuka jika diperlukan. *(`postgres:5432` & `backend:8080` hanya terikat ke `127.0.0.1`.)*
- [x] Database tidak dipublikasikan ke jaringan umum. *(`127.0.0.1:5432:5432`.)*
- [x] Volume persisten memiliki lokasi dan backup jelas. *(`pos_postgres_data`; backup/restore teruji `AUD-018`.)*
- [x] Healthcheck tidak hanya menguji proses hidup, tetapi kesiapan layanan.
- [x] Restart policy sesuai. *(`unless-stopped` pada seluruh service POS.)*
- [ ] Resource limit dipertimbangkan. *(`MEM_LIMIT=0`, `NANO_CPUS=0` pada ketiga container POS — `FINDING-005`.)*
- [ ] Log rotation diatur. *(`json-file` tanpa `max-size`/`max-file` pada POS — `FINDING-005`.)*
- [ ] Network internal digunakan untuk komunikasi service. *(Saat ini memakai satu default bridge `pos_default`.)*
- [x] `.env` tidak masuk Git. *(Dilindungi `.gitignore`.)*
- [x] Compose config diperiksa sebelum deployment. *(`docker compose config --quiet` exit `0`.)*
- [ ] Rollback image/configuration tersedia. *(Belum ada Git repo & image tag versi — `FINDING-007`, `FINDING-011`.)*

---

## 11. Format Pencatatan Temuan

Gunakan format ini untuk setiap temuan:

```markdown
### FINDING-XXX — Judul Temuan

- **Tanggal:**
- **Severity:** Critical / High / Medium / Low / Info
- **Area:** POS / GOWA / Integration / Infrastructure
- **Status:** Open / In Progress / Fixed / Accepted Risk / Closed
- **Evidence type:** STATIC / BUILD / TEST / RUNTIME / SECURITY / MANUAL
- **Lokasi:** path file, endpoint, service, atau log (tanpa secret)
- **Deskripsi:**
- **Dampak:**
- **Langkah reproduksi:**
- **Rekomendasi:**
- **Owner:**
- **Target penyelesaian:**
- **Verifikasi perbaikan:**
```

### Severity

| Severity | Definisi |
|---|---|
| Critical | Dapat menyebabkan kompromi sistem, kehilangan/korupsi transaksi, atau akses tidak sah berdampak luas |
| High | Risiko besar terhadap keamanan, transaksi, integritas, atau ketersediaan |
| Medium | Dampak terbatas atau terdapat workaround yang layak |
| Low | Dampak kecil, kualitas, usability, atau hardening |
| Info | Observasi atau rekomendasi tanpa kerentanan langsung |

### Daftar Temuan Aktual (2026-12-20)

| ID | Severity | Area | Status | Evidence | Lokasi | Ringkasan & Rekomendasi |
|---|---|---|---|---|---|---|
| `FINDING-001` | High | POS | Open | STATIC/SECURITY | `backend/src/routes/auth.rs`, `main.rs` | Tidak ada rate limiting pada `/api/v1/auth/login` dan endpoint sensitif. Tambahkan rate limiter per-IP/username (mis. `tower_governor` atau limit Nginx `limit_req_zone`). |
| `FINDING-002` | High | POS | Open | STATIC/SECURITY | `frontend/src/hooks/useRealtime.ts:27`, `backend/src/routes/ws.rs` | Token sesi SSE dikirim via query string (`?token=...`) sehingga berisiko tercatat di access log/proxy/history. Pindahkan ke cookie `HttpOnly; SameSite=Lax; Secure` atau one-time short-lived SSE ticket. |
| `FINDING-003` | High | POS | Open | STATIC/SECURITY | `backend/src/config.rs:17,24`, `backend/src/db.rs:21,44`, `docker-compose.yml`, `LoginPage.tsx` | Secret fallback dev (`change_me_dev_password_only`, `dev_sandbox_webhook_secret_change_in_prod`) dan `ENABLE_DEV_SEED=true` (password `demo1234`) aktif secara default jika `.env` tidak diisi. Wajib *fail-closed* saat production profile. |
| `FINDING-004` | Medium | Integration | Open | STATIC | `backend/src/services/audit.rs:55` | `outbox_events` langsung ditulis `status='PUBLISHED'` tanpa worker pengiriman nyata. Untuk integrasi GOWA, bangun `notification_outbox` + worker terpisah dengan `PENDING/RETRY/DEAD_LETTER`. |
| `FINDING-005` | Medium | Infrastructure | Open | RUNTIME/SECURITY | `frontend/nginx.conf`, `docker-compose.yml` | Nginx belum memiliki security headers (`X-Frame-Options`, `X-Content-Type-Options`, `Referrer-Policy`, `CSP`). Container POS juga belum mengatur `mem_limit`, `cpus`, dan log rotation (`max-size`/`max-file`). |
| `FINDING-006` | Medium | Infrastructure | Open | STATIC/RUNTIME | `docker-compose.yml` (POS vs GOWA) | `pos-frontend` mem-bind `0.0.0.0:3000->80` dan default GOWA juga `3000:3000`. Jangan ekspos port GOWA ke host/publik; pakai internal Docker network atau port berbeda (mis. `127.0.0.1:3001:3000`). |
| `FINDING-007` | Medium | POS | Open | STATIC/BUILD | `frontend/package.json`, `backend/Dockerfile`, `frontend/Dockerfile` | Tidak ada `frontend/package-lock.json` dan tag image builder/runtime (`rust:bookworm`, `node:20-alpine`, `nginx:alpine`) belum dipin versi/digest SHA-256. |
| `FINDING-008` | Medium | POS | Open | STATIC | `backend/src/routes/*.rs` | Endpoint list memakai `LIMIT` tetap (`50/100/200`) tanpa parameter `offset`/`cursor` dan total count. Tambahkan pagination standar. |
| `FINDING-009` | Medium | POS | Open | STATIC | `frontend/src/lib/api.ts`, `backend/src/models/domain.rs:6` | `apiFetch` belum memakai `AbortController` timeout; `can_transition_order` hanya dipakai di unit test dan belum dipanggil seragam di jalur mutasi order. |
| `FINDING-010` | Low | POS | Open | STATIC | `docs/03-atomic-design-mapping.md`, `docs/04-api-and-database-mapping.md` | *Doc drift*: beberapa nama komponen/tabel di dokumen (`DataTable`, `POSProductCatalog`, `table_sessions`, `payment_reconciliations`) tidak sama dengan export aktual (`StationOrderBoard`, `ReceiptPreviewModal`, `AppShellTemplate`, `PageToolbar`). |
| `FINDING-011` | Low | POS | Open | RUNTIME | `/home/rama/Documents/POS` | Belum berupa Git repository (`fatal: not a git repository`), menyulitkan pelacakan versi, code review, dan rollback. Inisialisasi `git init` dan commit baseline. |
| `FINDING-012` | Info | POS | Open | RUNTIME | `docker logs pos-backend` | Log startup mencatat seluruh DDL `0001_initial_schema.sql` sebagai *slow statement* (`1.326s > 1s`) pada migrasi awal. Normal saat bootstrap, tidak mengganggu operasi. |
| `FINDING-013` | Info | POS | Open | STATIC/TEST | `backend/src/routes/payments.rs` | Pembayaran QRIS/Debit/Kredit masih `SANDBOX` (bukan live provider). Harus tetap berlabel sandbox sampai kontrak provider disetujui. |
| `FINDING-014` | High | GOWA | Open | STATIC/SECURITY | `src/.env.example` (GOWA) | `APP_STATICS_REQUIRE_AUTH=false` default memungkinkan siapa saja yang memiliki URL `/statics` mengunduh QR/media. Wajib set `true` saat integrasi. |
| `FINDING-015` | Medium | GOWA | Open | STATIC/SECURITY | `src/.env.example` (GOWA) | `APP_UI_AUTO_UPDATE=true` default mengunduh dashboard dari GitHub release tanpa SHA-256 pin. Set `APP_UI_AUTO_UPDATE=false` atau `APP_UI_ENABLED=false` pada integrasi produksi. |
| `FINDING-016` | Medium | GOWA | Open | STATIC/SECURITY | `src/.env.example` (GOWA) | `WHATSAPP_WEBHOOK_SECRET` kosong menghasilkan secret acak yang berubah tiap restart. Wajib isi secret stabil (`openssl rand -hex 32`). |
| `FINDING-017` | Info | GOWA | Open | BLOCKED | `src/go.mod` (`go 1.27.5`) | `AUD-012` (build/test suite GOWA) belum dijalankan karena Go `1.27.5` / image `golang` tidak tersedia lokal. |

---

## 12. Risk Register

| ID | Risiko | Dampak | Mitigasi | Status |
|---|---|---|---|---|
| RISK-001 | GOWA tidak tersedia | Notifikasi tertunda | Outbox, retry terbatas, dead-letter | `OPEN` |
| RISK-002 | Event terkirim dua kali | Pelanggan menerima pesan duplikat | Idempotency dan deduplication | `OPEN` |
| RISK-003 | Webhook palsu/replay | Data atau aksi tidak sah | Signature, timestamp, replay protection | `OPEN` |
| RISK-004 | Session WhatsApp hilang | Perangkat perlu pairing ulang | Volume persisten dan backup sesuai dukungan | `OPEN` |
| RISK-005 | Secret bocor | Pengambilalihan API/session | Secret isolation, rotation, redaction | `OPEN` |
| RISK-006 | Pesan ke nomor salah | Kebocoran informasi pelanggan | Validasi penerima dan minimisasi isi pesan | `OPEN` |
| RISK-007 | Database tercampur | Coupling dan risiko korupsi | Database terpisah | `OPEN` |
| RISK-008 | API GOWA berubah | Integrasi rusak | Version pinning dan contract test | `OPEN` |
| RISK-009 | Sandbox dianggap live | Risiko transaksi finansial | Label sandbox dan provider approval | `OPEN` |
| RISK-010 | Perubahan merusak POS berjalan | Gangguan operasional | Baseline test, backup, staged rollout, rollback | `OPEN` |

---

## 13. Keputusan Arsitektur yang Dibutuhkan

| ID | Keputusan | Opsi/pertanyaan | Status |
|---|---|---|---|
| ADR-001 | Versi GOWA | Tag/release yang akan dipin | `NEEDS_DECISION` |
| ADR-002 | Deployment | Satu host Docker atau host terpisah | `NEEDS_DECISION` |
| ADR-003 | Database GOWA | Engine dan strategi persistence sesuai dukungan versi | `NEEDS_DECISION` |
| ADR-004 | Jalur event | PostgreSQL outbox + worker atau mekanisme lain | `NEEDS_DECISION` |
| ADR-005 | Inbound WhatsApp | Hanya notifikasi atau juga customer service | `NEEDS_DECISION` |
| ADR-006 | Template | Bahasa, format, approval, dan pengelola template | `NEEDS_DECISION` |
| ADR-007 | Consent | Cara mendapatkan, mencatat, dan mencabut persetujuan | `NEEDS_DECISION` |
| ADR-008 | Retensi | Retensi pesan, media, webhook, dan log | `NEEDS_DECISION` |
| ADR-009 | Exposure | Akses internal saja atau webhook publik melalui gateway | `NEEDS_DECISION` |

Setiap keputusan final harus memiliki alasan, konsekuensi, tanggal, dan approver.

---

## 14. Gate Kelulusan Audit

### Gate A — POS Baseline

- Build frontend/backend lulus.
- Migration database lulus.
- Alur inti order, pembayaran cash, receipt, KDS/BDS, dan inventory teruji.
- RBAC dan audit log terverifikasi.
- Tidak ada temuan Critical yang terbuka.

### Gate B — GOWA Baseline

- Versi dan commit dipin.
- Build dan test lulus.
- API auth dan device management diamankan.
- Webhook signature/replay behavior terverifikasi.
- Storage/session persistence dan backup dipahami.
- Tidak ada temuan Critical yang terbuka.

### Gate C — Integration Sandbox

- POS dan GOWA berjalan terpisah.
- Notifikasi hanya berjalan pada data/nomor uji yang diotorisasi.
- POS tetap berfungsi saat GOWA dimatikan.
- Outbox, retry, deduplication, dan delivery log teruji.
- Webhook invalid/duplicate ditolak atau di-deduplicate.
- Tidak ada pengiriman massal atau broadcast produksi pada tahap uji.

### Gate D — Production Readiness

- Semua temuan Critical dan High ditutup atau memiliki risk acceptance tertulis.
- Secret, backup, restore, monitoring, alerting, dan rollback siap.
- Consent, privacy, retention, dan operational ownership disetujui.
- Provider, akun, dan metode operasional WhatsApp disetujui.
- UAT dan persetujuan Product Owner selesai.

**Status keseluruhan tidak boleh dinyatakan `PASS` hanya berdasarkan inspeksi statis.**

---

## 15. Ringkasan Audit Berjalan

| Area | Status saat ini | Catatan |
|---|---|---|
| POS static inventory | `PASS` | Seluruh file, route, schema, dan doc drift dicatat (`FINDING-010`, `FINDING-011`) |
| POS build/runtime | `PASS` | Build frontend/backend sukses, 7/7 unit test, E2E API TEST-001..014, backup/restore 50/50 tabel (`AUD-018`) |
| POS security verification | `PARTIAL` | RBAC, HMAC, Argon2id, parameter binding lulus; masih ada `FINDING-001`..`FINDING-003` (High) & `FINDING-005` (Medium) |
| GOWA source inventory | `PASS` | Versi `v10.7.0` (MIT), OpenAPI, webhook signature/timestamp/retry, idempotency, Dockerfile diaudit (`STATIC`) |
| GOWA runtime/security | `PARTIAL` | `AUD-012` `BLOCKED` (Go `1.27.5` belum lokal); temuan hardening `FINDING-014`..`FINDING-016` dicatat |
| Integration design | `IN_PROGRESS` | Kelayakan tinggi karena GOWA sudah mendukung HMAC+timestamp+request-id+retry+idempotency; butuh `ADR-001`..`ADR-009` |
| Integration implementation | `NOT_STARTED` | Menunggu perbaikan temuan High POS/GOWA & persetujuan ADR |
| Production readiness | `FAIL` | Belum boleh diklaim siap produksi (Gate A/B/C/D belum tertutup semua) |

### Kesimpulan Audit & Rekomendasi Kelayakan Integrasi

1. **Gate A (POS Baseline):** Build, migrasi, E2E inti, RBAC, dan backup/restore **lulus**, tetapi 3 temuan **High** (`FINDING-001`, `FINDING-002`, `FINDING-003`) wajib ditutup sebelum menuju produksi.
2. **Gate B (GOWA Baseline):** Secara arsitektur **sangat layak** untuk diintegrasikan dengan POS karena sudah memiliki `X-Hub-Signature-256`, `X-Webhook-Timestamp`, `X-Webhook-Request-Id`, exponential backoff retry, `Idempotency-Key`, dan opt-in send pacing (`429`). Namun, **wajib** mengaktifkan `APP_STATICS_REQUIRE_AUTH=true`, menonaktifkan `APP_UI_AUTO_UPDATE`, menetapkan `WHATSAPP_WEBHOOK_SECRET` stabil, memisahkan database/volume, dan memverifikasi build/test (`AUD-012`).
3. **Langkah berikutnya yang disarankan (setelah persetujuan):**
   - Putuskan `ADR-001` s/d `ADR-009` (khususnya jalur event outbox + worker terpisah & port internal GOWA).
   - Tutup `FINDING-001` s/d `FINDING-006` pada POS (rate limit, SSE ticket/cookie, fail-closed prod secret, security headers, log rotation, resource limits).
   - Inisialisasi Git repository pada `/home/rama/Documents/POS` agar setiap perubahan memiliki baseline dan rollback yang aman.

---

## 16. Riwayat Perubahan

| Versi | Tanggal | Perubahan | Penanggung jawab |
|---|---|---|---|
| 1.0 | 2026-12-20 | Kerangka audit POS, GOWA, dan integrasi dibuat | Tim proyek |
| 1.1 | 2026-12-20 | Hasil audit teknis POS (static/build/test/runtime/security/backup-restore) & audit statis GOWA v10.7.0 dilengkapi (`FINDING-001`..`FINDING-017`, `AUD-001`..`AUD-018`) | Audit otomatis (read-only) |
