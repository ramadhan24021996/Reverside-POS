-- Additive, non-destructive remediation migration for GOWA audit (GOWA-001..GOWA-017)
-- Existing migrations (0001..0004) are NOT modified.
-- All pre-checks confirmed: 0 duplicate device_id rows in whatsapp_device_configs.

-- 1. Device identity integrity (GOWA-001, GOWA-002, GOWA-003)
ALTER TABLE whatsapp_device_configs
    ADD COLUMN IF NOT EXISTS device_jid VARCHAR(160);

-- Ensure deterministic unique mapping per device_id and per normalized device_jid
CREATE UNIQUE INDEX IF NOT EXISTS idx_wa_device_configs_device_id_unique
    ON whatsapp_device_configs(device_id);

CREATE UNIQUE INDEX IF NOT EXISTS idx_wa_device_configs_device_jid_unique
    ON whatsapp_device_configs(device_jid)
    WHERE device_jid IS NOT NULL AND device_jid <> '';

-- 2. Durable webhook inbox reliability & replay fingerprinting (GOWA-005, GOWA-006, GOWA-007, GOWA-017)
ALTER TABLE whatsapp_webhook_inbox
    ADD COLUMN IF NOT EXISTS processing_status VARCHAR(24) NOT NULL DEFAULT 'RECEIVED'
        CHECK (processing_status IN ('RECEIVED', 'PROCESSING', 'PROCESSED', 'RETRY', 'DEAD_LETTER')),
    ADD COLUMN IF NOT EXISTS attempts INT NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS max_attempts INT NOT NULL DEFAULT 5,
    ADD COLUMN IF NOT EXISTS locked_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS processed_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS next_attempt_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    ADD COLUMN IF NOT EXISTS last_error TEXT,
    ADD COLUMN IF NOT EXISTS event_fingerprint VARCHAR(64),
    ADD COLUMN IF NOT EXISTS receipt_type VARCHAR(32),
    ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();

CREATE INDEX IF NOT EXISTS idx_wa_inbox_due
    ON whatsapp_webhook_inbox(processing_status, next_attempt_at)
    WHERE processing_status IN ('RECEIVED', 'RETRY');

CREATE UNIQUE INDEX IF NOT EXISTS idx_wa_inbox_fingerprint_unique
    ON whatsapp_webhook_inbox(event_fingerprint)
    WHERE event_fingerprint IS NOT NULL AND event_fingerprint <> '';

-- Mark previously ingested legacy rows as PROCESSED so the new inbox worker does not re-apply them
UPDATE whatsapp_webhook_inbox
SET processing_status = 'PROCESSED',
    processed_at = COALESCE(processed_at, received_at)
WHERE processed_at IS NULL AND processing_status = 'RECEIVED';

-- 3. Observability & non-breaking receipt metadata (GOWA-004, §7.2, §15)
-- Note: delivery_status/status enum constraints are NOT altered unilaterally;
-- read/read-self/played receipts are tracked explicitly via metadata columns.
ALTER TABLE notification_outbox
    ADD COLUMN IF NOT EXISTS device_id VARCHAR(80),
    ADD COLUMN IF NOT EXISTS last_receipt_type VARCHAR(32),
    ADD COLUMN IF NOT EXISTS delivered_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS read_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS played_at TIMESTAMPTZ;

ALTER TABLE notification_logs
    ADD COLUMN IF NOT EXISTS device_id VARCHAR(80),
    ADD COLUMN IF NOT EXISTS receipt_type VARCHAR(32),
    ADD COLUMN IF NOT EXISTS delivered_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS read_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS played_at TIMESTAMPTZ;
