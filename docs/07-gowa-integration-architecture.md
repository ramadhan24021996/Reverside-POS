# 07 — GOWA Integration Architecture (Sandbox)

- **Status:** `SANDBOX` (tidak aktif untuk produksi)
- **Target GOWA:** `go-whatsapp-web-multidevice` `v10.7.0` (MIT License)
- **Tanggal:** 20 Desember 2026

## 1. Diagram Arsitektur Terisolasi
```text
                    [POS Frontend — React Atomic Design]
                                    |
                          Nginx (Security Headers)
                                    |
                     [POS Backend — Rust + Axum]
                      /        |             \
           POS PostgreSQL   Outbox       Webhook Receiver
             (pos_internal)  Worker      (/integrations/whatsapp/webhook)
                              |               ^
                     [pos_gowa_internal]      | (HMAC + Timestamp + Request-Id)
                              |               |
                    [GOWA v10.7.0 Sandbox Container]
                      (No host port published!)
                              |
                   GOWA SQLite & Media Volumes
                 (Terpisah penuh dari POS DB)
```

## 2. Batas Tanggung Jawab
- **POS Cafe & Resto:** sumber kebenaran tunggal untuk order, harga, pajak, pembayaran, KDS/BDS, inventori, struk, pelanggan, dan *consent* komunikasi.
- **Notification Outbox & Worker (`backend/src/services/gowa.rs`):** menyimpan event dalam transaksi PostgreSQL yang sama (`notification_outbox`), memproses asinkron dengan `reqwest` timeout, exponential backoff + jitter, max retry, `DEAD_LETTER`, stale-lock recovery saat restart, dan graceful shutdown.
- **GOWA (`docker-compose.gowa.sandbox.yml`):** hanya menangani transport REST API & webhook WhatsApp. **Tidak** memiliki akses ke PostgreSQL POS dan **tidak** boleh diubah source code-nya.

## 3. Prinsip Isolasi Kegagalan
1. Transaksi order/payment/KDS/inventori hanya melakukan `INSERT ... ON CONFLICT (event_id) DO NOTHING` ke `notification_outbox`.
2. Jika GOWA offline, timeout, atau mengembalikan `429`/`5xx`, transaksi POS tetap **sukses** dan event masuk antrian retry terbatas hingga `DEAD_LETTER`.
3. `sandbox_mode = TRUE` dikunci pada level backend API (`PUT /integrations/whatsapp/config` menolak `sandbox_mode: false`).
4. Status `SENT` berarti GOWA menerima request; status hanya naik menjadi `DELIVERED` setelah webhook `message.ack` terverifikasi diterima.

## 4. Multi-Outlet Isolation
Seluruh tabel (`whatsapp_device_configs`, `notification_outbox`, `notification_logs`, `whatsapp_webhook_inbox`) menyertakan `outlet_id`. Semua endpoint `/api/v1/integrations/whatsapp/*` memfilter ketat berdasarkan `auth.outlet_id` sehingga satu outlet tidak dapat melihat, mengubah, atau mengulang notifikasi outlet lain.
