# REMEDIATION_REPORT.md

## 1. Root Cause Utama
1. **Contract mismatch `device_jid` vs `device_id` (`GOWA-001`):** GOWA `event_receipt.go:80` mengirim `body["device_jid"]`, sementara POS membaca `device_id`.
2. **Risk cross-outlet ACK (`GOWA-002`, `GOWA-003`):** lookup `LIMIT 1` tanpa `UNIQUE` dan fallback wildcard `outlet_id IS NULL`.
3. **Hilangnya event ACK & non-atomic writes (`GOWA-005`, `GOWA-006`, `GOWA-011`):** inbox insert dan ACK update berada di luar transaksi; outbox dan notification log diupdate terpisah.
4. **Kelemahan validasi webhook & response GOWA (`GOWA-008`, `GOWA-009`, `GOWA-010`, `GOWA-016`, `GOWA-019`):** body signature opsional, overflow timestamp `abs()`, teks status manusia dianggap enum, `message_id` opsional, tanpa batas ukuran body.
5. **Bug sisi GOWA (`GOWA-014`, `GOWA-015`):** DB fallback `send_idempotency.go` tidak memeriksa `stored.ChatJID` terhadap `recipient`; `event_handler.go:392` mengakses `evt.MessageIDs[0]` tanpa length check.
6. **Runtime drift (`GOWA-018`):** `pos-backend` tidak menerima env GOWA dari `.env.gowa` (`MISMATCH`) dan file `.env.gowa` berpermission `644`.

## 2. File yang Berubah / Ditambahkan
- **POS:**
  - `backend/migrations/0005_gowa_review_remediation.sql` (baru, additive)
  - `backend/src/services/gowa.rs` (refactor hardening penuh + 9 unit tests)
  - `backend/src/routes/integrations.rs` (dual HMAC, body limit, `device_jid`, durable inbox, `/metrics`)
  - `backend/src/lib.rs`, `backend/src/main.rs` (integrasi `IntegrationMetrics`)
  - `frontend/src/components/pages/WhatsAppIntegrationPage.tsx` (input pemetaan `device_jid`)
- **GOWA (di `/home/rama/Documents/GOWA/go-whatsapp-web-multidevice-main`, dengan backup pra-edit):**
  - `src/infrastructure/whatsapp/event_handler.go` (guard `len(evt.MessageIDs) > 0`)
  - `src/usecase/send_idempotency.go` (validasi `stored.ChatJID` vs `recipient`)
- **Host security:** `chmod 600 /home/rama/Documents/POS/.env.gowa`.
- **Tidak diubah:** `docker-compose.yml` & `docker-compose.gowa.sandbox.yml` (perubahan lokal pengguna `pos_gowa_internal` external dipertahankan utuh).

## 3. Risiko Tersisa
- Container `pos-gowa-sandbox` belum di-rebuild ulang setelah patch `GOWA-014`/`GOWA-015` agar sesi aktif tidak terputus; rebuild terjadwal diperlukan saat maintenance window dengan Go `1.27.5` tersedia.
- Perubahan protokol signature `ts.request_id.body` belum diterapkan ke GOWA demi menjaga kompatibilitas upstream `v10.7.0`; dimitigasi dengan `UNIQUE(request_id)` + `UNIQUE(event_fingerprint)` + `timestamp window`.
- Pengiriman pesan WhatsApp nyata ke nomor asli belum dilakukan (masih mode sandbox).
- Untuk persistence env permanen pada restart manual `docker compose up`, pastikan operator menjalankan Compose dengan env dari `.env.gowa` (atau menambahkan `env_file` terkelola aman tanpa commit secret).
