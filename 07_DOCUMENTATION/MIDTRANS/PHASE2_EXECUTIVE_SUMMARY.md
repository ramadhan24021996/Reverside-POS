# PHASE 2 — Midtrans QRIS Executive Summary

**Project:** POS Cafe & Resto  
**Tanggal:** 2026-12-20  
**Status:** **PHASE 2 DESIGN COMPLETE — STOP BEFORE PHASE 3**  
**Keadaan Lingkungan:** Source code, database aktif, dan seluruh container (`pos-backend`, `pos-postgres`, `pos-frontend`, `pos-gowa-sandbox`) **tidak berubah**.

---

## 1. Daftar Dokumen yang Dibuat (`07_DOCUMENTATION/MIDTRANS/`)

1. [MIDTRANS_ARCHITECTURE_AUDIT.md](file:///home/rama/Documents/POS/07_DOCUMENTATION/MIDTRANS/MIDTRANS_ARCHITECTURE_AUDIT.md) *(Phase 1)*
2. [PHASE2_IMPLEMENTATION_DESIGN.md](file:///home/rama/Documents/POS/07_DOCUMENTATION/MIDTRANS/PHASE2_IMPLEMENTATION_DESIGN.md)
3. [PHASE2_DATABASE_MIGRATION_PLAN.md](file:///home/rama/Documents/POS/07_DOCUMENTATION/MIDTRANS/PHASE2_DATABASE_MIGRATION_PLAN.md)
4. [PHASE2_API_CONTRACT.md](file:///home/rama/Documents/POS/07_DOCUMENTATION/MIDTRANS/PHASE2_API_CONTRACT.md)
5. [PHASE2_SECURITY_DESIGN.md](file:///home/rama/Documents/POS/07_DOCUMENTATION/MIDTRANS/PHASE2_SECURITY_DESIGN.md)
6. [PHASE2_PAYMENT_STATE_MACHINE.md](file:///home/rama/Documents/POS/07_DOCUMENTATION/MIDTRANS/PHASE2_PAYMENT_STATE_MACHINE.md)
7. [PHASE2_FRONTEND_UX_SPEC.md](file:///home/rama/Documents/POS/07_DOCUMENTATION/MIDTRANS/PHASE2_FRONTEND_UX_SPEC.md)
8. [PHASE2_TEST_PLAN.md](file:///home/rama/Documents/POS/07_DOCUMENTATION/MIDTRANS/PHASE2_TEST_PLAN.md)
9. [PHASE2_ROLLBACK_PLAN.md](file:///home/rama/Documents/POS/07_DOCUMENTATION/MIDTRANS/PHASE2_ROLLBACK_PLAN.md)
10. [PHASE2_RISK_REGISTER.md](file:///home/rama/Documents/POS/07_DOCUMENTATION/MIDTRANS/PHASE2_RISK_REGISTER.md)
11. [PHASE2_EXECUTIVE_SUMMARY.md](file:///home/rama/Documents/POS/07_DOCUMENTATION/MIDTRANS/PHASE2_EXECUTIVE_SUMMARY.md) *(dokumen ini)*

---

## 2. Matriks Kesiapan Validasi Akhir (§14)

- **Resolved by design:** Provider abstraction (`PaymentProvider`, `SandboxAdapter`, `MidtransProvider`), migrasi additive `0006`, verifikasi `SHA512` resmi Midtrans, validasi `gross_amount`, `Idempotency-Key` pada pembuatan QRIS, filter `outlet_id` pada semua endpoint payment, state machine anti-regresi, dan UI QR + countdown.
- **Pending verification:** Implementasi kode Rust/TS, eksekusi unit/integration tests, dan build/deploy sandbox pada Phase 3–4.
- **Blocked by credentials:** Pengujian live `POST /v2/charge` & Midtrans Sandbox Simulator menunggu **Midtrans Sandbox Server Key** (dan Client Key jika diperlukan) dari operator.
- **Requires operator approval:**
  1. Persetujuan memulai **PHASE 3 (Sandbox Implementation)**.
  2. Konfirmasi ketersediaan **Midtrans Sandbox Server Key** & strategi webhook callback lokal (inquiry `POST /payments/:id/check` vs tunnel HTTPS terkontrol).
  3. Keputusan apakah **G4 WhatsApp QR Pairing** dijalankan sebelum atau paralel setelah implementasi Midtrans Sandbox.
- **Risks requiring review:** `MR-06` (jangkauan webhook Midtrans Sandbox ke host lokal) dan kebijakan rekonsiliasi manual untuk `late settlement` setelah `EXPIRED` (`MR-05`).

---

## 3. Rekomendasi Urutan PHASE 3 (Setelah Disetujui)

1. Backup biner `pos-backend` & `pg_dump` pre-Phase-3.
2. Tambah migrasi additive `0006_midtrans_qris.sql`.
3. Implementasi `Config` Midtrans fail-closed (`config.rs`) + `PaymentProvider` (`SandboxAdapter` & `MidtransProvider`).
4. Perbaiki `outlet_id` scope & `idempotency_key` di `payments.rs` + tambah `/payments/qris`, `/payments/:id`, `/payments/:id/check`, `/payments/:id/expire`, dan `/webhooks/midtrans`.
5. Update UI QRIS di `POSPage.tsx` (QR visual + countdown + tombol cek status/batalkan).
6. Jalankan Rust unit & isolated integration tests, lalu uji Midtrans Sandbox (dengan credential Sandbox dari operator) sebelum berlanjut ke `G5`–`G8`.
