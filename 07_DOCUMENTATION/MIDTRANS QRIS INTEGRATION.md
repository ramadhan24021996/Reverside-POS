# MIDTRANS QRIS INTEGRATION
## POS CAFE & RESTO — SANDBOX TO PRODUCTION

| Informasi | Detail |
|---|---|
| Project | POS Cafe & Resto |
| Payment Provider | Midtrans |
| Payment Method | QRIS Dynamic |
| Backend | Rust |
| Database | PostgreSQL |
| Frontend | Existing POS Frontend |
| WhatsApp Integration | GOWA v10.7.0 |
| Initial Environment | SANDBOX |
| Target Environment | PRODUCTION |
| Implementation Agent | Antigravity |
| Document Version | 1.0.0 |
| Status | TECHNICAL SPECIFICATION |

---

# 1. PROJECT OBJECTIVE

Mengintegrasikan Midtrans sebagai payment provider pada aplikasi POS Cafe & Resto.

Implementasi harus mendukung dua environment:

1. Midtrans Sandbox.
2. Midtrans Production.

Sistem harus dirancang agar perpindahan dari Sandbox ke Production dapat dilakukan melalui konfigurasi environment, tanpa perlu membangun ulang business logic pembayaran.

Prioritas utama:

- Integritas transaksi.
- Keamanan pembayaran.
- Validasi webhook.
- Idempotency.
- Pencegahan pembayaran ganda.
- Rekonsiliasi transaksi.
- Dukungan multi-outlet.
- Integrasi dengan POS Order.
- Integrasi dengan Receipt.
- Integrasi dengan GOWA WhatsApp.
- Recovery ketika provider tidak tersedia.

**Prinsip utama: Payment SUCCESS hanya boleh ditentukan berdasarkan konfirmasi pembayaran yang valid dari Midtrans, bukan berdasarkan frontend.**

---

# 2. DEVELOPMENT PRINCIPLES

Antigravity WAJIB mengikuti prinsip berikut:

1. Evidence First.
2. Never Guess.
3. Fail Closed.
4. Payment Integrity First.
5. No Duplicate Payment.
6. No Duplicate Receipt.
7. Idempotency Everywhere.
8. Rollback First.
9. Preserve Existing Business Logic.
10. Production Requires Explicit Approval.

Larangan:

- Jangan menggunakan mock payment untuk mengklaim integrasi Midtrans berhasil.
- Jangan membuat QRIS statis dan menganggapnya sebagai Dynamic QRIS.
- Jangan membuat pembayaran berhasil hanya melalui tombol frontend.
- Jangan mengarang API Midtrans.
- Jangan mengarang webhook response.
- Jangan menampilkan Server Key di frontend.
- Jangan menyimpan credential dalam source code.
- Jangan mengubah database secara destruktif.
- Jangan menghapus fitur pembayaran yang sudah ada.
- Jangan mengubah Docker service names.
- Jangan melakukan deployment Production tanpa persetujuan operator.

---

# 3. CURRENT PROJECT ENVIRONMENT

Working Directory:

`/home/rama/Documents/POS`

GOWA Source:

`/home/rama/Documents/GOWA/go-whatsapp-web-multidevice-main`

Existing POS services:

- pos-backend
- pos-frontend
- pos-postgres
- pos-gowa-sandbox

Existing Docker networks:

- pos_gowa_internal
- pos_pos_internal
- pos_pos_edge
- pos_gowa_egress

Existing database:

PostgreSQL.

Existing WhatsApp integration:

GOWA v10.7.0.

Existing POS release status:

- G1 Code Readiness: PASS
- G2 Infrastructure Readiness: PASS
- G3 Sandbox Deployment: PASS
- G4 WhatsApp Live E2E: Pending
- G5 POS Transaction E2E: Pending
- G6 Recovery: Partially Verified
- G7 Security: Previous Sandbox Review PASS
- G8 Production: NOT APPROVED

Antigravity harus memeriksa kondisi aktual sebelum implementasi.

Informasi di dokumen ini bukan pengganti audit source code.

---

# 4. MIDTRANS ARCHITECTURE

## 4.1 High-Level Architecture

```text
                 POS FRONTEND
                      |
                      v
                 POS BACKEND
                    (Rust)
                      |
                      v
                PAYMENT SERVICE
                      |
                      v
                PAYMENT PROVIDER
                      |
                      v
                   MIDTRANS
                      |
                 DYNAMIC QRIS
                      |
                      v
                 CUSTOMER APP
                      |
                 CUSTOMER SCAN
                      |
                      v
               PAYMENT CONFIRMATION
                      |
                      v
               MIDTRANS WEBHOOK
                      |
                      v
              WEBHOOK VERIFICATION
                      |
                      v
               PAYMENT STATE MACHINE
                      |
                +-----+-----+
                |           |
                v           v
             DATABASE    AUDIT LOG
                |
          +-----+------+
          |            |
          v            v
       RECEIPT      NOTIFICATION
                         |
                         v
                    GOWA WHATSAPP
```

## 4.2 Payment Provider Abstraction

Payment Service harus memiliki abstraksi provider.

Contoh konsep:

```rust
trait PaymentProvider {
    async fn create_payment(
        &self,
        request: CreatePaymentRequest
    ) -> Result<CreatePaymentResponse>;

    async fn get_payment_status(
        &self,
        transaction_id: &str
    ) -> Result<PaymentStatus>;

    async fn expire_payment(
        &self,
        transaction_id: &str
    ) -> Result<()>;

    async fn verify_notification(
        &self,
        notification: PaymentNotification
    ) -> Result<VerifiedPaymentNotification>;
}
```

Implementasi awal:

`MidtransProvider`

Tujuannya agar kelak provider lain dapat ditambahkan tanpa mengubah seluruh business logic POS.

Jangan membuat abstraksi berlebihan jika arsitektur existing sudah menyediakan interface serupa.

Audit terlebih dahulu.

---

# 5. ENVIRONMENT CONFIGURATION

## 5.1 Environment Separation

Dua environment yang harus didukung:

| Environment | API Endpoint | Penggunaan |
|---|---|---|
| SANDBOX | https://api.sandbox.midtrans.com | Pengujian |
| PRODUCTION | https://api.midtrans.com | Pembayaran nyata |

Endpoint spesifik untuk setiap jenis API harus diverifikasi berdasarkan dokumentasi resmi Midtrans.

Jangan menganggap semua jenis integrasi menggunakan endpoint atau payload yang sama.

## 5.2 Environment Variables

Contoh konfigurasi:

```env
PAYMENT_PROVIDER=midtrans
PAYMENT_ENV=sandbox

MIDTRANS_SANDBOX_SERVER_KEY=
MIDTRANS_SANDBOX_CLIENT_KEY=

MIDTRANS_PRODUCTION_SERVER_KEY=
MIDTRANS_PRODUCTION_CLIENT_KEY=

MIDTRANS_WEBHOOK_SECRET=
MIDTRANS_HTTP_TIMEOUT_SECONDS=15
MIDTRANS_PAYMENT_EXPIRY_MINUTES=15
```

Catatan:

- Nama variabel dapat disesuaikan dengan konfigurasi existing.
- Jangan membuat duplikasi konfigurasi.
- Server Key hanya boleh digunakan backend.
- Client Key hanya digunakan sesuai kebutuhan integrasi frontend.
- Signature validation harus menggunakan mekanisme resmi Midtrans.
- Jangan menampilkan credential dalam log.

Jika Midtrans menggunakan Signature Key yang sama dengan Server Key untuk verifikasi notifikasi, implementasikan sesuai dokumentasi resmi provider. Jangan menganggap perlu ada secret tambahan tanpa verifikasi.

## 5.3 Fail-Closed Configuration

Ketentuan:

- Environment kosong harus ditolak.
- Environment tidak dikenal harus ditolak.
- Credential Sandbox kosong harus menyebabkan Sandbox payment tidak dapat digunakan.
- Credential Production kosong harus menyebabkan Production tidak dapat diaktifkan.
- Production tidak boleh menjadi default.
- Tidak boleh ada fallback otomatis dari Production ke Sandbox.
- Tidak boleh ada fallback otomatis dari Sandbox ke Production.
- Endpoint dan credential harus berasal dari environment yang sama.

Production memerlukan persetujuan operator.

---

# 6. QRIS DYNAMIC PAYMENT FLOW

## 6.1 Payment Creation

Ketika kasir memilih QRIS:

1. POS mengambil order yang valid.
2. Backend mengambil total dari database.
3. Backend memvalidasi status order.
4. Backend memastikan belum ada pembayaran sukses.
5. Backend membuat payment reference unik.
6. Backend mengirim permintaan ke Midtrans.
7. Midtrans mengembalikan informasi transaksi.
8. Backend menyimpan informasi payment.
9. Frontend menampilkan QRIS Dynamic.

Frontend tidak boleh menentukan nominal pembayaran secara otoritatif.

Nominal harus dihitung backend berdasarkan order dan komponen harga yang tersimpan.

## 6.2 QRIS Display

Frontend menampilkan:

- QR Code.
- Nomor transaksi.
- Nomor order.
- Nama outlet.
- Total pembayaran.
- Waktu kedaluwarsa.
- Status pembayaran.
- Tombol periksa status.

Status awal:

`PENDING`

Jangan menampilkan:

`SUCCESS`

sebelum backend memverifikasi konfirmasi pembayaran.

## 6.3 QRIS Expiration

Setiap transaksi QRIS harus memiliki waktu kedaluwarsa sesuai konfigurasi dan kemampuan provider.

Jika expired:

- Backend melakukan pemeriksaan status.
- Backend memverifikasi status provider.
- Transaksi ditandai EXPIRED hanya berdasarkan hasil yang valid.
- QR lama tidak boleh dianggap dapat digunakan.
- Order tidak boleh dianggap sudah dibayar.

Jangan menggunakan countdown frontend sebagai sumber kebenaran status transaksi.

---

# 7. PAYMENT STATE MACHINE

Status internal:

```text
CREATED
   |
   v
PENDING
   |
   +--------------------+
   |          |         |
   v          v         v
SUCCESS    FAILED    EXPIRED
```

Status tambahan jika diperlukan:

- CANCELLED
- REFUND_PENDING
- REFUNDED
- PARTIALLY_REFUNDED

Status provider dan status internal harus dipetakan secara eksplisit.

Jangan menganggap status yang tidak dikenal sebagai SUCCESS.

## 7.1 Transition Rules

| Current State | Incoming State | Allowed |
|---|---|---|
| CREATED | PENDING | YES |
| PENDING | SUCCESS | YES |
| PENDING | FAILED | YES |
| PENDING | EXPIRED | YES |
| PENDING | CANCELLED | YES |
| SUCCESS | PENDING | NO |
| SUCCESS | FAILED | NO |
| SUCCESS | EXPIRED | NO |
| FAILED | SUCCESS | Manual reconciliation required |
| EXPIRED | SUCCESS | Manual reconciliation required |

Status SUCCESS tidak boleh berubah mundur.

Jika provider mengirim notifikasi yang bertentangan dengan status terminal, jangan langsung mengubah database. Lakukan verifikasi status transaksi melalui mekanisme resmi provider dan catat kejadian untuk rekonsiliasi.

---

# 8. DATABASE DESIGN

Antigravity wajib mengaudit schema existing terlebih dahulu.

Jangan langsung membuat tabel baru jika tabel pembayaran sudah tersedia.

Jika perubahan memang diperlukan, rancang migration yang additive dan backward-compatible.

Struktur konseptual:

## 8.1 payments

| Column | Description |
|---|---|
| id | Internal payment UUID |
| order_id | POS order reference |
| outlet_id | Outlet reference |
| provider | midtrans |
| provider_transaction_id | Midtrans transaction ID |
| provider_order_id | Unique provider order ID |
| payment_method | QRIS |
| amount | Transaction amount |
| currency | IDR |
| status | Internal payment state |
| environment | sandbox/production |
| expires_at | Expiration |
| paid_at | Payment success timestamp |
| created_at | Creation timestamp |
| updated_at | Update timestamp |

## 8.2 payment_webhook_events

| Column | Description |
|---|---|
| id | Internal event UUID |
| provider | Payment provider |
| event_reference | Provider notification reference |
| payment_id | Internal payment reference |
| payload_hash | Payload fingerprint |
| signature_valid | Signature validation result |
| processing_status | Processing state |
| received_at | Webhook received time |
| processed_at | Processing time |

Jangan menyimpan credential atau secret di tabel ini.

Hindari penyimpanan payload lengkap yang berisi data sensitif jika tidak diperlukan.

## 8.3 payment_reconciliation_logs

Mencatat:

- Payment reference.
- Provider transaction ID.
- Previous status.
- Provider status.
- Internal status.
- Reconciliation result.
- Timestamp.
- Actor atau system process.

Gunakan struktur sesuai standar audit existing.

---

# 9. WEBHOOK SECURITY

Webhook merupakan sumber konfirmasi pembayaran dari Midtrans.

Implementasikan:

1. Validasi signature sesuai dokumentasi Midtrans.
2. Validasi order ID.
3. Validasi gross amount.
4. Validasi transaction ID.
5. Validasi status transaksi.
6. Validasi environment.
7. Idempotency.
8. Duplicate event protection.
9. Atomic database update.
10. Audit logging.

## 9.1 Signature Validation

Gunakan algoritma dan format resmi Midtrans.

Untuk notifikasi transaksi Midtrans, verifikasi signature menggunakan komponen yang ditentukan dokumentasi provider, termasuk:

- order_id
- status_code
- gross_amount
- Server Key

Jangan membuat format signature sendiri.

Jangan membandingkan signature secara tidak aman.

Gunakan constant-time comparison jika sesuai implementasi kriptografi yang digunakan.

## 9.2 Amount Validation

Contoh:

```text
POS Order Total:       Rp50.000
Midtrans Gross Amount: Rp50.000
```

Jika berbeda:

- Jangan tandai SUCCESS.
- Jangan terbitkan receipt.
- Catat security event.
- Lakukan pemeriksaan status transaksi.
- Tandai untuk reconciliation.

## 9.3 Duplicate Webhook

Jika webhook yang sama diterima berulang kali:

- Jangan membuat pembayaran kedua.
- Jangan membuat receipt kedua.
- Jangan membuat outbox event kedua.
- Jangan mengulang proses bisnis yang sudah selesai.

Gunakan unique constraint dan transaksi database yang aman.

Webhook harus diproses secara idempotent.

---

# 10. POS ORDER INTEGRATION

Payment SUCCESS harus berhubungan dengan order yang benar.

Validasi:

- Order ID.
- Outlet ID.
- Payment ID.
- Amount.
- Currency.
- Payment method.
- Provider transaction ID.
- Order status.

Satu order tidak boleh memiliki lebih dari satu pembayaran sukses yang tidak direkonsiliasi.

Jika ada pembayaran ganda, tandai untuk investigasi dan jangan otomatis menghapus atau membatalkan transaksi.

Inventory movement dan order state harus mengikuti business logic existing.

Jangan mengubah inventory hanya berdasarkan frontend payment response.

---

# 11. RECEIPT GENERATION

Receipt hanya boleh diterbitkan setelah pembayaran tervalidasi sesuai aturan bisnis.

Receipt mencatat:

- Receipt number.
- Order ID.
- Payment ID.
- Provider transaction ID.
- Payment method.
- Amount.
- Outlet.
- Timestamp.
- Payment status.

Pastikan receipt idempotent.

Duplicate webhook tidak boleh menghasilkan duplicate receipt.

---

# 12. GOWA WHATSAPP INTEGRATION

Setelah transaksi pembayaran berhasil:

```text
PAYMENT_SUCCESS
       |
       v
CREATE RECEIPT
       |
       v
CREATE OUTBOX EVENT
       |
       v
GOWA WORKER
       |
       v
WHATSAPP NOTIFICATION
```

Ketentuan:

- WhatsApp harus asynchronous.
- Payment success tidak boleh bergantung pada ketersediaan GOWA.
- Jika GOWA mati, outbox tetap tersimpan.
- Worker memproses notifikasi setelah GOWA pulih.
- Duplicate notification harus dicegah.
- Device harus sesuai outlet.
- Recipient harus masuk whitelist.
- Sandbox mode tetap aktif selama pengujian.

WhatsApp gagal tidak boleh membatalkan pembayaran yang sudah sah.

---

# 13. API CONTRACT

Audit API existing sebelum menambah endpoint.

Konsep endpoint:

```text
POST /api/v1/payments/qris
GET  /api/v1/payments/{payment_id}
POST /api/v1/payments/{payment_id}/check
POST /api/v1/webhooks/midtrans
```

Endpoint tersebut adalah usulan arsitektur, bukan klaim bahwa route sudah tersedia.

Antigravity harus memeriksa naming convention, middleware, authentication, RBAC, dan API versioning existing.

## 13.1 Create QRIS Request

Contoh konseptual:

```json
{
  "order_id": "existing-order-id",
  "payment_method": "QRIS"
}
```

Backend mengambil amount dan outlet dari database.

Jangan menerima amount dari frontend sebagai sumber kebenaran.

## 13.2 Create QRIS Response

Contoh konseptual:

```json
{
  "payment_id": "internal-payment-id",
  "provider": "midtrans",
  "payment_method": "QRIS",
  "status": "PENDING",
  "amount": 50000,
  "currency": "IDR",
  "qr_code_url": "provider-generated-qr-reference",
  "expires_at": "2026-12-20T15:30:00+07:00"
}
```

Response aktual harus mengikuti implementasi provider dan kontrak frontend existing.

Jangan mengembalikan Server Key atau data sensitif.

## 13.3 Payment Status Response

```json
{
  "payment_id": "internal-payment-id",
  "status": "PENDING",
  "amount": 50000,
  "payment_method": "QRIS"
}
```

Status response harus berasal dari backend.

---

# 14. FRONTEND UX

Pertahankan menu, layout, dan business logic existing.

Tambahkan QRIS pada pilihan metode pembayaran jika belum tersedia.

UI states:

1. QRIS selected.
2. Creating payment.
3. QRIS generated.
4. Waiting for payment.
5. Payment successful.
6. Payment failed.
7. QR expired.
8. Checking payment.
9. Provider unavailable.

Gunakan motion yang halus:

- QR appearance: fade + scale.
- Loading: subtle progress indicator.
- Success: restrained confirmation animation.
- Failed: clear error state.
- Expired: clear expiration state.

Jangan menggunakan animasi yang menyiratkan pembayaran berhasil sebelum backend mengonfirmasi.

Jangan menampilkan internal provider errors atau stack trace kepada kasir.

---

# 15. ERROR HANDLING

Tangani kondisi:

| Error | Expected Behavior |
|---|---|
| Provider timeout | Payment status tetap perlu diverifikasi |
| Provider unavailable | Jangan mengklaim SUCCESS |
| Invalid credentials | Fail closed |
| Invalid signature | Reject notification |
| Amount mismatch | Flag reconciliation |
| Duplicate webhook | Idempotent response |
| Expired QR | Mark expired setelah verifikasi |
| Duplicate payment | Prevent or flag |
| Database unavailable | Do not acknowledge successful processing |
| GOWA unavailable | Preserve notification outbox |

Jangan membuat retry yang dapat menciptakan transaksi provider kedua tanpa memastikan hasil transaksi sebelumnya.

Gunakan idempotency atau mekanisme inquiry provider sebelum melakukan retry create-payment.

---

# 16. SANDBOX TEST PLAN

Gunakan akun dan fasilitas Sandbox resmi Midtrans.

Test cases:

| ID | Test Case | Expected |
|---|---|---|
| MT-001 | Create QRIS | PENDING |
| MT-002 | Valid payment | SUCCESS |
| MT-003 | Failed payment | FAILED |
| MT-004 | Expired QR | EXPIRED |
| MT-005 | Invalid signature | REJECTED |
| MT-006 | Duplicate webhook | No duplicate |
| MT-007 | Amount mismatch | BLOCKED |
| MT-008 | Invalid order ID | REJECTED |
| MT-009 | Provider timeout | No false success |
| MT-010 | Duplicate create request | Idempotent |
| MT-011 | GOWA unavailable | Payment unaffected |
| MT-012 | Database unavailable | Fail safely |
| MT-013 | Reconciliation | Consistent status |
| MT-014 | Receipt duplication | Prevented |
| MT-015 | Cross-outlet access | Denied |

Jangan menggunakan uang sungguhan untuk sandbox testing.

Jangan menggunakan webhook palsu sebagai bukti bahwa integrasi provider berhasil.

Jika pengujian menggunakan webhook buatan untuk unit test, laporkan sebagai unit test, bukan live provider E2E.

---

# 17. PRODUCTION MIGRATION

Production hanya boleh diaktifkan setelah seluruh release gate disetujui.

Checklist:

- Merchant account aktif.
- QRIS payment method disetujui.
- Production credentials tersedia.
- Production endpoint benar.
- Webhook URL dapat diakses Midtrans.
- HTTPS aktif.
- Signature validation PASS.
- Payment reconciliation PASS.
- Backup tersedia.
- Monitoring aktif.
- Rollback plan tersedia.
- Operator approval tersedia.

Production activation harus fail-closed.

Tidak boleh ada fallback otomatis.

Tidak boleh ada perubahan environment secara diam-diam.

---

# 18. MULTI-OUTLET ARCHITECTURE

POS harus tetap mendukung pengembangan master-slave dan multi-outlet.

Payment record wajib terkait dengan:

- outlet_id
- order_id
- payment_id
- provider
- environment
- provider_transaction_id

Rancang merchant mapping agar nantinya mendukung:

1. Satu merchant pusat untuk semua outlet.
2. Merchant berbeda per outlet.
3. Settlement terpusat.
4. Rekonsiliasi per outlet.

Jangan mengasumsikan bahwa seluruh outlet otomatis dapat menggunakan satu akun merchant.

Merchant mapping dan hak settlement harus diverifikasi berdasarkan konfigurasi akun Midtrans dan kesepakatan merchant.

---

# 19. OBSERVABILITY

Log yang diperbolehkan:

- Internal payment ID.
- Order ID.
- Provider transaction ID.
- Payment status.
- HTTP status.
- Processing duration.
- Webhook validation result.
- Reconciliation result.

Jangan log:

- Server Key.
- Client secret.
- Authorization header.
- Password.
- Full sensitive customer information.
- Raw QR pairing secret.
- Credential provider.

Monitoring minimum:

- Pending payment count.
- Successful payment count.
- Failed payment count.
- Expired payment count.
- Invalid webhook count.
- Duplicate webhook count.
- Reconciliation mismatch count.
- Provider availability.
- Average payment processing time.

---

# 20. DOCUMENTATION STRUCTURE

Simpan dokumentasi pada:

`07_DOCUMENTATION/MIDTRANS/`

Dokumen wajib:

```text
07_DOCUMENTATION/
└── MIDTRANS/
    ├── README.md
    ├── MIDTRANS_ARCHITECTURE.md
    ├── MIDTRANS_SANDBOX_SETUP.md
    ├── QRIS_PAYMENT_FLOW.md
    ├── PAYMENT_STATE_MACHINE.md
    ├── WEBHOOK_SECURITY.md
    ├── DATABASE_DESIGN.md
    ├── API_CONTRACT.md
    ├── FRONTEND_UX.md
    ├── PAYMENT_TEST_PLAN.md
    ├── PAYMENT_RECOVERY.md
    ├── MULTI_OUTLET_PAYMENT.md
    └── PRODUCTION_MIGRATION.md
```

Dokumentasi harus sesuai dengan implementasi aktual.

Jangan menulis bahwa fitur sudah tersedia sebelum diverifikasi.

---

# 21. ANTIGRAVITY EXECUTION PHASES

## PHASE 1 — READ-ONLY AUDIT

Audit:

- Existing payment architecture.
- Existing payment routes.
- Existing database schema.
- Existing frontend.
- Existing webhook.
- Existing payment providers.
- Existing POS order lifecycle.
- Existing GOWA integration.

Output:

`MIDTRANS_ARCHITECTURE_AUDIT.md`

Jangan mengubah source code.

Jangan mengubah database.

Jangan restart container.

STOP setelah audit.

## PHASE 2 — IMPLEMENTATION PLAN

Setelah audit disetujui:

- Buat implementation plan.
- Buat migration plan.
- Buat rollback plan.
- Buat API contract.
- Buat test plan.

Jangan implementasikan perubahan destruktif.

## PHASE 3 — SANDBOX IMPLEMENTATION

Implementasikan:

- Midtrans provider adapter.
- Sandbox configuration.
- QRIS Dynamic creation.
- Payment state machine.
- Webhook verification.
- Idempotency.
- Receipt integration.
- Outbox integration.

Pertahankan fitur existing.

## PHASE 4 — SANDBOX TESTING

Jalankan:

- Unit tests.
- Integration tests.
- API tests.
- Webhook tests.
- QRIS Sandbox Simulator tests.
- POS E2E.
- Recovery tests.

Laporkan hasil aktual.

## PHASE 5 — SECURITY REVIEW

Audit:

- Credential handling.
- Signature validation.
- Amount integrity.
- Payment state transitions.
- Duplicate prevention.
- RBAC.
- Multi-outlet isolation.
- Webhook replay protection.

## PHASE 6 — PRODUCTION READINESS

Buat assessment.

Jangan deploy Production.

Tunggu persetujuan operator.

---

# 22. DEFINITION OF DONE

Integrasi Midtrans Sandbox dianggap selesai hanya jika:

- QRIS Dynamic berhasil dibuat.
- QR Code valid dari provider.
- Nominal sesuai order.
- Expiration berjalan.
- Payment status terverifikasi.
- Webhook signature valid.
- Invalid signature ditolak.
- Duplicate webhook aman.
- Duplicate payment dicegah.
- Receipt benar.
- Inventory konsisten.
- Outbox konsisten.
- GOWA tidak memengaruhi payment success.
- Recovery teruji.
- Tidak ada secret leakage.
- Semua dokumentasi sesuai implementasi.

---

# 23. FIRST TASK FOR ANTIGRAVITY

Mulai dengan PHASE 1 — READ-ONLY AUDIT.

Working directory:

`/home/rama/Documents/POS`

Buat laporan:

`07_DOCUMENTATION/MIDTRANS/MIDTRANS_ARCHITECTURE_AUDIT.md`

Laporan harus menjawab:

1. Bagaimana payment architecture saat ini?
2. Apakah QRIS sudah tersedia?
3. Bagaimana struktur tabel payments?
4. Apakah sudah ada payment webhook?
5. Apakah sudah ada idempotency?
6. Apakah receipt terhubung dengan payment?
7. Apakah GOWA outbox sudah asynchronous?
8. Perubahan apa saja yang diperlukan?
9. Apakah migration diperlukan?
10. Apakah ada risiko pada transaksi POS existing?
11. Bagaimana strategi Sandbox ke Production?
12. Bagaimana dukungan multi-outlet?

Jangan melakukan implementasi sebelum audit selesai dan disetujui.

**FINAL RULE: DO NOT MODIFY PRODUCTION. DO NOT FABRICATE PAYMENT SUCCESS. DO NOT EXPOSE CREDENTIALS. EVIDENCE FIRST. PAYMENT INTEGRITY FIRST. HUMAN APPROVAL REQUIRED.**