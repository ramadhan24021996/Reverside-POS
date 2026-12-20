# Risk Register & Product Owner Decisions

## 1. Keputusan Product Owner (Bagian 19 PRD — Disetujui 2026-12-20)
| # | Keputusan | Nilai Awal (Configurable di `outlet_settings`) |
|---|---|---|
| 1 | Cakupan outlet | Single-outlet awal (`outlet-main`), skema siap multi-outlet (`outlet_id`) |
| 2 | Timezone & business-day | `Asia/Jakarta` (WIB), cutoff `00:00` |
| 3 | Pajak & service charge | PPN `11%` + Service `5%` default (configurable, termasuk 0%) |
| 4 | Pembayaran elektronik | QRIS/Debit/Kredit sebagai **Sandbox Provider Boundary** (HMAC-verified webhook), non-live sampai kontrak provider dipilih |
| 5 | Alur bayar | Dine-in default bayar sesudah makan; Takeaway bisa bayar di depan/sesudah (keduanya independen dari status persiapan) |
| 6 | Trigger potong stok resep | `PAYMENT_SUCCEEDED` (configurable ke `ORDER_SUBMITTED`) |
| 7 | Kebijakan stok negatif | `WARN` (beri peringatan tanpa memblokir penjualan; configurable ke `BLOCK`) |
| 8 | Poin loyalty default | 1 poin per Rp10.000 nett; nilai tukar Rp100/poin (configurable) |
| 9 | Stack | Rust + Axum + SQLx + PostgreSQL + React/TS/Vite + Tailwind (Atomic Design) via Docker Compose |

## 2. Risk Register
| Risiko | Dampak | Mitigasi |
|---|---|---|
| Submit order / callback pembayaran ganda | Keuangan & stok ganda | `Idempotency-Key`, unique constraints di `payments`, `inventory_movements`, `points_ledger` |
| Webhook pembayaran palsu | Status paid palsu | Verifikasi HMAC-SHA256 `X-Signature` dengan `PAYMENT_WEBHOOK_SECRET` |
| Integrasi provider live belum terhubung | Tidak boleh dianggap produksi | Ditandai jelas `SANDBOX` di UI, response API, dan README |
| Perubahan harga/resep mengubah histori | Laporan tidak akurat | Snapshot harga/label/pajak di `order_items`, `receipts`, dan `recipe_versions` |
| Stok negatif tanpa pengawasan | Selisih inventori | Warning eksplisit + alert stok rendah + modul Stock Opname & alasan wajib |
| Kebocoran akses lintas peran | Fraud refund/void/diskon | RBAC backend di setiap endpoint + audit log immutable |
| Secret default di dev | Risiko bila dipakai di prod | Mitigasi: `Config::validate()` **fail-closed** pada `APP_ENV=production` + `ENABLE_DEV_SEED=false` (`VERIFIED`) |
| Brute force login / admin | Pengambilalihan akun | Mitigasi: sliding-window `RateLimiter` HTTP `429` + audit `auth.rate_limited` (`VERIFIED`) |
| Kebocoran token SSE di URL | Session hijacking via log | Mitigasi: `HttpOnly; SameSite=Lax` cookie + one-time SHA-256 SSE ticket, legacy `?token=` ditolak (`VERIFIED`) |
| Outbox premature `PUBLISHED` | Kehilangan event integrasi | Mitigasi: migrasi `0003_outbox_reliability.sql` + worker dispatcher `PENDING -> PUBLISHED` (`VERIFIED`) |
| In-memory limiter/ticket | Tidak berbagi state antar replica | Risiko residual bila multi-instance; pindahkan ke Redis saat horizontal scaling |
