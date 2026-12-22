# GOWA Audit 09 — Webhook End-to-End Audit

**Tanggal Audit:** 2026-12-20  
**Mode:** READ-ONLY + non-destructive negative HTTP probes (tidak mengirim webhook palsu ke state DB aktif)

## 1. Status Tiap Tahap Alur Webhook

| Tahap | Implementasi | Bukti Pengujian Saat Audit Ini | Status |
|---|---|---|---|
| Body size limit (256 KB) | `integrations.rs:27` (`DefaultBodyLimit::max(256 * 1024)`) | Uji live `256 KB + 10 B` → **HTTP `413`** | **VERIFIED** |
| Missing timestamp rejected | `integrations.rs:487-493` | Uji live `POST /webhook` tanpa header → **HTTP `401`** (`Header X-Webhook-Timestamp wajib ada`) | **VERIFIED** |
| Timestamp overflow-safe validation | `gowa.rs:176-187` (`abs_diff`) | Unit test Rust `test_timestamp_overflow_safe` PASS | **VERIFIED (unit)** |
| Dual HMAC verification (`X-Webhook-Signature-256` & `X-Hub-Signature-256`) | `gowa.rs:190-226`, `integrations.rs:505-556` | Unit test Rust `test_gowa_v10_signatures` PASS; format identik dengan GOWA `webhook.go:95,152-160` | **PARTIALLY VERIFIED** |
| Bounded `X-Webhook-Request-Id` | `gowa.rs:83-92`, `integrations.rs:558-568` | Unit test Rust `test_validate_request_id` PASS | **PARTIALLY VERIFIED** |
| ACK `ids` max 100 | `integrations.rs:584-592`, `gowa.rs:864-866` | Diimplementasikan di source; belum ada automated HTTP test | **IMPLEMENTED** |
| Deterministic `device_jid` lookup (no `LIMIT 1`, no wildcard) | `integrations.rs:609-636` | Unique index aktif di DB; 403 untuk unknown device, 409 jika >1 | **PARTIALLY VERIFIED** |
| Durable inbox insert (`RECEIVED`) & replay defense | `integrations.rs:646-666`, `0005` (`request_id` + `event_fingerprint` UNIQUE) | Skema DB terverifikasi; 2 row legacy `PROCESSED` (`rev-req-1`, `rev-req-2`) dari test `c95c674` | **PARTIALLY VERIFIED** |
| Inbox worker (`FOR UPDATE SKIP LOCKED`), retry & `DEAD_LETTER` | `gowa.rs:746-829` | Kode terinspeksi + log `rev-req-1`/`rev-req-2` diproses; transisi `RETRY`→`DEAD_LETTER` belum diuji live | **PARTIALLY VERIFIED** |
| Real GOWA-originated WhatsApp receipt webhook | `event_receipt.go` → `webhook.go` → POS | **0 device paired** di `pos-gowa-sandbox` | **BLOCKED** |

## 2. Catatan Penting: Sintetis vs Real GOWA
- Log `pos-backend` saat ini menunjukkan `rev-req-1` dan `rev-req-2` diproses (`2026-12-20T05:21:28Z`). Itu adalah **pengujian HTTP sintetis bertanda tangan** dari fase remediasi sebelumnya, **bukan** webhook asli yang berasal dari WhatsApp Web melalui GOWA.
- Webhook `device.*` (mis. `device.disconnected` saat sesi terputus sebelum JID tersimpan) berpotensi ditolak HTTP `400` karena `integrations.rs:595` mewajibkan `device_jid`, sedangkan `event_device.go:165` hanya mengirim `device_jid` jika non-empty.
