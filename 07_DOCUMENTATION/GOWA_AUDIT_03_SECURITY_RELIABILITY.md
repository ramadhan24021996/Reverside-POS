# GOWA Audit 03 — Source Code & GOWA-001..019 Security/Reliability Audit

**Tanggal Audit:** 2026-12-20  
**Mode:** READ-ONLY  

Status dibedakan tegas: `IMPLEMENTED` / `VERIFIED` / `PARTIALLY VERIFIED` / `NOT VERIFIED` / `FAILED` / `BLOCKED`.

## 1. Matriks Audit GOWA-001 sampai GOWA-019

| ID | Finding | Source File | Implemented | Verified | Evidence |
|---|---|---|---|---|---|
| GOWA-001 | Device JID normalization (strip `:N`, lowercase server) | `backend/src/services/gowa.rs:69-80` | YES | PARTIALLY VERIFIED | Unit test `test_normalize_device_jid` (L1204-1215) ada; hasil runtime Rust diverifikasi di `GOWA_AUDIT_06` |
| GOWA-002 | Deterministic unique `device_id` & `device_jid`, no `LIMIT 1` / wildcard outlet | `0005_gowa_review_remediation.sql:10-15`, `integrations.rs:609-636`, `gowa.rs:845-846` | YES | PARTIALLY VERIFIED | Constraint DB terverifikasi (`\d+ whatsapp_device_configs`), `mapping.is_empty()` → 403, `mapping.len() > 1` → 409; **multi-outlet live test belum dijalankan** karena hanya 1 outlet aktif |
| GOWA-003 | Unknown device rejection & cross-outlet isolation | `integrations.rs:616-632`, `gowa.rs:885-886, 906-907, 928-929` | YES | PARTIALLY VERIFIED | Query ACK scoped `outlet_id + device_id`; tidak ada `NULL` wildcard. Uji 2-outlet belum tersedia di sandbox |
| GOWA-004 | Receipt classification (`delivered`, `read`, `read-self`, `played`, `unknown`) & timestamps | `gowa.rs:114-142, 876-998`, `0005_gowa_review_remediation.sql:48-60` | YES | PARTIALLY VERIFIED | Unit test `test_receipt_type_classification`. **Temuan minor:** `read`/`read-self` menimpa `receipt_type` / `last_receipt_type` tanpa guard agar tidak menimpa `'played'` (L901, L966) |
| GOWA-005 | Durable webhook inbox states (`RECEIVED`, `PROCESSING`, `PROCESSED`, `RETRY`, `DEAD_LETTER`) | `0005_gowa_review_remediation.sql:18-33`, `gowa.rs:746-829, 1012-1029` | YES | PARTIALLY VERIFIED | CHECK constraint & index `idx_wa_inbox_due` aktif di DB; 2 row `PROCESSED` terverifikasi; **simulasi transisi `RETRY`→`DEAD_LETTER` pada inbox belum diuji live** |
| GOWA-006 | Inbox worker `FOR UPDATE SKIP LOCKED` & atomic commit | `gowa.rs:750-776, 831-1033` | YES | PARTIALLY VERIFIED | Query atomic transaction + locking ada; concurrency multi-worker belum di-load-test |
| GOWA-007 | Dual replay defense (`request_id` + SHA-256 `event_fingerprint`) | `gowa.rs:95-110`, `integrations.rs:640-666`, `0005_gowa_review_remediation.sql:35-37` | YES | PARTIALLY VERIFIED | Partial unique index `idx_wa_inbox_fingerprint_unique` aktif di DB; 2 row lama pre-`0005` memiliki `event_fingerprint=NULL` |
| GOWA-008 | Dual HMAC-SHA256 (`X-Webhook-Signature-256` & `X-Hub-Signature-256`) constant-time | `gowa.rs:190-226`, `integrations.rs:505-556`, GOWA `webhook.go:95, 152-160` | YES | PARTIALLY VERIFIED | Kontrak header **100% cocok** dengan GOWA `webhook.go`. `mac.verify_slice()` constant-time (`hmac` crate). Uji live unauth mengembalikan `401` |
| GOWA-009 | Strict `results.message_id` check (bukan `results.status` teks manusia) | `gowa.rs:230-241, 484-489`, GOWA `domains/send/send.go:3-11` | YES | PARTIALLY VERIFIED | Unit test `test_parse_gowa_send_response_requires_message_id` ada; live send **BLOCKED** (device belum paired) |
| GOWA-010 | Missing `message_id` tidak dianggap `SENT` / sukses | `gowa.rs:484-489` | YES | PARTIALLY VERIFIED | Mengembalikan `MISSING_MESSAGE_ID` dengan `retryable: false` → `DEAD_LETTER` |
| GOWA-011 | Atomic persist `notification_outbox` + `notification_logs` | `gowa.rs:533-578, 1035-1132` | YES | PARTIALLY VERIFIED | `persist_sent_atomic`, `mark_delivery_skipped`, `mark_delivery_failed` semua memakai `pool.begin()` → `tx.commit()`. Kasus ekstrem DB gagal pasca-GOWA 200 ditangani log `CRITICAL` + retry `event_id` sama |
| GOWA-012 | Periodic stale `PROCESSING` lock recovery (outbox & inbox) | `gowa.rs:499-530, 1161-1170` | YES | NOT VERIFIED | Dijalankan setiap 30 detik (threshold >2 menit); belum ada uji injeksi stale lock pada DB audit |
| GOWA-013 | Stable `event_id` sebagai `Idempotency-Key` lintas retry | `gowa.rs:674`, `pos_hub.rs:177, 361, 618, 635`, `inventory.rs:127` | YES | PARTIALLY VERIFIED | `event_id` deterministik per entity (`ORDER_CREATED:{order_id}`, `LOW_STOCK:{id}:{YYYYMMDD}`, dll.). Live retry ke GOWA **BLOCKED** |
| GOWA-014 | Reject reuse `Idempotency-Key` untuk penerima berbeda setelah eviction/restart | GOWA `src/usecase/send_idempotency.go:131-155` | YES (source + image newer) | PARTIALLY VERIFIED | Source L150 menolak mismatch `stored.ChatJID` vs `recipient.String()` & `ToNonAD().String()`. Image `pos-gowa_sandbox` dibuat `12:27:45` > mtime `12:19:04`. **Namun `send_idempotency_test.go` belum punya unit test khusus kasus mismatch pasca-eviction/restart** |
| GOWA-015 | Empty `evt.MessageIDs` guard di `handleReceipt` | GOWA `src/infrastructure/whatsapp/event_handler.go:392-396` | YES (source + image newer) | PARTIALLY VERIFIED | Guard `if len(evt.MessageIDs) > 0` ada di source dan lebih lama dari build image `12:27:45`. **Belum ada unit test Go khusus `handleReceipt` dengan `MessageIDs` kosong** |
| GOWA-016 | Overflow-safe timestamp validation | `gowa.rs:176-187` | YES | PARTIALLY VERIFIED | Memakai `now_unix.abs_diff(ts)` (u64) + tolak `ts <= 0`. Unit test `test_timestamp_overflow_safe` mencakup `i64::MAX` & `i64::MIN` |
| GOWA-017 | Integration metrics & observability | `gowa.rs:32-52`, `integrations.rs:250-280` | YES | PARTIALLY VERIFIED | Endpoint `/api/v1/integrations/whatsapp/metrics` terpasang, RBAC `integration.view`, unauth → `401` |
| GOWA-018 | Secret hardening & config hygiene | `.env.gowa` (`600`), `.gitignore`, `config.rs:38-71` | PARTIALLY | PARTIALLY VERIFIED | `.env.gowa` mode `600`, tidak ada secret di DB/UI/log. **Gap:** `Config::validate()` di `config.rs` belum mewajibkan `GOWA_WEBHOOK_SECRET` min 24 char saat `APP_ENV=production` & `GOWA_BASE_URL` terisi |
| GOWA-019 | Bounded `X-Webhook-Request-Id`, webhook body limit 256 KB, ACK `ids` max 100 | `gowa.rs:26-28, 83-92`, `integrations.rs:27, 558-592` | YES | **VERIFIED (body limit)** / PARTIALLY VERIFIED | Uji live payload `256 KB + 10 byte` mengembalikan **HTTP `413`**! Request ID & ACK batch limit diimplementasikan |

## 2. Temuan Source Code Baru yang Ditemukan dalam Audit Ini

1. **[MEDIUM] `device.*` Webhook Contract Gap** (`event_device.go:165-167` vs `integrations.rs:595-601`): GOWA hanya menyertakan `device_jid` jika `instance.JID() != ""`. Event `device.disconnected` / `device.paired` sebelum JID tersimpan hanya membawa `device_id`, sehingga akan ditolak HTTP `400` oleh POS. Selain itu `apply_inbox_event_tx` saat ini hanya memproses `message.ack` dan menandai event lain langsung `PROCESSED` tanpa aksi state.
2. **[LOW] Receipt Precedence Overwrite** (`gowa.rs:901, 966`): Jika receipt `read` / `read-self` datang terlambat setelah `played`, `receipt_type` / `last_receipt_type` akan berubah dari `'played'` ke `'read'`. (`played_at` dan `delivery_status='DELIVERED'` tetap aman.)
3. **[LOW] `device_id` Path Interpolation Tanpa Allowlist** (`integrations.rs:164`, `gowa.rs:401`): `req.device_id` di-`trim()` saja lalu disisipkan ke `format!("{}/devices/{}/status", self.base_url, device_id)`. Disarankan validasi ketat `^[A-Za-z0-9._-]{1,80}$`.
4. **[LOW] `low_stock_recipient` Invalid Silent Ignore** (`integrations.rs:132-136`): String nomor invalid dievaluasi menjadi `None` via `.and_then(normalize_phone)` tanpa HTTP `400`.
5. **[LOW] `max_attempts` Hardcoded `5` di Caller** (`pos_hub.rs:190, 374, 631, 649`, `inventory.rs:142`): Tidak memakai `config.gowa_max_attempts` (berbeda dari `integrations.rs:314`).
6. **[LOW] Graceful Shutdown POS** (`backend/src/main.rs:127-131`): Hanya menangkap `ctrl_c()` (SIGINT), belum menangkap `SIGTERM` dari Docker stop, dan tidak `await` `JoinHandle` worker.
7. **[LOW] Cache-hit JID comparison** (`send_idempotency.go:133`): Di jalur in-memory cache, `rec.recipient != recipient.String()` tidak memakai `.ToNonAD()` seperti jalur DB L150 (konsisten hanya bila caller menormalisasi format JID sama).
8. **[INFORMATIONAL] `Config::validate()` tidak memeriksa secret GOWA di production** (`config.rs:38-71`).
