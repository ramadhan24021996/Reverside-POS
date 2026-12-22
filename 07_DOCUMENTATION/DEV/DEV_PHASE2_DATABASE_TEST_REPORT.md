# DEV PHASE 2 — DATABASE TEST REPORT

**Target Database Uji:** `pos_dev_test` (container sementara `pos-dev-p2-pg`, `postgres:16-alpine`).  
**Verifikasi Isolasi `pos_cafe_resto`:** `LIVE_ORDERS=8|PAYMENTS=7|RECEIPTS=6` (tidak berubah sebelum/sesudah uji).

| Pengujian | Bukti Observasi | Status |
|---|---|---|
| Migrasi bersih dari DB kosong (`0001`–`0007`) | `MIGRATIONS_OK=7\|MAX=7` | **PASS** |
| Inventaris skema `public` | `TABLES=56`, `FKS=106`, `UNIQUES=32`, `INDEXES=117` | **PASS** |
| CHECK constraint `orders_order_type_check` | Insert `order_type='INVALID_TYPE'` ditolak PostgreSQL | **PASS** |
| Transaction rollback | `BEGIN; INSERT ... TX_ROLLBACK_TEST; ROLLBACK;` → row count `0` | **PASS** |
| Relasi order–payment–receipt (CASH) | `CASH_PAY=SUCCEEDED`, `CASH_RECEIPT_COUNT=1` | **PASS** |
| Relasi order–payment–receipt (QRIS) | `QRIS_INIT=PENDING` → `QRIS_SIM=200` → `FINAL=SUCCEEDED`, `RECEIPTS=1` | **PASS** |
| Data `ONLINE` order persisted | `ONLINE\|GOFOOD\|GF-DEV-001` | **PASS** |
| Duplicate `Idempotency-Key` handling | Replay `dev-p2-cash-1` → `payment_id` sama, `idempotent_replay=True` | **PASS** |

**Status Database:** **`PASS`**
