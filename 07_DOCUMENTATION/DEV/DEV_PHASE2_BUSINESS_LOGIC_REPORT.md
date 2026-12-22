# DEV PHASE 2 — BUSINESS LOGIC REPORT

Semua pengujian dijalankan pada database terisolasi `pos_dev_test` (`GOWA_BASE_URL=http://127.0.0.1:1`, `PAYMENT_PROVIDER=sandbox`, `PAYMENT_ENV=sandbox`).

| Test ID | Objective | Preconditions | Procedure | Expected Result | Actual Result | Status |
|---|---|---|---|---|---|---|
| `DEV-BL-01` | Katalog produk & kategori terseed | `pos_dev_test` + seed | Cek `products` & `categories` | Data katalog tersedia | `PROD_COUNT=10`, `CAT_COUNT=4` | **PASS** |
| `DEV-BL-02` | Buka shift kasir | Owner login | `POST /shifts/open` (`opening_float=100000`) | HTTP `200` | `OPEN_SHIFT_HTTP=200` | **PASS** |
| `DEV-BL-03` | `DINE_IN` wajib meja | Owner login | `POST /orders` `DINE_IN` tanpa `table_id` | HTTP `400` | `DINE_IN_NO_TABLE=400` | **PASS** |
| `DEV-BL-04` | `TAKEAWAY` tanpa meja | Owner login | `POST /orders` `TAKEAWAY` | Berhasil + ID order | `TAKEAWAY_ORDER=PASS` | **PASS** |
| `DEV-BL-05` | `ONLINE` + channel & referensi | Owner login | `POST /orders` `ONLINE`, `GOFOOD`, `GF-DEV-001` | Tersimpan akurat | `ONLINE\|GOFOOD\|GF-DEV-001` | **PASS** |
| `DEV-BL-06` | Tolak `order_channel` invalid | Owner login | `POST /orders` `ONLINE`, `INVALID` | HTTP `400` | `ONLINE_BAD_CHANNEL=400` | **PASS** |
| `DEV-BL-07` | Pembayaran `CASH` & failure isolation (GOWA mati) | Order `TAKEAWAY` | `POST /payments/cash` | `SUCCEEDED`, 1 receipt | `CASH_PAY=SUCCEEDED`, `CASH_RECEIPT_COUNT=1` | **PASS** |
| `DEV-BL-08` | Idempotency `CASH` | `Idempotency-Key: dev-p2-cash-1` | Kirim ulang request `CASH` identik | `payment_id` sama, `idempotent_replay=True` | `REPLAY=<same_id>\|True` | **PASS** |
| `DEV-BL-09` | QRIS sandbox lifecycle | Order `ONLINE` | `POST /payments/qris` → `/sandbox-simulate` | `PENDING` → `SUCCEEDED`, 1 receipt | `QRIS_INIT=PENDING`, `QRIS_SIM=200`, `FINAL=SUCCEEDED`, `RECEIPTS=1` | **PASS** |
| `DEV-BL-10` | Perhitungan harga, pajak, service, loyalty, state machine | Unit test Rust | `cargo test --lib --locked` | `7/7` domain test PASS | `7/7 ok` | **PASS** |

**Status Business Logic:** **`PASS`**
