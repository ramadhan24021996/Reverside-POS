# REVIEW.md
# COMPREHENSIVE AUDIT & REMEDIATION PLAN
## POS Cafe — GOWA WhatsApp Integration

**Project:** POS Cafe  
**Backend:** Rust + Axum + SQLx  
**Frontend:** React + TypeScript + Vite  
**Database:** PostgreSQL 16  
**WhatsApp Gateway:** GOWA (go-whatsapp-web-multidevice)  
**Deployment:** Docker Compose  
**Environment:** Ubuntu Linux  

**Audit Scope:** Full integration security, reliability, correctness, data integrity, retry handling, webhook processing, and production readiness.

---

# 1. OBJECTIVE

Lakukan audit dan perbaikan menyeluruh terhadap integrasi POS Cafe dengan GOWA.

Target utama:

1. Memastikan komunikasi POS ↔ GOWA berjalan konsisten.
2. Mencegah notifikasi WhatsApp terkirim ganda.
3. Mencegah ACK salah outlet atau salah perangkat.
4. Memastikan status pesan sesuai kondisi sebenarnya.
5. Memastikan webhook aman dari pemalsuan dan replay.
6. Memastikan antrean notifikasi dapat pulih setelah restart.
7. Memastikan kegagalan database tidak menyebabkan kehilangan event.
8. Memastikan seluruh proses memiliki audit trail.
9. Memastikan integrasi tetap berjalan dalam Docker network yang sudah ditentukan.
10. Memastikan seluruh perbaikan dapat diuji dengan bukti nyata.

**Prinsip wajib:**

- Evidence First.
- Never Guess.
- No Silent Failure.
- Idempotency First.
- Transactional Consistency.
- Fail Closed.
- Least Privilege.
- Backward Compatibility.
- Rollback First.

---

# 2. NON-NEGOTIABLE RULES

Antigravity WAJIB mengikuti ketentuan berikut.

## 2.1 Jangan merusak sistem yang sudah berjalan

Dilarang:

- Menghapus fitur POS yang sudah ada.
- Menghapus menu atau endpoint yang masih digunakan.
- Mengubah business logic tanpa alasan teknis yang terdokumentasi.
- Mengganti nama environment variable secara sepihak.
- Mengganti nama Docker service atau container tanpa kebutuhan yang terbukti.
- Mengubah kontrak API tanpa memperbarui seluruh pemanggilnya.
- Menghapus migration lama.
- Menghapus tabel atau kolom produksi.
- Menggunakan mock, dummy, stub, hardcoded production data, atau simulasi untuk menggantikan integrasi sebenarnya.

## 2.2 Backup dan rollback

Sebelum melakukan perubahan:

1. Periksa Git status.
2. Catat branch dan commit aktif.
3. Buat backup file yang akan diubah.
4. Buat backup database sebelum migration.
5. Simpan konfigurasi Docker saat ini.
6. Buat rollback plan untuk setiap migration.

Jangan menjalankan perintah destruktif seperti:

- `docker compose down -v`
- `docker volume rm`
- `docker system prune --volumes`
- `DROP TABLE`
- `TRUNCATE`
- `DELETE` massal

Tanpa persetujuan eksplisit dan prosedur backup yang sudah diverifikasi.

## 2.3 Source of truth

Gunakan:

- Source code POS sebagai acuan perilaku POS.
- Source code GOWA sebagai acuan kontrak API GOWA.
- PostgreSQL sebagai sumber kebenaran status notifikasi.
- Webhook inbox sebagai sumber event ACK yang diterima.
- Notification outbox sebagai sumber pekerjaan pengiriman.

Jangan mengasumsikan format response atau event berdasarkan nama field saja.

---

# 3. FINDING REGISTER

Temuan berikut wajib diperiksa dan diperbaiki.

| ID | Temuan | Risiko | Prioritas |
|---|---|---|---|
| GOWA-001 | GOWA mengirim `device_jid`, POS membaca `device_id` | ACK tidak terhubung ke perangkat | Critical |
| GOWA-002 | `outlet_id` bisa NULL ketika perangkat tidak ditemukan | ACK berpotensi lintas outlet | Critical |
| GOWA-003 | `device_id` tidak memiliki UNIQUE constraint | Pemetaan perangkat ambigu | High |
| GOWA-004 | `message.ack` tidak memeriksa `receipt_type` | Status delivery tidak akurat | High |
| GOWA-005 | Inbox diinsert sebelum ACK diproses tanpa transaksi | Event bisa hilang dari proses lanjutan | Critical |
| GOWA-006 | Webhook inbox tidak memiliki status pemrosesan | Tidak ada recovery dan retry terkontrol | High |
| GOWA-007 | `X-Webhook-Request-Id` tidak termasuk signature | Proteksi replay belum optimal | High |
| GOWA-008 | Body signature bersifat opsional di POS | Validasi kontrak tidak konsisten | High |
| GOWA-009 | Status GOWA berupa teks manusia, bukan enum | Status pengiriman berpotensi salah | High |
| GOWA-010 | `message_id` belum dipastikan wajib | Pesan terkirim tanpa referensi ACK | High |
| GOWA-011 | Update outbox dan notification log tidak atomik | Data status bisa tidak sinkron | Critical |
| GOWA-012 | Recovery stale PROCESSING hanya saat startup | Worker bisa meninggalkan pekerjaan macet | High |
| GOWA-013 | Retry harus mempertahankan idempotency key | Potensi pesan ganda | Critical |
| GOWA-014 | Idempotency GOWA perlu pemeriksaan recipient | Risiko reuse key untuk tujuan berbeda | High |
| GOWA-015 | Event receipt mengakses `MessageIDs[0]` tanpa validasi panjang | Potensi panic | Medium |
| GOWA-016 | Timestamp verification menggunakan operasi absolut | Potensi overflow pada input ekstrem | Medium |
| GOWA-017 | Inbox tidak memiliki mekanisme dead-letter dan observability | Kesalahan sulit ditelusuri | High |

Semua temuan wajib memiliki status:
- OPEN
- IN_PROGRESS
- FIXED
- VERIFIED
- ACCEPTED_RISK

Jangan mengubah status menjadi FIXED sebelum pengujian berhasil.

---

# 4. DEVICE IDENTITY AND OUTLET MAPPING

## 4.1 Masalah

Source GOWA:

`src/infrastructure/whatsapp/event_receipt.go`

GOWA membentuk payload dengan field:

```json
{
  "event": "message.ack",
  "device_jid": "...",
  "payload": {
    "ids": [],
    "receipt_type": "delivered"
  }
}
```

Source POS:

`backend/src/routes/integrations.rs`

Saat ini POS membaca:

```rust
payload.get("device_id")
```

Kedua field tidak konsisten.

Selain itu, pencarian outlet menggunakan:

```sql
SELECT outlet_id
FROM whatsapp_device_configs
WHERE device_id = $1
LIMIT 1
```

Masalah:

- GOWA mengirim `device_jid`.
- POS membaca `device_id`.
- `device_id` tidak UNIQUE.
- `LIMIT 1` dapat memilih outlet yang salah.
- `outlet_id` dapat NULL.

## 4.2 Perbaikan wajib

Lakukan audit definisi:

```go
device.JID()
device.ID()
```

Jangan menganggap keduanya memiliki nilai yang sama.

Tentukan identitas perangkat yang stabil dan konsisten untuk:

- Konfigurasi perangkat.
- Pengiriman pesan.
- Webhook ACK.
- Pencarian outlet.
- Audit log.

Buat normalisasi identitas perangkat yang terdokumentasi.

Jika GOWA mengirim JID, POS harus mempunyai pemetaan eksplisit antara JID dan konfigurasi perangkat.

Jangan langsung menyamakan JID dengan internal device ID.

## 4.3 Database integrity

Audit migration:

`backend/migrations/0004_gowa_notifications.sql`

Periksa seluruh data konfigurasi perangkat sebelum menambahkan constraint.

Target desain:

- Setiap perangkat mempunyai identitas stabil.
- Identitas perangkat tidak boleh dimiliki beberapa outlet jika arsitektur memang mensyaratkan satu perangkat per outlet.
- Jika satu perangkat memang boleh melayani beberapa outlet, gunakan mapping yang eksplisit dan jangan memakai `LIMIT 1`.
- Foreign key harus menjaga integritas outlet.
- Perangkat tidak dikenal harus ditolak atau dikarantina.

Jangan menambahkan UNIQUE constraint sebelum memeriksa duplikasi data existing.

## 4.4 Acceptance criteria

- JID GOWA dapat dipetakan secara deterministik.
- Perangkat tidak dikenal tidak menghasilkan ACK lintas outlet.
- Tidak ada query yang menggunakan outlet NULL sebagai wildcard.
- Tidak ada pemilihan outlet acak melalui `LIMIT 1`.
- Pengujian multi-outlet berhasil.

---

# 5. WEBHOOK SECURITY

File POS:

`backend/src/routes/integrations.rs`

File GOWA:

`src/infrastructure/whatsapp/webhook.go`

## 5.1 Signature validation

GOWA mengirim:

- `X-Webhook-Timestamp`
- `X-Webhook-Signature-256`
- `X-Hub-Signature-256`
- `X-Webhook-Request-Id`
- `X-Webhook-Attempt`

GOWA menggunakan:

```text
HMAC-SHA256(timestamp + "." + raw_body)
```

untuk timestamp signature.

Body signature menggunakan:

```text
HMAC-SHA256(raw_body)
```

POS saat ini:

- Memerlukan timestamp.
- Memvalidasi timestamp signature.
- Memvalidasi body signature jika tersedia.
- Memerlukan request ID.

## 5.2 Perbaikan wajib

1. Wajibkan seluruh header keamanan yang memang dikirim GOWA.
2. Validasi kedua signature.
3. Gunakan constant-time comparison.
4. Validasi timestamp sebelum memproses payload.
5. Tolak signature yang tidak valid.
6. Tolak timestamp di luar tolerance.
7. Validasi request ID dengan format dan panjang yang dibatasi.
8. Batasi ukuran body.
9. Jangan mencatat secret atau signature lengkap ke log.
10. Jangan memproses payload sebelum seluruh validasi keamanan berhasil.

Jika kompatibilitas versi GOWA lama diperlukan, dokumentasikan versi dan mode kompatibilitasnya. Jangan diam-diam melemahkan validasi.

## 5.3 Replay protection

Request ID saat ini tidak termasuk dalam data yang ditandatangani.

Evaluasi perubahan protokol agar signature mencakup:

```text
timestamp + "." + request_id + "." + raw_body
```

Perubahan harus dilakukan secara sinkron pada GOWA dan POS.

Jika perubahan protokol belum dapat dilakukan, gunakan mekanisme tambahan:

- Unique request ID.
- Timestamp window.
- Unique event fingerprint.
- Idempotent processing.
- Retention period untuk request ID.

Jangan menganggap unique request ID saja cukup untuk mencegah seluruh replay attack.

## 5.4 Secret management

Pastikan:

- `WHATSAPP_WEBHOOK_SECRET` pada GOWA sama dengan `GOWA_WEBHOOK_SECRET` pada POS.
- Secret stabil setelah restart.
- Tidak menggunakan default secret.
- Tidak menggunakan example secret.
- File `.env.gowa` memiliki permission terbatas.
- Secret tidak masuk Git.
- Secret tidak tampil di log.

Verifikasi secret hanya dengan output:

```text
MATCH
```

atau:

```text
MISMATCH
```

Jangan pernah menampilkan nilai secret.

---

# 6. WEBHOOK INBOX PROCESSING

## 6.1 Masalah

Saat ini POS:

1. Memvalidasi webhook.
2. Memasukkan event ke `whatsapp_webhook_inbox`.
3. Memproses ACK.
4. Mengubah notification log.
5. Mengubah notification outbox.

Operasi tersebut belum berada dalam satu transaksi database.

Jika proses gagal setelah inbox berhasil dimasukkan, retry dengan request ID yang sama dapat dianggap duplikat.

Akibatnya, ACK berpotensi tidak pernah diproses kembali.

## 6.2 Arsitektur yang diwajibkan

Gunakan pola:

**Webhook Receiver → Durable Inbox → Inbox Worker → Business Processing**

Webhook receiver hanya bertugas:

1. Validasi signature.
2. Validasi timestamp.
3. Validasi request ID.
4. Validasi struktur payload.
5. Menyimpan event ke inbox secara durable.
6. Mengembalikan HTTP success setelah penyimpanan berhasil.

Inbox worker bertugas:

1. Mengambil event yang belum diproses.
2. Mengunci event secara aman.
3. Memproses event dalam transaksi.
4. Memperbarui status inbox.
5. Menyimpan error jika gagal.
6. Melakukan retry sesuai kebijakan.
7. Memindahkan event permanen gagal ke dead-letter.

## 6.3 Skema inbox yang disarankan

Evaluasi penambahan kolom:

```sql
processing_status
attempts
locked_at
processed_at
next_attempt_at
last_error
created_at
updated_at
```

Status yang disarankan:

```text
RECEIVED
PROCESSING
PROCESSED
RETRY
DEAD_LETTER
```

Migration harus additive dan backward-compatible.

Jangan menghapus tabel atau kolom existing.

## 6.4 Idempotent inbox worker

Worker harus aman ketika:

- Event diterima lebih dari satu kali.
- Worker restart.
- Container mati mendadak.
- Database mengalami koneksi terputus.
- Event diproses ulang.
- Dua worker mengambil antrean secara bersamaan.

Gunakan:

```sql
FOR UPDATE SKIP LOCKED
```

atau mekanisme locking setara yang benar-benar didukung PostgreSQL.

Pastikan perubahan status inbox dan pembaruan data bisnis berada dalam transaksi yang sesuai.

---

# 7. MESSAGE ACK PROCESSING

## 7.1 Masalah

Saat ini POS memproses:

```rust
if event_name == "message.ack"
```

Kemudian mengambil:

```rust
payload.get("payload").and_then(|p| p.get("ids"))
```

dan memperbarui status menjadi:

```text
DELIVERED
```

tanpa memeriksa `receipt_type`.

GOWA dapat mengirim tipe receipt seperti:

- delivered
- read
- read-self
- played

## 7.2 Perbaikan wajib

Buat mapping receipt type yang eksplisit.

Contoh desain:

| GOWA receipt_type | POS status |
|---|---|
| delivered | DELIVERED |
| read | READ, jika status tersebut didukung |
| read-self | READ, sesuai definisi dan kebutuhan bisnis |
| played | PLAYED, jika status tersebut didukung |
| Unknown | Tidak mengubah status |

Jika database saat ini hanya mendukung `DELIVERED`, jangan menambahkan status baru secara sepihak.

Dokumentasikan bagaimana status READ atau PLAYED direpresentasikan.

## 7.3 Monotonic status transition

Status pesan tidak boleh mundur.

Contoh:

```text
SENT → DELIVERED → READ
```

Event lama tidak boleh menurunkan status pesan.

Pastikan event duplikat tidak merusak status.

## 7.4 Validasi ACK

Sebelum memperbarui status:

- Pastikan `ids` berupa array.
- Pastikan setiap ID string tidak kosong.
- Batasi jumlah ID dalam satu event.
- Validasi identitas perangkat.
- Pastikan outlet dapat dipetakan.
- Pastikan pesan memang berasal dari outbox POS.
- Pastikan provider message ID cocok.
- Pastikan update dibatasi outlet dan perangkat yang benar.

**DILARANG:**

Menggunakan kondisi seperti:

```sql
AND ($2::UUID IS NULL OR outlet_id = $2)
```

untuk proses ACK lintas outlet.

Jika outlet tidak diketahui, jangan melakukan update global.

---

# 8. GOWA SEND RESPONSE HANDLING

File GOWA:

`src/domains/send/send.go`

`src/usecase/send.go`

File POS:

`backend/src/services/gowa.rs`

## 8.1 Masalah

GOWA mengembalikan:

```go
type GenericResponse struct {
    MessageID string `json:"message_id,omitempty"`
    Status string `json:"status"`
}
```

Field `status` berisi pesan teks manusia.

Contoh implementasi GOWA menggunakan:

```go
response.Status = fmt.Sprintf(
    "Message sent to %s (server timestamp: %s)",
    request.Phone,
    ts.Timestamp.String(),
)
```

Jadi `status` bukan enum stabil seperti:

```text
SENT
FAILED
PENDING
```

POS saat ini membaca:

```rust
let raw_status = body
    .get("results")
    .and_then(|r| r.get("status"))
    .and_then(|v| v.as_str())
    .unwrap_or("SENT")
    .to_string();
```

## 8.2 Perbaikan wajib

1. Jangan menggunakan teks `status` sebagai status bisnis.
2. HTTP success harus tetap divalidasi.
3. Validasi struktur response.
4. Validasi keberadaan `message_id`.
5. Jangan menganggap response valid hanya karena HTTP 200.
6. Jangan menggunakan default `SENT` jika field penting hilang.
7. Simpan raw response hanya jika aman dan diperlukan untuk audit.
8. Jangan menyimpan informasi sensitif yang tidak diperlukan.

Status internal POS harus ditentukan dari kontrak API dan bukti respons yang valid.

Jika `message_id` tidak tersedia, jangan menganggap pengiriman berhasil secara normal.

Gunakan status error atau mekanisme rekonsiliasi yang jelas agar pesan tidak dikirim ulang secara buta.

## 8.3 Acceptance criteria

- Response HTTP gagal tidak dianggap sukses.
- Response JSON tidak valid ditangani dengan benar.
- `message_id` kosong tidak menghasilkan status SENT palsu.
- Status teks GOWA tidak dipakai sebagai enum.
- Setiap pengiriman sukses memiliki referensi provider message ID.

---

# 9. OUTBOX TRANSACTIONAL CONSISTENCY

File yang perlu diperiksa:

- `backend/src/services/gowa.rs`
- `backend/src/workers/` atau lokasi worker aktual
- `backend/migrations/0004_gowa_notifications.sql`

## 9.1 Masalah

Saat pengiriman sukses, proses saat ini melakukan:

1. Update `notification_outbox` menjadi SENT.
2. Insert `notification_logs` menjadi SENT.

Kedua operasi dilakukan terpisah.

Jika operasi pertama berhasil dan kedua gagal, status menjadi tidak konsisten.

## 9.2 Perbaikan wajib

Gunakan transaksi database untuk perubahan status yang harus konsisten.

Target:

```text
GOWA accepted message
        |
        v
BEGIN TRANSACTION
        |
        +--> Update notification_outbox
        |
        +--> Insert notification_logs
        |
        v
COMMIT
```

Jika salah satu operasi database gagal:

```text
ROLLBACK
```

Namun, perhatikan bahwa transaksi database tidak dapat membatalkan pesan yang sudah dikirim oleh GOWA.

Karena itu, desain harus mempertimbangkan kondisi:

```text
GOWA berhasil mengirim pesan
Database gagal menyimpan hasil
```

Dalam kondisi tersebut:

- Jangan langsung mengirim ulang dengan key berbeda.
- Pertahankan event ID yang sama.
- Gunakan idempotency GOWA.
- Lakukan rekonsiliasi berdasarkan idempotency key atau provider message ID.
- Simpan informasi kegagalan untuk pemulihan.

---

# 10. IDEMPOTENCY

## 10.1 POS

Pastikan setiap notifikasi memiliki `event_id` yang stabil.

Event ID yang sama harus digunakan untuk semua retry atas pekerjaan yang sama.

Jangan membuat UUID baru setiap kali worker mengulang pengiriman.

Pastikan constraint database mencegah event yang sama masuk berulang kali.

## 10.2 GOWA

Audit:

`src/usecase/send_idempotency.go`

Periksa:

- Cache in-memory.
- Inflight mutex.
- Persistent chat storage.
- Masa berlaku idempotency 24 jam.
- Validasi akun.
- Validasi recipient.
- Penanganan concurrent request.

Temuan yang harus diperiksa:

Pencarian message berdasarkan ID dan device pada storage belum terlihat memvalidasi recipient.

Perbaiki agar penggunaan key yang sama untuk recipient berbeda ditolak.

Jangan mengembalikan hasil pengiriman lama untuk tujuan berbeda.

## 10.3 Idempotency acceptance criteria

Uji:

1. Request normal.
2. Request identik dua kali.
3. Request identik secara bersamaan.
4. Retry setelah timeout.
5. Retry setelah restart.
6. Key sama dengan recipient berbeda.
7. Key sama dengan account berbeda.
8. Key sama setelah cache in-memory kosong.

Hasil yang diharapkan:

- Satu event tidak menghasilkan pengiriman ganda.
- Request dengan tujuan berbeda tidak menggunakan hasil lama.
- Retry tetap memakai key yang sama.

---

# 11. WORKER RELIABILITY AND RECOVERY

## 11.1 Masalah

Recovery stale PROCESSING saat ini berjalan pada startup.

Jika worker mengalami kegagalan saat runtime, pekerjaan PROCESSING bisa tertinggal sampai worker restart.

## 11.2 Perbaikan wajib

Jalankan recovery secara berkala.

Contoh kebijakan:

- Pekerjaan PROCESSING dengan lock kedaluwarsa diperiksa berkala.
- Pekerjaan yang aman untuk diulang dikembalikan ke FAILED atau RETRY.
- Pekerjaan yang tidak pasti hasil pengirimannya masuk rekonsiliasi.
- Pekerjaan yang melewati batas percobaan masuk DEAD_LETTER.

Jangan mengulang pengiriman yang hasilnya belum diketahui tanpa pemeriksaan idempotensi.

## 11.3 Backoff

Gunakan exponential backoff dengan:

- Batas maksimum delay.
- Jitter.
- Maksimum retry.
- Klasifikasi error sementara dan permanen.

Contoh kategori:

| Error | Perlakuan |
|---|---|
| Timeout | Rekonsiliasi/idempotent retry |
| HTTP 429 | Retry sesuai kebijakan |
| HTTP 5xx | Retry |
| HTTP 401 | Configuration/auth failure |
| HTTP 403 | Authorization failure |
| Invalid recipient | Permanent failure |
| Invalid payload | Permanent failure |
| Missing device | Retry terbatas atau dead-letter |
| Invalid webhook secret | Security failure |

Jangan melakukan retry tanpa batas.

## 11.4 Graceful shutdown

Pastikan worker:

- Menghentikan pengambilan pekerjaan baru saat shutdown.
- Menyelesaikan atau melepas lock secara aman.
- Tidak meninggalkan pekerjaan dalam status PROCESSING tanpa mekanisme recovery.
- Menangani SIGTERM dan SIGINT.

---

# 12. GOWA RECEIPT EVENT ROBUSTNESS

File:

`src/infrastructure/whatsapp/event_handler.go`

Audit akses:

```go
evt.MessageIDs[0]
```

Perbaiki agar tidak panic ketika array kosong.

Contoh pendekatan:

```go
if len(evt.MessageIDs) > 0 {
    // process first message ID
}
```

Periksa juga:

- Nilai receipt type.
- Device identity.
- Payload kosong.
- Timestamp kosong.
- Webhook timeout.
- Retry webhook.
- Logging error.

Tidak boleh ada panic akibat payload receipt yang valid tetapi tidak memiliki message ID.

---

# 13. TIMESTAMP VALIDATION

File POS:

`backend/src/routes/integrations.rs`

Audit:

```rust
(now_unix - timestamp).abs()
```

Hindari potensi integer overflow dari input ekstrem.

Gunakan perhitungan selisih yang aman.

Persyaratan:

- Timestamp harus dapat diparse.
- Timestamp harus berada dalam rentang yang diterima.
- Nilai ekstrem harus ditolak.
- Toleransi harus berasal dari konfigurasi.
- Nilai default harus terdokumentasi.
- Timestamp tidak boleh dipakai sebelum validasi selesai.

Tambahkan pengujian:

- Timestamp saat ini.
- Timestamp sedikit lebih lama.
- Timestamp sedikit lebih baru.
- Timestamp melewati batas.
- Timestamp negatif.
- Timestamp sangat besar.
- Timestamp tidak valid.

---

# 14. DATABASE MIGRATION

Audit migration:

`backend/migrations/0004_gowa_notifications.sql`

Jangan mengubah migration yang sudah diterapkan di database.

Jika diperlukan perubahan struktur:

Buat migration baru.

Contoh nama:

```text
0005_gowa_webhook_inbox_reliability.sql
0006_gowa_device_identity_integrity.sql
0007_gowa_notification_delivery_state.sql
```

Nama final harus mengikuti pola migration yang benar-benar digunakan repository.

Sebelum migration:

1. Periksa schema existing.
2. Periksa jumlah data.
3. Periksa duplikasi device ID.
4. Periksa orphan records.
5. Periksa status notifikasi existing.
6. Buat backup.
7. Validasi rollback.

Setiap migration harus:

- Additive jika memungkinkan.
- Memiliki index yang diperlukan.
- Memiliki constraint yang sesuai.
- Mempertahankan data existing.
- Tidak menghapus data secara otomatis.

---

# 15. OBSERVABILITY AND AUDIT TRAIL

Setiap notifikasi harus dapat ditelusuri melalui:

```text
event_id
outlet_id
device_id
recipient
provider_message_id
webhook_request_id
event_name
receipt_type
attempts
processing_status
created_at
updated_at
```

Jangan mencatat:

- Webhook secret.
- Basic authentication.
- Access token.
- Password.
- Full signature.
- Data pribadi yang tidak diperlukan.

Tambahkan structured logging.

Minimum metrik:

- Notification pending.
- Notification processing.
- Notification sent.
- Notification delivered.
- Notification failed.
- Notification dead-letter.
- Webhook received.
- Webhook rejected.
- Webhook duplicate.
- Webhook processing failed.
- Worker recovery count.
- GOWA API latency.

Jika sistem sudah menggunakan monitoring, integrasikan metrik tanpa menambah dependency yang tidak diperlukan.

---

# 16. API CONTRACT VALIDATION

Audit seluruh endpoint GOWA yang digunakan POS.

Minimal periksa:

- Authentication.
- Send text.
- Device status.
- Device identity.
- Webhook.
- Error response.
- HTTP status.
- JSON schema.

Jangan hanya menguji satu endpoint.

Pastikan kontrak API terdokumentasi dan sesuai source GOWA yang sedang digunakan.

Tambahkan validasi response pada POS.

Jika kontrak GOWA berubah, sistem harus menghasilkan error yang jelas, bukan status sukses palsu.

---

# 17. NETWORK AND DOCKER SECURITY

Kondisi deployment yang harus dipertahankan:

```text
POS Frontend
127.0.0.1:3000

POS Backend
127.0.0.1:8080

POS PostgreSQL
Internal only

GOWA
Internal Docker network
```

GOWA internal URL:

```text
http://pos-gowa-sandbox:3000
```

POS backend URL dari GOWA:

```text
http://pos-backend:8080
```

Network internal:

```text
pos_gowa_internal
```

Network egress GOWA:

```text
pos_gowa_egress
```

Persyaratan:

1. Jangan memublikasikan port GOWA ke seluruh interface host.
2. Jangan menghubungkan GOWA ke network PostgreSQL jika tidak diperlukan.
3. Jangan mengubah port frontend POS.
4. Jangan mengubah port backend POS.
5. Pertahankan koneksi internal yang sudah berfungsi.
6. Pastikan GOWA tetap dapat mengakses internet melalui network egress yang ditentukan.
7. Jangan mengaktifkan privileged mode tanpa kebutuhan yang terbukti.
8. Jangan memasukkan secret ke Docker image.

Validasi konfigurasi sebelum deploy:

```bash
docker compose config
```

Periksa kedua Compose file yang digunakan.

---

# 18. REQUIRED AUTOMATED TESTS

Antigravity wajib menambahkan atau memperbaiki test berikut.

## 18.1 Webhook security

- Missing timestamp.
- Invalid timestamp.
- Missing signature.
- Invalid timestamp signature.
- Invalid body signature.
- Missing request ID.
- Duplicate request ID.
- Expired timestamp.
- Future timestamp.
- Oversized payload.
- Invalid JSON.
- Wrong secret.

## 18.2 Device mapping

- Device ditemukan.
- Device tidak ditemukan.
- Device duplikat.
- JID tidak valid.
- Device milik outlet berbeda.
- Device dinonaktifkan.

## 18.3 ACK processing

- delivered.
- read.
- read-self.
- played.
- Unknown receipt type.
- Empty message IDs.
- Multiple message IDs.
- Duplicate ACK.
- ACK dari device yang salah.
- ACK untuk outlet yang salah.
- ACK untuk provider message ID yang tidak dikenal.

## 18.4 Notification worker

- Normal send.
- GOWA timeout.
- GOWA HTTP 500.
- GOWA HTTP 429.
- Invalid response JSON.
- Missing message ID.
- Database failure after send.
- Duplicate event.
- Concurrent worker.
- Stale lock recovery.
- Graceful shutdown.
- Dead-letter handling.

## 18.5 Idempotency

- Same event ID.
- Same event ID concurrent.
- Same event ID after restart.
- Same key different recipient.
- Same key different account.
- Retry after timeout.

---

# 19. REQUIRED INTEGRATION TESTS

Jalankan pengujian menggunakan service nyata yang tersedia di lingkungan development.

Jangan mengganti pengujian integrasi dengan mock untuk menyatakan production readiness.

Urutan pengujian:

1. Pastikan PostgreSQL sehat.
2. Pastikan POS backend sehat.
3. Pastikan GOWA sehat.
4. Pastikan Docker DNS bekerja.
5. Pastikan POS dapat mengakses GOWA.
6. Pastikan GOWA dapat mengakses POS webhook.
7. Verifikasi authentication.
8. Verifikasi webhook signature.
9. Verifikasi device mapping.
10. Verifikasi pengiriman pesan pada recipient pengujian yang diizinkan.
11. Verifikasi provider message ID tersimpan.
12. Verifikasi ACK diterima.
13. Verifikasi ACK dipetakan ke outlet yang benar.
14. Verifikasi status berubah secara benar.
15. Verifikasi retry tidak mengirim pesan ganda.
16. Verifikasi restart worker tidak kehilangan pekerjaan.

Jangan melakukan pengiriman ke nomor WhatsApp sungguhan tanpa izin dan konfigurasi sandbox yang sesuai.

---

# 20. IMPLEMENTATION ORDER

Kerjakan secara bertahap.

## Phase 1 — Baseline and Backup

- Periksa Git status.
- Periksa source code.
- Periksa database schema.
- Periksa Compose.
- Backup file dan database.
- Dokumentasikan kondisi awal.

**Gate:** Tidak ada perubahan sebelum baseline tersedia.

## Phase 2 — Critical Security

Prioritas:

- Webhook signature.
- Timestamp validation.
- Request ID validation.
- Replay protection.
- Secret consistency.
- Device mapping.
- Pencegahan cross-outlet update.

**Gate:** Semua test keamanan lulus.

## Phase 3 — ACK and Delivery State

Prioritas:

- Perbaikan device_jid/device_id.
- Receipt type mapping.
- Monotonic status transition.
- Validasi provider message ID.
- Outlet-scoped update.

**Gate:** ACK tidak dapat memperbarui outlet yang salah.

## Phase 4 — Inbox Reliability

Prioritas:

- Inbox processing state.
- Durable processing.
- Transaction.
- Retry.
- Dead-letter.
- Recovery.

**Gate:** Restart worker tidak menyebabkan event hilang.

## Phase 5 — Outbox and Idempotency

Prioritas:

- Konsistensi outbox dan log.
- Idempotency key.
- Recipient validation.
- Recovery pengiriman yang hasilnya tidak pasti.
- Retry policy.

**Gate:** Tidak ada duplicate send pada seluruh test idempotensi.

## Phase 6 — Observability

Prioritas:

- Structured logs.
- Metrik.
- Audit trail.
- Error classification.
- Monitoring worker.

**Gate:** Semua kegagalan dapat ditelusuri.

## Phase 7 — Integration and Regression

- Build backend.
- Build frontend.
- Jalankan migration.
- Jalankan unit tests.
- Jalankan integration tests.
- Jalankan regression tests.
- Validasi Docker Compose.
- Periksa log container.
- Verifikasi endpoint.

**Gate:** Tidak ada regression yang belum diselesaikan.

---

# 21. FILES TO AUDIT

## POS Repository

Root:

```text
/home/rama/Documents/POS
```

Prioritas pemeriksaan:

```text
backend/src/routes/integrations.rs
backend/src/services/gowa.rs
backend/src/workers/
backend/migrations/0004_gowa_notifications.sql
docker-compose.yml
docker-compose.gowa.sandbox.yml
.env
.env.gowa
```

Periksa seluruh file yang berkaitan dengan:

- Notification enqueue.
- Notification worker.
- Notification logs.
- Webhook receiver.
- GOWA client.
- Database transaction.
- Device configuration.
- Retry and recovery.

Jangan menganggap daftar file ini sudah lengkap. Cari pemanggil dan dependency terkait.

## GOWA Repository

Root:

```text
/home/rama/Documents/GOWA/go-whatsapp-web-multidevice-main
```

Prioritas pemeriksaan:

```text
src/infrastructure/whatsapp/webhook.go
src/infrastructure/whatsapp/event_receipt.go
src/infrastructure/whatsapp/event_handler.go
src/domains/send/send.go
src/usecase/send.go
src/usecase/send_idempotency.go
src/cmd/rest.go
```

Periksa seluruh pemanggil function yang terlibat sebelum mengubah signature atau kontrak.

---

# 22. FINAL DELIVERABLES

Setelah implementasi selesai, buat:

## A. REVIEW.md

Berisi seluruh temuan, tingkat risiko, status, dan hasil verifikasi.

## B. REMEDIATION_REPORT.md

Berisi:

- Temuan awal.
- Root cause.
- Perubahan yang dilakukan.
- File yang berubah.
- Migration baru.
- Risiko tersisa.
- Bukti pengujian.

## C. TEST_REPORT.md

Berisi:

- Test yang dijalankan.
- Perintah yang digunakan.
- Hasil aktual.
- Test yang gagal.
- Test yang belum dapat dijalankan.
- Bukti integration test.

## D. DATABASE_CHANGELOG.md

Berisi:

- Migration baru.
- Perubahan schema.
- Index.
- Constraint.
- Backup.
- Rollback procedure.

## E. API_CONTRACT.md

Berisi:

- POS → GOWA.
- GOWA → POS.
- Authentication.
- Request schema.
- Response schema.
- Webhook headers.
- Signature algorithm.
- ACK payload.
- Error handling.

## F. PRODUCTION_READINESS.md

Berisi penilaian akhir:

- Security.
- Reliability.
- Data integrity.
- Idempotency.
- Recovery.
- Observability.
- Deployment.
- Regression.

Gunakan status:

```text
NOT READY
PARTIALLY READY
READY WITH CONDITIONS
PRODUCTION READY
```

Jangan memberikan status PRODUCTION READY jika masih ada temuan Critical atau High yang belum diverifikasi.

---

# 23. FINAL ACCEPTANCE CRITERIA

Implementasi hanya dapat dinyatakan selesai jika:

- [ ] Device identity GOWA dan POS konsisten.
- [ ] Outlet mapping deterministik.
- [ ] Tidak ada ACK lintas outlet.
- [ ] Webhook signature tervalidasi.
- [ ] Timestamp tervalidasi dengan aman.
- [ ] Replay protection tersedia.
- [ ] Duplicate webhook aman.
- [ ] Inbox mempunyai mekanisme pemrosesan dan recovery.
- [ ] ACK memeriksa receipt type.
- [ ] Status pesan tidak dapat mundur.
- [ ] Provider message ID divalidasi.
- [ ] Status GOWA tidak dianggap sebagai enum.
- [ ] Outbox dan log konsisten.
- [ ] Idempotency POS dan GOWA teruji.
- [ ] Recipient mismatch ditolak.
- [ ] Stale processing dapat dipulihkan.
- [ ] Retry menggunakan backoff.
- [ ] Dead-letter tersedia.
- [ ] Graceful shutdown berjalan.
- [ ] Structured logging tersedia.
- [ ] Secret tidak bocor.
- [ ] Docker network tetap aman.
- [ ] Migration aman.
- [ ] Regression tests lulus.
- [ ] Integration tests lulus.
- [ ] Rollback plan tersedia.

---

# 24. INSTRUCTIONS TO ANTIGRAVITY

Mulai dengan AUDIT MODE.

Jangan langsung melakukan perubahan kode.

Langkah pertama:

1. Baca seluruh file yang relevan.
2. Telusuri hubungan antar-function.
3. Telusuri seluruh pemanggil API.
4. Periksa schema database aktual.
5. Periksa konfigurasi Compose.
6. Bandingkan implementasi POS dengan implementasi GOWA.
7. Buat daftar root cause berdasarkan bukti source code.
8. Tandai temuan yang sudah diperbaiki sebelumnya.
9. Tandai temuan yang belum dapat dibuktikan.
10. Susun rencana perubahan berdasarkan prioritas.

Setelah audit selesai:

- Implementasikan perbaikan secara bertahap.
- Buat backup sebelum perubahan.
- Buat migration baru jika diperlukan.
- Jalankan test setiap selesai satu kelompok perubahan.
- Jangan melanjutkan jika test kritis gagal.
- Jangan mengubah konfigurasi production tanpa persetujuan.
- Jangan mengirim pesan WhatsApp ke nomor yang tidak diizinkan.
- Jangan mengklaim test berhasil jika belum dijalankan.

Jika menemukan masalah baru di luar daftar ini, tambahkan sebagai finding baru.

Jika suatu temuan ternyata bukan bug, dokumentasikan bukti dan alasan teknisnya.

**FINAL RULE:**

Jangan hanya memperbaiki gejala. Perbaiki root cause.

Jangan hanya membuat kode berhasil di-compile. Pastikan integrasi benar-benar bekerja, aman, konsisten, dapat dipulihkan, dan tidak merusak fungsi POS yang sudah ada.