-- Non-destructive migration for reliable transactional outbox (FINDING-004)
-- Supports PENDING -> PUBLISHED / RETRY / DEAD_LETTER with bounded retries

ALTER TABLE outbox_events
    ADD COLUMN IF NOT EXISTS attempts INT NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS max_attempts INT NOT NULL DEFAULT 5,
    ADD COLUMN IF NOT EXISTS last_error TEXT,
    ADD COLUMN IF NOT EXISTS next_retry_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    ADD COLUMN IF NOT EXISTS locked_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS correlation_id VARCHAR(120);

CREATE INDEX IF NOT EXISTS idx_outbox_pending
    ON outbox_events(status, next_retry_at)
    WHERE status IN ('PENDING', 'RETRY');
