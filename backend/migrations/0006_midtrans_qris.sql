-- Additive, non-destructive migration for Midtrans QRIS Dynamic Integration (Phase 3)
-- Compatible with all existing 0001..0005 rows (CASH, SANDBOX_ADAPTER).
-- Do NOT drop or rewrite existing payment data.

-- 1. Extend payments status CHECK constraint to include EXPIRED
ALTER TABLE payments DROP CONSTRAINT IF EXISTS payments_status_check;
ALTER TABLE payments ADD CONSTRAINT payments_status_check
    CHECK (status IN (
        'INITIATED',
        'PENDING',
        'SUCCEEDED',
        'FAILED',
        'EXPIRED',
        'CANCELLED',
        'REFUND_PENDING',
        'PARTIALLY_REFUNDED',
        'REFUNDED'
    ));

-- 2. Additive Midtrans / PSP tracking columns on payments
ALTER TABLE payments
    ADD COLUMN IF NOT EXISTS provider_order_id VARCHAR(120),
    ADD COLUMN IF NOT EXISTS provider_transaction_id VARCHAR(120),
    ADD COLUMN IF NOT EXISTS provider_status VARCHAR(40),
    ADD COLUMN IF NOT EXISTS environment VARCHAR(16) NOT NULL DEFAULT 'sandbox'
        CHECK (environment IN ('internal', 'sandbox', 'production')),
    ADD COLUMN IF NOT EXISTS currency VARCHAR(8) NOT NULL DEFAULT 'IDR',
    ADD COLUMN IF NOT EXISTS qr_code_url TEXT,
    ADD COLUMN IF NOT EXISTS qr_string TEXT,
    ADD COLUMN IF NOT EXISTS expires_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS paid_at TIMESTAMPTZ;

CREATE UNIQUE INDEX IF NOT EXISTS idx_payments_provider_order_id
    ON payments(provider_order_id)
    WHERE provider_order_id IS NOT NULL AND provider_order_id <> '';

CREATE INDEX IF NOT EXISTS idx_payments_outlet_order
    ON payments(outlet_id, order_id, created_at DESC);

CREATE INDEX IF NOT EXISTS idx_payments_pending_expiry
    ON payments(status, expires_at)
    WHERE status = 'PENDING' AND expires_at IS NOT NULL;

-- 3. Durable payment webhook event deduplication & audit table
CREATE TABLE IF NOT EXISTS payment_webhook_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    provider VARCHAR(40) NOT NULL,
    provider_event_ref VARCHAR(160) NOT NULL,
    provider_order_id VARCHAR(120),
    payment_id UUID REFERENCES payments(id),
    outlet_id UUID REFERENCES outlets(id),
    payload_hash VARCHAR(64) NOT NULL,
    payload JSONB NOT NULL,
    signature_valid BOOLEAN NOT NULL,
    processing_status VARCHAR(24) NOT NULL DEFAULT 'RECEIVED'
        CHECK (processing_status IN ('RECEIVED', 'PROCESSED', 'IGNORED', 'FAILED', 'RECONCILE')),
    error_message TEXT,
    received_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    processed_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_payment_webhook_events_ref
    ON payment_webhook_events(provider, provider_event_ref);

CREATE UNIQUE INDEX IF NOT EXISTS idx_payment_webhook_events_hash
    ON payment_webhook_events(provider, payload_hash);

CREATE INDEX IF NOT EXISTS idx_payment_webhook_events_outlet
    ON payment_webhook_events(outlet_id, received_at DESC)
    WHERE outlet_id IS NOT NULL;

-- 4. Payment reconciliation & terminal-conflict audit log
CREATE TABLE IF NOT EXISTS payment_reconciliation_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    payment_id UUID NOT NULL REFERENCES payments(id),
    provider VARCHAR(40) NOT NULL,
    provider_transaction_id VARCHAR(120),
    local_status VARCHAR(24) NOT NULL,
    provider_status VARCHAR(40) NOT NULL,
    reconciliation_result VARCHAR(40) NOT NULL
        CHECK (reconciliation_result IN ('MATCHED', 'UPDATED', 'AMOUNT_MISMATCH', 'TERMINAL_CONFLICT', 'ERROR')),
    details TEXT,
    actor_username VARCHAR(64),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_payment_reconciliation_outlet
    ON payment_reconciliation_logs(outlet_id, created_at DESC);
