# Laporan Audit Mendalam & Perbaikan Keamanan — Reverside POS

Dokumen ini merangkum hasil audit menyeluruh lintas backend, frontend, database, Docker Compose, dan skrip operasional, beserta status perbaikan yang sudah diterapkan.

---

## Ringkasan Eksekutif

| Kategori | Status | Catatan |
|---|---|---|
| Isolasi Multi-Outlet (`outlet_id`) | **Diperbaiki** | Seluruh route (`users`, `shifts`, `reports`, `orders`, `preparation`, `tables`, `audit`, `customers`, `catalog`, `inventory`, `payments`) dan broadcast SSE (`RealtimeHub`) kini terisolasi per `outlet_id` |
| Akurasi Tutup Shift & Refund Tunai | **Diperbaiki** | `fetch_cash_totals` dipindah setelah `FOR UPDATE`, refund `CASH` hanya masuk ke shift `OPEN`, dan kas fisik di `ShiftsPage.tsx` tidak auto-terisi `expected_cash` |
| Anti-Deadlock Pindah Meja & Race Poin | **Diperbaiki** | `transfer_table` mengunci baris urut UUID; `adjust_points` & `redeem_points` mengunci baris `members FOR UPDATE` |
| Idempotensi Konsumsi Stok Lintas Trigger | **Diperbaiki** | `source_ref` `CONSUME:...` tidak lagi memuat `:{trigger}`, mencegah *double deduction* saat setting berubah |
| Akurasi Timezone Laporan (`Asia/Jakarta`) | **Diperbaiki** | `parse_range()` dan ringkasan harian kini eksplisit memakai WIB (`+07:00`) |
| Konsistensi Kebijakan Password | **Diperbaiki** | Minimal **8 karakter** diterapkan konsisten di Setup Awal, `create_user`, dan `reset_password` |
| Skrip Setup & Compose (`dev`, `prod`, `staging`) | **Diperbaiki** | Auto-create `pos_gowa_internal`, `Caddyfile.staging`, `.env.staging.example`, dan override `GOWA_BASE_URL` |
| Keamanan Frontend & Pola Berisiko | **Bersih** | Nihil `dangerouslySetInnerHTML`, `innerHTML`, `eval(`, `document.write`, `window.open(`, maupun SQL string interpolation |
| Tindak Lanjut Opsional & Uji Perangkat Keras | **Terbuka** | Lihat Bagian C di bawah |

---

## Bagian A — Temuan & Perbaikan yang Sudah Diterapkan

### 1. Isolasi Multi-Outlet (`outlet_id`)
- **`backend/src/routes/users.rs`**
  - `list_users`: menambahkan `WHERE u.outlet_id = $1`.
  - `update_user`, `assign_roles`, `reset_password`: memverifikasi user target milik `auth.outlet_id` (mengembalikan `404` jika berbeda outlet) dan menambahkan filter `AND outlet_id = $3` pada `UPDATE`.
- **`backend/src/routes/shifts.rs`**
  - `current_shift`, `record_cash_movement`, `close_shift`, `approve_shift`: menambahkan filter `AND outlet_id = $2`.
- **`backend/src/routes/reports.rs`**
  - `dashboard_summary`: `kitchen_queue` dan `bar_queue` kini melakukan `JOIN preparation_tickets pt ON pt.id = pi.ticket_id` dan memfilter `WHERE pt.outlet_id = $1`.
- **`backend/src/routes/orders.rs`**
  - `insert_order_item_tx`: menerima `outlet_id` dari handler pemanggil dan memfilter produk dengan `WHERE id = $1 AND outlet_id = $2`.
- **`backend/src/routes/preparation.rs`**
  - `flag_item_issue`: melakukan `JOIN preparation_tickets pt ON pt.id = pi.ticket_id` dan memfilter `WHERE pi.id = $1 AND pt.outlet_id = $2`.
- **`backend/src/routes/tables.rs`**
  - `update_table_status`: memverifikasi meja aktif milik `auth.outlet_id` (mengembalikan `404` jika tidak ada) dan menambahkan `AND outlet_id = $3` pada `UPDATE`.

### 2. Race Condition Tutup Shift
- **`backend/src/routes/shifts.rs` (`close_shift`)**
  - `fetch_cash_totals` diubah agar menerima `sqlx::Executor` dan dipanggil **di dalam transaksi** setelah baris `cashier_shifts` dikunci dengan `SELECT ... FOR UPDATE`.
  - Mencegah selisih `expected_cash` / `variance` jika ada transaksi tunai masuk tepat bersamaan dengan penutupan shift.

### 3. Bug Timezone Laporan (`Asia/Jakarta / +07:00`)
- **`backend/src/routes/reports.rs`**
  - `parse_range()` kini menginterpretasikan filter tanggal `YYYY-MM-DD` pada offset **WIB (`+07:00`)** lalu mengonversi ke UTC untuk query `TIMESTAMPTZ` (sebelumnya memakai UTC sehingga transaksi pukul `00:00–06:59 WIB` masuk ke hari sebelumnya).
  - `today_sales` dan `today_tx` kini eksplisit memakai `(p.created_at AT TIME ZONE 'Asia/Jakarta')::date = (NOW() AT TIME ZONE 'Asia/Jakarta')::date` agar tidak bergantung pada timezone sesi database.

### 4. Konsistensi Kebijakan Password
- **`backend/src/routes/users.rs`**
  - `create_user` dan `reset_password` dinaikkan dari minimal **6 karakter** menjadi minimal **8 karakter**, selaras dengan validasi pada First-Run Setup Wizard (`POST /api/v1/auth/setup`).

### 5. Perbaikan Infrastruktur & UI dari Audit Sebelumnya
- `setup.sh` & `setup.ps1`: otomatis membuat Docker network `pos_gowa_internal` jika belum ada.
- `docker-compose.yml`: mengubah `GOWA_BASE_URL` menjadi `${GOWA_BASE_URL-http://pos-gowa-sandbox:3000}` agar nilai kosong tetap kosong.
- `docker-compose.staging.yml`, `Caddyfile.staging`, `.env.staging.example`: melengkapi konfigurasi staging Caddy reverse proxy (SSE tanpa buffering).
- `reverside.conf.example`, `setup-prod.sh`, `Caddyfile`, `docker-compose.prod.yml`: alur deploy produksi 1-file dengan HTTPS otomatis & backup harian PostgreSQL.
- `frontend/src/components/pages/LoginPage.tsx`: menambahkan **Pengaturan Server** (validasi URL, **Tes Koneksi**, **Simpan**, **Reset Default**).
- `frontend/src/components/pages/PrintersPage.tsx`: menambahkan tombol & modal **Edit Printer** (`PUT /printers/:id`).
- `frontend/src/components/pages/WhatsAppIntegrationPage.tsx`: menghapus duplikasi banner notifikasi.
- `.gitignore`: menambahkan `reverside.conf`, `.env.prev`, `.env.staging`, `frontend/test-results/`, dan `playwright-report/`.

### 6. Perbaikan Audit Putaran Kedua
- **`backend/src/routes/audit.rs`**: `list_audit_logs` dan `list_outbox` kini memfilter `WHERE outlet_id = $1`.
- **`backend/src/routes/customers.rs`**:
  - `update_customer`: menambahkan `AND outlet_id = $6` dan mengembalikan `404` jika tidak ditemukan.
  - `register_member`: memverifikasi `customer_id` milik `auth.outlet_id`.
  - `member_ledger`: menambahkan `AND outlet_id = $2`.
  - `adjust_points`: menambahkan `SELECT ... FROM members WHERE id = $1 AND outlet_id = $2 FOR UPDATE` untuk mencegah race condition saldo poin negatif & akses lintas outlet.
- **`backend/src/routes/tables.rs` (`transfer_table`)**: mengunci 2 baris meja secara deterministik (`ORDER BY id FOR UPDATE`) agar bebas deadlock, memfilter `outlet_id`, serta mengembalikan `404` jika meja tidak ada.
- **`backend/src/routes/payments.rs` (`refund`)**: refund `CASH` kini diarahkan ke shift **`OPEN`** milik kasir pemroses (atau shift asal jika masih `OPEN`), sehingga shift yang sudah `CLOSED`/`PENDING_APPROVAL` tidak pernah berubah.
- **`frontend/src/components/pages/ShiftsPage.tsx`**: menghapus auto-fill `setCountedCash(cur.expected_cash)` agar kasir benar-benar menghitung uang fisik dan input tidak tertimpa saat refresh.

### 7. Perbaikan Audit Berurutan Graphify (Putaran Ketiga)
- **`backend/src/routes/orders.rs` (`submit_order`)**: memverifikasi `outlet_id == auth.outlet_id` sebelum memanggil `submit_order_and_route_tx`.
- **`backend/src/routes/orders.rs` (`redeem_points`)**:
  - Mengunci order (`WHERE id = $1 AND outlet_id = $2 FOR UPDATE`) dan menolak redeem pada order yang sudah `PAID`/`PARTIALLY_REFUNDED`/`REFUNDED`/`CANCELLED`/`REJECTED`/`COMPLETED`.
  - Mengunci baris `members` (`WHERE id = $1 AND outlet_id = $2 FOR UPDATE`) untuk mencegah *double-redeem* bersamaan.
  - Membatasi nilai diskon poin agar tidak melebihi sisa subtotal order (`subtotal - discount_amount - loyalty_discount_amount`).
- **`backend/src/services/inventory.rs` (`consume_recipes_for_order_tx`)**: menghapus suffix `:{trigger}` dari `source_ref` (`CONSUME:{order_item_id}:{ingredient_id}:v{version_number}`) agar perubahan `stock_deduction_trigger` tidak pernah memotong stok dua kali.

### 8. Perbaikan Penelusuran Lanjutan (Putaran Keempat)
- **`backend/src/routes/orders.rs`**:
  - `apply_discount`: memfilter `outlet_id`, menolak diskon pada order lunas/dibatalkan, dan mengembalikan `404` bila order tidak ditemukan.
  - `cancel_order`: memfilter `outlet_id`.
  - `cancel_order_item`: memverifikasi order milik `auth.outlet_id` & belum lunas/dibatalkan, serta mengembalikan `404` jika item tidak ditemukan.
  - `mark_order_served`: memfilter `outlet_id` dan mengembalikan `404` (bukan `500`) jika order tidak ditemukan.
- **`backend/src/routes/payments.rs` (`pay_cash`)**: menambahkan filter `outlet_id` pada pengecekan `idempotency_key` replay dan lookup shift `OPEN`.
- **`backend/src/routes/inventory.rs`**:
  - `create_manual_movement`: memverifikasi bahan baku aktif milik `auth.outlet_id`.
  - `create_opname`: menolak `counted_quantity < 0`, memfilter `i.outlet_id = auth.outlet_id`, dan mengembalikan `404` bila bahan tidak ditemukan.

### 9. Perbaikan Audit Akhir — Catalog, Inventori PO, & Realtime SSE (Putaran Kelima)
- **`backend/src/routes/catalog.rs` (`update_product`)**: menambahkan validasi `station_code` (`KITCHEN`/`BAR`), filter `AND outlet_id = $8`, dan mengembalikan `404` bila produk tidak ditemukan.
- **`backend/src/routes/inventory.rs`**:
  - `save_recipe_version`: memverifikasi `product_id` & setiap `ingredient_id` aktif milik `auth.outlet_id` dan memfilter `recipes` berdasarkan `outlet_id`.
  - `create_purchase_receipt`: memverifikasi `supplier_id` & `ingredient_id` aktif milik `auth.outlet_id`, menolak `unit_cost < 0`, serta menyertakan `pr_item_id` dalam `source_ref` (`PURCHASE:{pr_id}:{pr_item_id}`) agar 2 baris PO dengan bahan sama tetap menambah stok keduanya.
- **`backend/src/realtime.rs`, `backend/src/routes/ws.rs`, `backend/src/services/pos_hub.rs`, `backend/src/services/audit.rs`, & seluruh route pemanggil**: menambahkan `outlet_id: Option<Uuid>` (`#[serde(skip_serializing)]`) pada `RealtimeEvent`, memfilter stream SSE per `user.outlet_id`, serta mengarahkan seluruh 14 titik publish ke `publish_for_outlet` / `notify_realtime_for_outlet`.

---

## Bagian B — Modul yang Sudah Diaudit & Terverifikasi Kuat

- **`backend/src/auth.rs`**: Hash password Argon2id, token sesi acak 32 byte yang di-hash SHA-256 sebelum disimpan, pengecekan `revoked_at`, `expires_at`, dan `is_active`.
- **`backend/src/rate_limit.rs`**: *Sliding window* per key dengan pemangkasan otomatis saat bucket melebihi 2048 entri.
- **`backend/src/services/pricing.rs`**: Kalkulasi `rust_decimal` dengan row-level lock `FOR UPDATE` pada order saat rekalkulasi total.
- **`backend/src/services/payments/midtrans.rs`**: Verifikasi signature SHA-512 *constant-time*, parsing `expiry_time` dengan fallback `+07:00`, dan status tak dikenal mengembalikan `None`.
- **`frontend/src/hooks/useRealtime.ts`**: Menggunakan *single-use SSE ticket* (`POST /events/ticket`), sehingga session token tidak pernah muncul di URL query string.
- **Scan pola berisiko**: Tidak ditemukan `dangerouslySetInnerHTML`, `innerHTML`, `eval(`, `document.write`, `window.open(`, SQL string interpolation, maupun `.unwrap()` di route handler.

---

## Bagian C — Tindak Lanjut Opsional & Pengujian Nyata Sebelum Go-Live

1. **Alasan cetak ulang struk (`backend/src/routes/receipts.rs`)**: `reprint_receipt` belum menerima field opsional `reason` dari body request sehingga `audit_logs.reason` masih `NULL` saat cetak ulang.
2. **Reversal poin untuk *partial refund* (`backend/src/routes/payments.rs` & `backend/src/services/loyalty.rs`)**: saat ini `reverse_points_for_order_tx` hanya dipanggil saat status refund mencapai `REFUNDED` penuh (bukan `PARTIALLY_REFUNDED`).
3. **Raw USB print di desktop Tauri (`frontend/src-tauri/src/main.rs`)**: saat ini baru mendukung deteksi printer USB/OS (`list_system_printers`); cetak ESC/POS otomatis penuh saat ini berjalan untuk printer **LAN**.
4. **CSP Tauri (`frontend/src-tauri/tauri.conf.json`)**: `connect-src` mengizinkan `http://127.0.0.1:*`, `http://localhost:*`, `http://192.168.*:*`, dan `https:*`. Disarankan menggunakan **`https://`** untuk akses dari luar/VPN (rentang HTTP `10.*` / `172.16–31.*` tidak diizinkan secara sengaja).
5. **Rapikan nama file `docs/revew.md`**: file berukuran 32 KB (berbeda isi dengan `docs/REVIEW.md`).
6. **Pengujian operasional nyata**:
   - Jalankan E2E Playwright pada frontend terbaru (`Setup Awal`, `Pengaturan Server`, modal CRUD).
   - Uji fisik printer thermal LAN/USB.
   - Uji webhook Midtrans live HTTPS & pairing/opt-out GOWA sebelum membuka `sandbox_mode = false`.
   - Uji *backup & restore* PostgreSQL terjadwal.
