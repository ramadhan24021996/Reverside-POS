# POS CAFE & RESTO — G4 WHATSAPP QR PAIRING + G5 QRIS PAYMENT

**Project:** POS Cafe & Resto ↔ GOWA v10.7.0  
**Working Directory:** `/home/rama/Documents/POS`  
**GOWA Source:** `/home/rama/Documents/GOWA/go-whatsapp-web-multidevice-main`

**Current baseline:**
- G1: PASS
- G2: PASS
- G3: PASS
- G4: BLOCKED — Operator Approval
- G5: BLOCKED
- G6: PARTIALLY VERIFIED
- G7: PASS (previous sandbox scope)
- G8: NOT APPROVED

**Operator's requested direction:**
1. WhatsApp pairing menggunakan QR Code.
2. Menambahkan atau memvalidasi metode pembayaran QRIS pada POS.
3. Melanjutkan pengujian G4 sampai G8.
4. Seluruh aktivitas tetap dalam sandbox.

---

# A. GLOBAL SAFETY REQUIREMENTS

1. Production tidak boleh disentuh.
2. Jangan mengirim pesan WhatsApp tanpa persetujuan eksplisit.
3. Jangan melakukan pairing sebelum nomor WhatsApp test dikonfirmasi.
4. Jangan menggunakan nomor pelanggan atau nomor operasional.
5. Pertahankan `sandbox_mode=true`.
6. Jangan mengubah whitelist secara otomatis.
7. Jangan menggunakan QRIS statis untuk mengklaim pembayaran berhasil.
8. Jangan membuat mock payment gateway untuk dinyatakan sebagai hasil production E2E.
9. Jangan mengarang API payment provider.
10. Jangan menampilkan credential, token, QR pairing, atau secret pada log.
11. Jangan menghapus data atau melakukan database reset.
12. Jangan menjalankan `docker compose down -v`, `docker system prune`, atau `--remove-orphans`.
13. Pertahankan seluruh perubahan pengguna.
14. Jangan mengubah business logic tanpa audit dan dokumentasi.
15. Semua pengujian harus menggunakan data sandbox yang dapat diidentifikasi.
16. Setiap tindakan live memerlukan checkpoint persetujuan operator.

---

# B. G4 — WHATSAPP QR CODE PAIRING

## B1. Read-Only Preflight

Audit kembali:

- GOWA API routes.
- Device registration.
- QR login endpoint.
- QR response format.
- Device status endpoint.
- Logout endpoint.
- Delete device endpoint.
- POS WhatsApp integration API.
- Device/JID validation.
- Webhook authentication.
- Webhook event processing.

Device target:

`pos-sandbox-1`

Outlet:

`00000000-0000-0000-0000-000000000001`

Persyaratan:

- Device belum terdaftar.
- Tidak ada pending outbox.
- Sandbox mode tetap aktif.
- Hanya satu nomor penerima yang disetujui.

Buat:

`G4_QR_PAIRING_PREFLIGHT.md`

## B2. QR Pairing Implementation Audit

Pastikan alur berikut didukung oleh source code aktual:

1. Register device.
2. Request QR login.
3. Retrieve QR securely.
4. Display QR kepada operator.
5. Operator scan menggunakan WhatsApp khusus test.
6. Verify device connection.
7. Retrieve normalized JID.
8. Bind JID ke outlet sandbox.
9. Verify webhook `device.paired`.
10. Verify webhook `device.connected`.

Jangan menampilkan QR dalam terminal log permanen.

Jika API mengembalikan QR sebagai URL, jangan menganggap URL tersebut otomatis aman untuk dibagikan.

Gunakan internal Docker network.

## B3. Operator Approval Checkpoint

STOP sebelum register/pairing.

Minta operator mengonfirmasi:

- Nomor WhatsApp khusus yang akan di-pairing.
- Nomor penerima test.
- Device ID.
- Outlet.
- Metode pairing QR.
- Persetujuan untuk pairing.

Nomor penerima saat ini:

`6281****333`

Jangan menganggap nomor tersebut otomatis disetujui.

## B4. Controlled Pairing

Hanya setelah persetujuan:

1. Register device.
2. Tampilkan QR secara aman.
3. Tunggu operator melakukan scan.
4. Verifikasi status connected.
5. Validasi JID.
6. Bind JID ke outlet sandbox.
7. Pertahankan `sandbox_mode=true`.

Jika QR expired, identitas tidak cocok, atau pairing gagal, hentikan proses.

Jangan melakukan pairing ulang tanpa persetujuan.

## B5. One-Message Test

Minta persetujuan pengiriman secara terpisah.

Setelah disetujui:

- Kirim tepat satu pesan.
- Verifikasi provider message ID.
- Verifikasi outbox.
- Verifikasi webhook ACK asli.
- Verifikasi inbox.
- Verifikasi notification log.
- Pastikan tidak ada duplikasi.

Jika status pengiriman ambigu, jangan mengirim ulang secara otomatis.

## B6. G4 Acceptance Criteria

G4 PASS jika:

- QR pairing berhasil.
- Device identity valid.
- JID terikat ke outlet yang benar.
- Sandbox mode tetap aktif.
- Satu pesan uji berhasil.
- Message ID asli tercatat.
- Webhook ACK asli diterima.
- Tidak ada duplikasi.
- Reconnect berhasil.

Buat:

`G4_WHATSAPP_QR_E2E_REPORT.md`

---

# C. G5 — QRIS PAYMENT INTEGRATION

## C1. QRIS Architecture Audit

Sebelum coding, audit seluruh implementasi payment POS.

Periksa:

- Payment routes.
- Payment services.
- Payment database schema.
- Order lifecycle.
- Payment status transitions.
- Receipt generation.
- Existing payment methods.
- Existing gateway integrations.
- Webhook handlers.
- Idempotency mechanism.
- Audit logs.
- Frontend payment interface.

Cari apakah QRIS sudah tersedia sebagian atau seluruhnya.

Jangan membuat integrasi kedua jika integrasi QRIS yang valid sudah tersedia.

Buat:

`G5_QRIS_ARCHITECTURE_AUDIT.md`

## C2. Payment Provider Verification

Identifikasi payment provider yang memang digunakan atau direncanakan.

Jangan mengarang provider, API endpoint, credential, atau webhook format.

Periksa apakah provider menyediakan:

- Sandbox environment.
- Dynamic QRIS generation.
- Transaction reference.
- Payment expiration.
- Payment status inquiry.
- Signed webhook.
- Idempotency.
- Refund/status reconciliation.

Jika provider belum ditentukan:

STOP dan laporkan kebutuhan provider.

Jangan mengklaim QRIS live integration PASS.

## C3. QRIS Payment Flow

Target arsitektur:

`POS Order`
→ `Create Payment`
→ `Payment Provider`
→ `Dynamic QRIS`
→ `Customer Scan`
→ `Payment Provider Confirmation`
→ `Verified Webhook`
→ `POS Payment Status`
→ `Receipt Issued`

Persyaratan:

1. Setiap QRIS transaction memiliki reference unik.
2. QRIS harus terkait dengan order yang benar.
3. Amount harus sesuai dengan total order.
4. QR memiliki masa berlaku.
5. Expired QR tidak boleh dianggap berhasil.
6. Frontend tidak boleh menentukan status pembayaran sendiri.
7. Pembayaran hanya sukses setelah konfirmasi terpercaya.
8. Webhook harus diverifikasi.
9. Duplicate webhook harus idempotent.
10. Payment tidak boleh berubah mundur dari SUCCESS menjadi PENDING.
11. Receipt hanya diterbitkan setelah payment benar-benar terverifikasi.
12. Semua perubahan status tercatat dalam audit log.

## C4. Frontend QRIS

Audit UI POS dan pertahankan desain serta menu yang sudah ada.

Jika implementasi diperlukan, tambahkan alur:

- Pilih metode QRIS.
- Tampilkan dynamic QR.
- Tampilkan nominal pembayaran.
- Tampilkan order reference.
- Tampilkan countdown masa berlaku.
- Tampilkan status menunggu pembayaran.
- Tampilkan status pembayaran berhasil.
- Tampilkan status expired.
- Tampilkan status gagal.
- Sediakan pemeriksaan ulang status pembayaran.

Jangan menampilkan status sukses berdasarkan timer atau hasil manipulasi frontend.

Jangan mengekspos internal provider credentials.

## C5. QRIS Sandbox E2E

Hanya gunakan sandbox resmi provider.

Uji:

1. Create QRIS transaction.
2. Verify generated QR.
3. Verify amount.
4. Verify order reference.
5. Simulate provider-approved test payment hanya melalui fasilitas sandbox resmi.
6. Verify signed webhook.
7. Verify payment SUCCESS.
8. Verify receipt issuance.
9. Verify duplicate webhook protection.
10. Verify expired transaction.
11. Verify failed transaction.
12. Verify payment status reconciliation.

Jangan menggunakan uang asli.

Jangan membuat bukti pembayaran palsu.

Jika provider tidak menyediakan sandbox, tandai pengujian provider sebagai BLOCKED.

## C6. G5 POS Transaction E2E

Setelah G4 PASS dan QRIS sandbox terverifikasi:

Jalankan satu transaksi sandbox:

`ORDER_CREATED`
→ `ORDER_READY`
→ `PAYMENT_SUCCESS`
→ `RECEIPT_ISSUED`

Verifikasi:

- Order ID.
- Outlet ID.
- Item.
- Quantity.
- Subtotal.
- Tax.
- Discount.
- Total.
- Payment reference.
- QRIS amount.
- Payment provider status.
- Inventory movement.
- Receipt.
- Notification outbox.
- WhatsApp delivery.

Pastikan jumlah pembayaran sama dengan total order.

## C7. GOWA Outage Test

Dengan persetujuan operator:

1. Hentikan sementara GOWA sandbox.
2. Jalankan satu transaksi QRIS sandbox.
3. Verifikasi payment tetap dapat diproses sesuai desain POS.
4. Pastikan WhatsApp notification masuk outbox.
5. Nyalakan kembali GOWA.
6. Verifikasi outbox diproses.
7. Pastikan tidak ada duplikasi.

Jangan menghentikan PostgreSQL atau POS backend.

## C8. G5 Acceptance Criteria

G5 PASS jika:

- QRIS dynamic generation berhasil melalui provider sandbox.
- Amount benar.
- Payment reference benar.
- Signed webhook valid.
- Payment SUCCESS hanya berasal dari konfirmasi terpercaya.
- Receipt diterbitkan dengan benar.
- Inventory konsisten.
- Duplicate webhook ditangani.
- Expired/failed transaction ditangani.
- WhatsApp notification berhasil.
- Tidak ada duplikasi.

Buat:

`G5_QRIS_POS_TRANSACTION_E2E_REPORT.md`

---

# D. G6 — RECOVERY READINESS

Audit dan uji:

1. Backend graceful shutdown.
2. Backend restart.
3. GOWA restart.
4. GOWA unavailable.
5. Pending outbox recovery.
6. Duplicate webhook recovery.
7. QRIS pending transaction recovery.
8. Expired QRIS transaction.
9. Payment status reconciliation.
10. Database backup restoration rehearsal pada database terisolasi.

Jangan melakukan restore ke database aktif.

Buat:

`G6_RECOVERY_READINESS_REPORT.md`

---

# E. G7 — FINAL SECURITY REVIEW

Lakukan audit:

- Authentication.
- RBAC.
- Webhook HMAC.
- Payment webhook signature.
- Replay protection.
- Idempotency.
- QRIS amount tampering.
- Payment reference tampering.
- Duplicate payment.
- Cross-outlet access.
- Device identity.
- Recipient whitelist.
- Sandbox isolation.
- Container hardening.
- Database network exposure.
- Secret leakage.
- Audit trail.

Uji akses unauthorized, signature invalid, duplicate webhook, amount mismatch, expired QR, dan invalid payment state.

Jangan melakukan pengujian destruktif.

Buat:

`G7_FINAL_SECURITY_REVIEW.md`

---

# F. G8 — PRODUCTION READINESS

Evaluasi:

- G1 Code Readiness.
- G2 Infrastructure Readiness.
- G3 Sandbox Deployment.
- G4 WhatsApp QR Pairing & Live E2E.
- G5 QRIS POS E2E.
- G6 Recovery.
- G7 Security.

Buat risk register:

- Critical.
- High.
- Medium.
- Low.

Buat rollback plan dan operational checklist.

Status akhir hanya boleh:

- READY FOR OPERATOR REVIEW
- NOT READY
- BLOCKED

Jangan deploy production.

Jangan mengubah `sandbox_mode`.

Jangan mengaktifkan nomor operasional.

Buat:

`G8_PRODUCTION_READINESS_ASSESSMENT.md`

---

# G. DOCUMENTATION

Simpan seluruh laporan di:

`07_DOCUMENTATION/GOWA_PHASE2/`

Dokumen:

1. G4_QR_PAIRING_PREFLIGHT.md
2. G4_WHATSAPP_QR_E2E_REPORT.md
3. G5_QRIS_ARCHITECTURE_AUDIT.md
4. G5_QRIS_POS_TRANSACTION_E2E_REPORT.md
5. G6_RECOVERY_READINESS_REPORT.md
6. G7_FINAL_SECURITY_REVIEW.md
7. G8_PRODUCTION_READINESS_ASSESSMENT.md
8. GOWA_QRIS_FINAL_RELEASE_SUMMARY.md

---

# H. EXECUTION ORDER

PHASE 1:
Read-only audit G4 dan G5.

PHASE 2:
Minta persetujuan pairing WhatsApp QR.

PHASE 3:
Pairing WhatsApp sandbox.

PHASE 4:
Minta persetujuan pengiriman satu pesan.

PHASE 5:
Jalankan G4 E2E.

PHASE 6:
Audit QRIS provider dan implementasi.

PHASE 7:
Minta persetujuan transaksi sandbox.

PHASE 8:
Jalankan G5 QRIS E2E.

PHASE 9:
Jalankan G6 recovery.

PHASE 10:
Jalankan G7 security review.

PHASE 11:
Buat G8 production readiness assessment.

---

# FIRST ACTION

Mulai dengan:

1. Audit G4 QR pairing API.
2. Audit G5 QRIS payment architecture.
3. Identifikasi payment provider yang sudah digunakan.
4. Identifikasi fitur QRIS yang sudah ada.
5. Buat laporan audit.
6. Jangan melakukan pairing.
7. Jangan mengirim pesan.
8. Jangan membuat transaksi.
9. Jangan mengubah database.
10. Jangan restart container.

STOP setelah laporan audit selesai.

Tunggu instruksi operator.

**PRINCIPLES: EVIDENCE FIRST — NEVER GUESS — FAIL CLOSED — PAYMENT INTEGRITY — NO DUPLICATE — HUMAN APPROVAL — ROLLBACK FIRST.**