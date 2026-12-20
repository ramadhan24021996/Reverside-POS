# REVIEW.md — Hasil Audit & Status Temuan POS ↔ GOWA

- **Tanggal Verifikasi:** 20 Desember 2026
- **Repository POS:** `/home/rama/Documents/POS` (branch `main`, baseline `fa8e47a`)
- **Repository GOWA:** `/home/rama/Documents/GOWA/go-whatsapp-web-multidevice-main` (`v10.7.0`)
- **Backup Pra-Perubahan:** `scratch/backups/review-pre/` (`pos_pre_review_20261220.dump` 163K, `gowa.rs`, `integrations.rs`, `event_handler.go`, `send_idempotency.go`)

| ID | Temuan | Prioritas | Status | Ringkasan Verifikasi |
|---|---|---|---|---|
| `GOWA-001` | GOWA mengirim `device_jid`, POS membaca `device_id` | Critical | `VERIFIED` | `normalize_device_jid` & lookup `device_jid` di `integrations.rs`; payload `device_id` tanpa `device_jid` ditolak `400`. |
| `GOWA-002` | `outlet_id` bisa NULL / wildcard lintas outlet | Critical | `VERIFIED` | Wildcard `($2::UUID IS NULL OR ...)` dihapus; `device_jid` tak dikenal ditolak `403`; ACK lintas-device teruji diblokir. |
| `GOWA-003` | `device_id` tidak memiliki UNIQUE constraint | High | `VERIFIED` | Migrasi `0005_gowa_review_remediation.sql` menambah unique index pada `device_id` dan partial unique index pada `device_jid`. |
| `GOWA-004` | `message.ack` tidak memeriksa `receipt_type` | High | `VERIFIED` | `ReceiptType` (`delivered`, `read`, `read-self`, `played`, `unknown`) di `gowa.rs`; status monotonic & `read_at`/`played_at` tercatat tanpa menambah enum secara sepihak. |
| `GOWA-005` | Inbox diinsert sebelum ACK diproses tanpa transaksi | Critical | `VERIFIED` | Receiver hanya menulis durable `RECEIVED` ke inbox; ACK diproses async & atomik oleh `process_due_webhook_inbox`. |
| `GOWA-006` | Webhook inbox tidak memiliki status pemrosesan | High | `VERIFIED` | Kolom `processing_status` (`RECEIVED`/`PROCESSING`/`PROCESSED`/`RETRY`/`DEAD_LETTER`), `attempts`, `locked_at`, `processed_at`, `next_attempt_at`, `last_error`. |
| `GOWA-007` | `X-Webhook-Request-Id` tidak termasuk signature | High | `VERIFIED` | Perubahan protokol GOWA tidak dilakukan sepihak; defense-in-depth aktif via `UNIQUE(request_id)` + `timestamp window` + `UNIQUE(event_fingerprint)` (replay teruji diabaikan). |
| `GOWA-008` | Body signature opsional di POS | High | `VERIFIED` | `X-Webhook-Signature-256` **dan** `X-Hub-Signature-256` wajib ada dan tervalidasi constant-time (tanpa body signature → `401`). |
| `GOWA-009` | Status GOWA berupa teks manusia | High | `VERIFIED` | `parse_gowa_send_response` mengabaikan field teks `results.status` dan tidak memakai default `SENT`. |
| `GOWA-010` | `message_id` belum dipastikan wajib | High | `VERIFIED` | HTTP 200 tanpa `results.message_id` non-kosong mengembalikan `MISSING_MESSAGE_ID` (non-retryable blind resend). |
| `GOWA-011` | Update outbox dan log tidak atomik | Critical | `VERIFIED` | `persist_sent_atomic` & `mark_delivery_failed` membungkus `notification_outbox` + `notification_logs` dalam 1 transaksi DB; failure setelah GOWA sukses dicatat `DB_PERSIST_AFTER_SEND`. |
| `GOWA-012` | Recovery stale `PROCESSING` hanya saat startup | High | `VERIFIED` | `recover_stale_processing_locks` berjalan berkala tiap 30 detik untuk `notification_outbox` dan `whatsapp_webhook_inbox`. |
| `GOWA-013` | Retry harus mempertahankan idempotency key | Critical | `VERIFIED` | Seluruh retry mengirim ulang `event_id` yang sama sebagai header `Idempotency-Key`. |
| `GOWA-014` | Idempotency DB fallback GOWA belum cek recipient | High | `FIXED` | Patch minimal pada `GOWA/src/usecase/send_idempotency.go` menolak mismatch `stored.ChatJID` vs `recipient`. (**Belum di-rebuild/unit-test Go**: Go `1.27.5` tidak tersedia lokal.) |
| `GOWA-015` | `evt.MessageIDs[0]` tanpa cek panjang | Medium | `FIXED` | Patch minimal `if len(evt.MessageIDs) > 0` pada `GOWA/src/infrastructure/whatsapp/event_handler.go`. (**Belum di-rebuild/unit-test Go**.) |
| `GOWA-016` | Overflow `(now_unix - ts).abs()` | Medium | `VERIFIED` | Diganti `now_unix.abs_diff(ts)` (`u64`) + tolak `ts <= 0`; teruji `i64::MAX`, `i64::MIN`, negatif, dan masa depan. |
| `GOWA-017` | Inbox tanpa dead-letter & observability | High | `VERIFIED` | Status `DEAD_LETTER` pada inbox + `IntegrationMetrics` + endpoint `GET /api/v1/integrations/whatsapp/metrics`. |
| `GOWA-018` | Env runtime POS kosong (`MISMATCH`) & `.env.gowa` `644` | High | `VERIFIED` | `.env.gowa` diamankan ke `chmod 600`; runtime `pos-backend` disuntik `GOWA_BASE_URL`, `GOWA_BASIC_AUTH`, `GOWA_WEBHOOK_SECRET` → keduanya **`MATCH`**. |
| `GOWA-019` | Webhook body size & bounds `ids`/`request_id` | Medium | `VERIFIED` | `DefaultBodyLimit::max(256 * 1024)` (`413` teruji), `validate_request_id` (`1..=120` ASCII printable), `MAX_ACK_IDS_PER_EVENT=100`. |
