# PHASE 3.5 — DATABASE VALIDATION REPORT

**Target Database:** `pos_cafe_resto` (di dalam `pos-postgres`)  
**Migration Diterapkan:** `0006_midtrans_qris.sql` (`version = 6`, `description = midtrans qris`)  
**Backup Pre-Deployment:** `/home/rama/backups/pos-phase3-deployment/20261220_184920/pos_pre_phase35.dump`

---

## 1. Verifikasi Backup (TASK B)

| Item | Status | Bukti |
|---|---|---|
| Direktori & Permission | **PASS** | `/home/rama/backups/pos-phase3-deployment/20261220_184920` (`drwx------` / `700`) |
| Dump Custom-Format | **PASS** | `pos_pre_phase35.dump` (`169K`, `-rw-------`) |
| SHA-256 Dump | **PASS** | `8d81ba29cf546c4e1bb8092589861e5cf01f0c59c8b6f709eb03c24a1ce2ba19` |
| `pg_restore -l` | **PASS** | `334` TOC entries terbaca tanpa error |
| Snapshot Konfigurasi & Source | **PASS** | `image_references.txt`, `env_var_names_only.txt` (nama variabel saja), `migration_version.txt`, `docker-compose.yml`, `docker-compose.gowa.sandbox.yml`, dan source berubah tersimpan |

---

## 2. Preflight & Post-Migration Comparison (TASK C & E)

| Tabel / Metrik | Sebelum Migration (v5) | Sesudah Migration (v6) | Status |
|---|---|---|---|
| `max_migration` (`_sqlx_migrations`) | `5` | `6` (`6\|midtrans qris\|t`) | **PASS** |
| `orders` row count | `7` | `7` | **PASS (Unchanged)** |
| `payments` row count | `6` | `6` | **PASS (Unchanged)** |
| `payments` total `sum(amount)` | `336830.00` | `336830.00` | **PASS (Unchanged)** |
| `receipts` row count | `5` | `5` | **PASS (Unchanged)** |
| `notification_outbox` row count | `5` | `5` | **PASS (Unchanged)** |
| `payment_webhook_events` | `MISSING` | `0` (tabel dibuat) | **PASS** |
| `payment_reconciliation_logs` | `MISSING` | `0` (tabel dibuat) | **PASS** |

---

## 3. Verifikasi Skema & Constraint `0006_midtrans_qris.sql`

- **Non-destruktif:** Tidak ada `DROP TABLE`, `DELETE`, atau `UPDATE` terhadap baris lama pada `orders`, `payments`, `receipts`, atau `notification_outbox`.
- **`payments_status_check`:** Diperluas secara aditif dengan menambahkan `'EXPIRED'` bersama 8 status lama (`INITIATED`, `PENDING`, `SUCCEEDED`, `FAILED`, `CANCELLED`, `REFUND_PENDING`, `PARTIALLY_REFUNDED`, `REFUNDED`). Seluruh 6 baris lama (`FAILED=1`, `PARTIALLY_REFUNDED=2`, `SUCCEEDED=3`) tetap valid.
- **Unique Index `idx_payments_provider_order_id`:** Bersifat partial (`WHERE provider_order_id IS NOT NULL AND provider_order_id <> ''`), tidak berbenturan dengan data lama.
- **Foreign Keys:** `payment_webhook_events` dan `payment_reconciliation_logs` terhubung ke `payments(id)` dan `outlets(id)`.
