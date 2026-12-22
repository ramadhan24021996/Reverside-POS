# DEV PHASE 1 — DEVELOPMENT TEST MATRIX

**Status Eksekusi:** Seluruh test case di bawah adalah **rencana uji untuk DEV Phase 2** (`NOT RUN` — tidak diklaim PASS sebelum dieksekusi dengan bukti aktual).

| Test ID | Kategori | Objective | Preconditions | Test Procedure | Expected Result | Actual Result | Evidence | Status |
|---|---|---|---|---|---|---|---|---|
| `DEV-BE-01` | Backend | Health & readiness endpoint | Stack DEV aktif | `GET /health` dan `GET /ready` | HTTP `200`, `database=connected` | — | — | `NOT RUN` |
| `DEV-BE-02` | Backend | Rust unit tests (`--lib --locked`) | Cargo toolchain | `cargo test --lib --locked` | Seluruh 41 unit test lulus | — | — | `NOT RUN` |
| `DEV-BE-03` | Backend | Production fail-closed config | Unit test config | Jalankan test `APP_ENV=production` tanpa secret | Gagal startup (`Err`) | — | — | `NOT RUN` |
| `DEV-FE-01` | Frontend | TypeScript & Vite build | `frontend/node_modules` | `npm run build` | Exit `0`, bundle `dist/` terbentuk | — | — | `NOT RUN` |
| `DEV-FE-02` | Frontend | Light/Night theme toggle & persistensi | Browser `localhost:3000` | Klik ikon Sun/Moon → reload | Class `dark` tersimpan di `localStorage` | — | — | `NOT RUN` |
| `DEV-FE-03` | Frontend | Sidebar hide/show toggle | Login sebagai `admin`/`owner` | Klik ikon sebelah `Reverside POS` → expand di top bar | State tersimpan di `pos_sidebar_hidden` | — | — | `NOT RUN` |
| `DEV-FE-04` | Frontend | Dinamis nama toko & telepon | Login sebagai `owner`/`admin` | Edit `outlet_name`/`outlet_phone` di Pengaturan | Sidebar langsung ter-update, `Reverside POS` tetap paling atas | — | — | `NOT RUN` |
| `DEV-FE-05` | Frontend | Animasi exaggeration | Halaman POS & Orders | Buat order / batalkan order | Overlay pop/burst (sukses) & shake (batal) tampil | — | — | `NOT RUN` |
| `DEV-DB-01` | Database | Verifikasi migrasi 1–7 pada DB kosong | DB uji kosong `pos_dev_test` | Jalankan backend startup migration | `max_migration=7`, seluruh `success=true` | — | — | `NOT RUN` |
| `DEV-DB-02` | Database | Constraint CHECK & FK integrity | DB uji `pos_dev_test` | Insert status/order_type invalid | Ditolak oleh PostgreSQL CHECK constraint | — | — | `NOT RUN` |
| `DEV-POS-01` | POS Logic | Order `DINE_IN` wajib meja | DB uji + shift OPEN | `POST /orders` `DINE_IN` tanpa `table_id` | HTTP `400` | — | — | `NOT RUN` |
| `DEV-POS-02` | POS Logic | Order `TAKEAWAY` tanpa meja | DB uji | `POST /orders` `TAKEAWAY` `table_id=null` | HTTP `200`, tiket KDS/BDS terbuat | — | — | `NOT RUN` |
| `DEV-POS-03` | POS Logic | Order `ONLINE` + channel/ref | DB uji | `POST /orders` `ONLINE` `order_channel=GOFOOD` | HTTP `200`, tersimpan & tampil badge di Daftar Order | — | — | `NOT RUN` |
| `DEV-POS-04` | POS Logic | Kalkulasi pajak & service charge | DB uji | Buat order dengan item & modifier | Subtotal, service, tax, total akurat | — | — | `NOT RUN` |
| `DEV-PAY-01` | Payment | Pembayaran `CASH` & idempotency | Order `CONFIRMED` | `POST /payments/cash` 2x dengan `Idempotency-Key` sama | 1 payment, 1 receipt, `idempotent_replay=true` | — | — | `NOT RUN` |
| `DEV-PAY-02` | Payment | QRIS Sandbox Adapter lifecycle | `PAYMENT_PROVIDER=sandbox` | `POST /payments/qris` → `/check` → `/sandbox-simulate` | Transisi `PENDING` → `SUCCEEDED`, 1 receipt | — | — | `NOT RUN` |
| `DEV-PAY-03` | Payment | Invalid Midtrans webhook signature | Endpoint webhook aktif | `POST /webhooks/midtrans` dengan `signature_key` salah | HTTP `401`, tercatat `signature_valid=false` | — | — | `NOT RUN` |
| `DEV-GOWA-01` | GOWA | Failure isolation saat GOWA mati | `pos-gowa-sandbox` `Exited` | Buat order & bayar `CASH` | Transaksi POS tetap `SUCCEEDED` tanpa block | — | — | `NOT RUN` |
| `DEV-GOWA-02` | GOWA | Webhook signature & replay protection | DB uji terisolasi | Kirim webhook tanpa/salah HMAC & duplikat | Ditolak `401` / deduplikasi | — | — | `NOT RUN` |
| `DEV-SEC-01` | Security | Auth & RBAC enforcement | User `CASHIER` & unauth | Akses endpoint admin & config tanpa izin | HTTP `401` / `403` | — | — | `NOT RUN` |
| `DEV-SEC-02` | Security | Isolasi lintas outlet | 2 outlet di DB uji | `GET`/`check`/`expire` payment outlet lain | HTTP `404` | — | — | `NOT RUN` |
| `DEV-SEC-03` | Security | CORS origin desktop Tauri | Backend aktif | Preflight `Origin: tauri://localhost` | Diizinkan oleh `Access-Control-Allow-Origin` | — | — | `NOT RUN` |
| `DEV-INT-01` | Integration | SSE realtime event update | Frontend + backend aktif | Buat order di 1 sesi → pantau Dashboard/KDS | `Realtime Aktif` menerima event tanpa reload | — | — | `NOT RUN` |
| `DEV-PERF-01` | Performance | Response latency baseline | DB uji | 20 request beruntun `/health` & `/api/v1/orders` | p95 < 200ms tanpa error 5xx | — | — | `NOT RUN` |
