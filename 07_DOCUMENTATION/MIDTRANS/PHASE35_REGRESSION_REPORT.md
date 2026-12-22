# PHASE 3.5 — PAYMENT REGRESSION REPORT

**Lingkup:** Pengujian lokal sandbox tanpa transaksi Midtrans live, tanpa pairing/pesan WhatsApp.  
**Target Uji:**
1. Negative probes langsung ke live sandbox (`http://127.0.0.1:8080`).
2. Regression suite terisolasi menggunakan `pos-backend:phase3-test` terhadap database salinan dari backup `/home/rama/backups/pos-phase3-deployment/20261220_184920/pos_pre_phase35.dump` (migration v6 otomatis diterapkan saat startup).

---

## 1. Hasil Pengujian Live Sandbox (Read-Only Negative Probes)

| Skenario | Endpoint | Hasil | Status |
|---|---|---|---|
| Invalid Midtrans webhook signature | `POST /api/v1/webhooks/midtrans` | HTTP `401` (`Signature key Midtrans tidak valid`) | **PASS** |
| Unauthenticated payment inquiry | `GET /api/v1/payments/00000000-0000-0000-0000-000000000000` | HTTP `401` | **PASS** |
| Unauthenticated QRIS initiate | `POST /api/v1/payments/qris` | HTTP `401` | **PASS** |

---

## 2. Hasil Regression Suite Terisolasi (Cloned Backup DB + `pos-backend:phase3-test`)

| Skenario | Bukti Observasi | Status |
|---|---|---|
| **CASH payment** | `POST /api/v1/payments/cash` → `status=SUCCEEDED` | **PASS** |
| **CASH idempotency** | Replay dengan header `Idempotency-Key: p35-cash-idem-1` → `payment_id` identik (`idempotent_replay=true`) | **PASS** |
| **Existing sandbox QRIS initiate** | `POST /api/v1/payments/qris` → `status=PENDING`, `provider=SANDBOX_ADAPTER` | **PASS** |
| **QRIS idempotency** | Replay dengan header `Idempotency-Key: p35-qris-idem-1` → `payment_id` identik (`idempotent_replay=true`) | **PASS** |
| **Payment status inquiry** | `GET /api/v1/payments/{id}` & `POST /api/v1/payments/{id}/check` pada outlet pemilik → HTTP `200` | **PASS** |
| **Outlet isolation** | `GET /payments/{id}`, `POST /payments/{id}/check`, `POST /payments/{id}/expire` oleh user outlet berbeda → HTTP `404` (`cross_get=404`, `cross_check=404`, `cross_expire=404`) | **PASS** |
| **Sandbox settlement replay** | `POST /payments/{id}/sandbox-simulate` (`SUCCEEDED`) dipanggil 2x → HTTP `200`, `qris_final_status=SUCCEEDED` | **PASS** |
| **Receipt uniqueness** | `receipts_for_cash=1`, `receipts_for_qris=1` | **PASS** |
| **Notification outbox uniqueness** | Constraint `notification_outbox_event_id_key` (`UNIQUE (event_id)`) aktif pada skema. Pada test terisolasi dengan slot GOWA tidak aktif (`device_jid=NULL`), 0 row baru ditambahkan; keunikan `event_id` tetap dijaga oleh constraint DB | **PASS** |
| **Invalid webhook signature** | `POST /api/v1/webhooks/midtrans` dengan `signature_key="bad"` → HTTP `401` | **PASS** |
| **Duplicate webhook deduplication** | Insert duplikat `(provider='midtrans', provider_event_ref='evt-dup-1')` dengan `ON CONFLICT DO NOTHING` → `dup_webhook_row_count=1` | **PASS** |

> **Catatan:** Pengujian ini memvalidasi regresi lokal dengan `PAYMENT_PROVIDER=sandbox`. Integrasi live ke API Midtrans Sandbox resmi **belum** diklaim berhasil karena transaksi Midtrans resmi belum dijalankan (menunggu persetujuan Phase 4).
