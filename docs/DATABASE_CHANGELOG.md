# DATABASE_CHANGELOG.md

## Migration `0005_gowa_review_remediation.sql` (Additive & Non-Destruktif)
- **Backup pra-migration:** `scratch/backups/review-pre/pos_pre_review_20261220.dump` (`163K`, custom format `pg_dump -Fc`).
- **Pre-check data:** `whatsapp_device_configs=1` (0 duplikat `device_id`), `notification_outbox=5`, `notification_logs=9`, `whatsapp_webhook_inbox=2`.
- **Migration lama `0001`..`0004`:** tidak diubah.

### Perubahan Schema
1. **`whatsapp_device_configs`**
   - Tambah `device_jid VARCHAR(160)`
   - Unique index `idx_wa_device_configs_device_id_unique(device_id)`
   - Partial unique index `idx_wa_device_configs_device_jid_unique(device_jid) WHERE device_jid IS NOT NULL AND device_jid <> ''`
2. **`whatsapp_webhook_inbox`**
   - Tambah: `processing_status` (`RECEIVED | PROCESSING | PROCESSED | RETRY | DEAD_LETTER`, default `RECEIVED`), `attempts`, `max_attempts`, `locked_at`, `processed_at`, `next_attempt_at`, `last_error`, `event_fingerprint`, `receipt_type`, `updated_at`.
   - Index `idx_wa_inbox_due(processing_status, next_attempt_at) WHERE processing_status IN ('RECEIVED', 'RETRY')`
   - Unique index `idx_wa_inbox_fingerprint_unique(event_fingerprint) WHERE event_fingerprint IS NOT NULL AND event_fingerprint <> ''`
   - Data backfill aman: baris legacy yang sudah pernah masuk ditandai `PROCESSED` agar worker baru tidak memproses ulang.
3. **`notification_outbox` & `notification_logs`**
   - Tambah kolom audit & receipt metadata: `device_id`, `last_receipt_type`/`receipt_type`, `delivered_at`, `read_at`, `played_at`.
   - Constraint `status` dan `delivery_status` **tidak** diubah secara sepihak.

### Rollback Procedure
- Restore full backup bila diperlukan: `pg_restore --clean --if-exists -U pos_user -d pos_cafe_resto pos_pre_review_20261220.dump`.
- Karena seluruh kolom baru bersifat additive (nullable atau ber-default), kode lama (`fa8e47a`) juga tetap kompatibel dengan schema baru.
