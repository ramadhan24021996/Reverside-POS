# 09 — Notification Event Catalog

Semua event ditulis secara transaksional ke `notification_outbox` (dalam transaksi PostgreSQL yang sama dengan fakta bisnis). Tidak ada notifikasi yang dikirim untuk transaksi yang rollback.

| Event Type | Trigger Sumber | Format `event_id` (Idempotency Key) | Penerima | Catatan |
|---|---|---|---|---|
| `ORDER_CREATED` | `pos_hub.rs::submit_order_and_route_tx` | `ORDER_CREATED:{order_id}` | `customers.phone` | Hanya bila customer terlampir & punya telepon |
| `ORDER_READY` | `pos_hub.rs::sync_order_prep_status_tx` | `ORDER_READY:{order_id}` | `customers.phone` | Hanya saat semua item aktif `READY` |
| `PAYMENT_SUCCESS` | `pos_hub.rs::finalize_verified_payment_tx` | `PAYMENT_SUCCESS:{payment_id}` | `customers.phone` | Hanya setelah pembayaran terverifikasi |
| `RECEIPT_ISSUED` | `pos_hub.rs::finalize_verified_payment_tx` | `RECEIPT_ISSUED:{receipt_id}` | `customers.phone` | Menyertakan nomor struk unik |
| `LOW_STOCK` | `inventory.rs::apply_movement_tx` | `LOW_STOCK:{ingredient_id}:{YYYYMMDD}` | `whatsapp_device_configs.low_stock_recipient` | Maks 1 alert per bahan per hari |

## Siklus Status `notification_outbox`
- `PENDING`: baru masuk antrian dalam transaksi POS, menunggu worker.
- `PROCESSING`: diklaim atomik (`FOR UPDATE SKIP LOCKED`) dengan `locked_at`.
- `SENT`: GOWA menerima `POST /send/message` (`200 SUCCESS`). **Belum** berarti dibaca/diterima ponsel.
- `DELIVERED`: webhook `message.ack` terverifikasi dari GOWA telah diterima.
- `FAILED`: percobaan gagal sementara; dijadwalkan ulang via exponential backoff + jitter.
- `DEAD_LETTER`: melewati `max_attempts`, atau dilewati karena `DISABLED` / `SANDBOX_NOT_WHITELISTED`. Dapat di-retry manual oleh Owner/Super Admin.
