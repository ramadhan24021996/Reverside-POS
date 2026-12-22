# DEV PHASE 2 — REGRESSION REPORT

| Area | Bukti | Status |
|---|---|---|
| Phase 1–3.5 (GOWA & Midtrans code/config) | `41/41` Rust unit test lulus, termasuk fail-closed production, `device_id` fallback, receipt monotonicity, Midtrans SHA-512 | **PASS** |
| Migration `0006` (`midtrans qris`) & `0007` (`online order type`) | Keduanya diterapkan bersih dari DB kosong (`MIGRATIONS_OK=7\|MAX=7`) dan kompatibel dengan data lama | **PASS** |
| Order flow lama (`TAKEAWAY`) + baru (`ONLINE`) | `TAKEAWAY_ORDER=PASS`, `ONLINE_ORDER=PASS` (`ONLINE\|GOFOOD\|GF-DEV-001`) | **PASS** |
| Pembayaran lama (`CASH`) + `SANDBOX_ADAPTER` QRIS | `CASH_PAY=SUCCEEDED` (`REPLAY=True`), `QRIS_SIM=200` (`FINAL=SUCCEEDED`, `RECEIPTS=1`) | **PASS** |
| Failure isolation saat GOWA nonaktif | `GOWA_BASE_URL=http://127.0.0.1:1`, transaksi `CASH` & `QRIS` tetap `SUCCEEDED` | **PASS** |
| Frontend UI baru (Light/Night, sidebar toggle, exaggeration, dynamic outlet, UpdateBanner) | `tsc --noEmit && npm run build` lulus (`1604` modul, `2.08s`) | **PASS** |
| Integritas sandbox aktif `pos_cafe_resto` | `LIVE_ORDERS=8\|PAYMENTS=7\|RECEIPTS=6` (tidak berubah) | **PASS** |

**Status Regression:** **`PASS`**
