-- Non-destructive migration for GOWA WhatsApp Sandbox Integration
-- Multi-outlet ready (outlet_id strictly scoped on all tables)
-- No plaintext API secrets or tokens are stored in the database.

-- 1. Outlet-scoped WhatsApp device configuration
CREATE TABLE IF NOT EXISTS whatsapp_device_configs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL UNIQUE REFERENCES outlets(id),
    device_id VARCHAR(80) NOT NULL DEFAULT 'pos-sandbox-1',
    enabled BOOLEAN NOT NULL DEFAULT FALSE,
    sandbox_mode BOOLEAN NOT NULL DEFAULT TRUE,
    config_ref VARCHAR(120) NOT NULL DEFAULT 'env:GOWA_SANDBOX',
    allowed_test_recipients TEXT[] NOT NULL DEFAULT '{}',
    low_stock_recipient VARCHAR(40),
    events_enabled JSONB NOT NULL DEFAULT '{"ORDER_CREATED": true, "PAYMENT_SUCCESS": true, "ORDER_READY": true, "RECEIPT_ISSUED": true, "LOW_STOCK": true}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Seed disabled sandbox config for default outlet (no secret stored!)
INSERT INTO whatsapp_device_configs (outlet_id, device_id, enabled, sandbox_mode, config_ref)
VALUES ('00000000-0000-0000-0000-000000000001', 'pos-sandbox-1', FALSE, TRUE, 'env:GOWA_SANDBOX')
ON CONFLICT (outlet_id) DO NOTHING;

-- 2. Transactional notification outbox (separate from POS core outbox_events)
CREATE TABLE IF NOT EXISTS notification_outbox (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    event_id VARCHAR(160) NOT NULL UNIQUE,
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    event_type VARCHAR(40) NOT NULL
        CHECK (event_type IN ('ORDER_CREATED', 'PAYMENT_SUCCESS', 'ORDER_READY', 'RECEIPT_ISSUED', 'LOW_STOCK')),
    recipient VARCHAR(64) NOT NULL,
    payload JSONB NOT NULL,
    status VARCHAR(24) NOT NULL DEFAULT 'PENDING'
        CHECK (status IN ('PENDING', 'PROCESSING', 'SENT', 'DELIVERED', 'FAILED', 'DEAD_LETTER')),
    attempts INT NOT NULL DEFAULT 0,
    max_attempts INT NOT NULL DEFAULT 5,
    next_attempt_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_error TEXT,
    locked_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    published_at TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_notif_outbox_due
    ON notification_outbox(status, next_attempt_at)
    WHERE status IN ('PENDING', 'FAILED');
CREATE INDEX IF NOT EXISTS idx_notif_outbox_outlet
    ON notification_outbox(outlet_id, created_at DESC);

-- 3. Provider delivery log (status SENT != DELIVERED until webhook ack!)
CREATE TABLE IF NOT EXISTS notification_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outbox_id UUID NOT NULL REFERENCES notification_outbox(id) ON DELETE CASCADE,
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    provider VARCHAR(32) NOT NULL DEFAULT 'GOWA',
    provider_message_id VARCHAR(160),
    recipient VARCHAR(64) NOT NULL,
    message_type VARCHAR(40) NOT NULL,
    delivery_status VARCHAR(24) NOT NULL
        CHECK (delivery_status IN ('PENDING', 'SENT', 'DELIVERED', 'FAILED', 'SKIPPED')),
    error_code VARCHAR(80),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_notif_logs_outlet ON notification_logs(outlet_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_notif_logs_provider_msg ON notification_logs(provider_message_id) WHERE provider_message_id IS NOT NULL;

-- 4. Inbound webhook deduplication inbox (GOWA X-Webhook-Request-Id)
CREATE TABLE IF NOT EXISTS whatsapp_webhook_inbox (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    request_id VARCHAR(120) NOT NULL UNIQUE,
    outlet_id UUID REFERENCES outlets(id),
    device_id VARCHAR(80),
    event_name VARCHAR(80) NOT NULL,
    payload JSONB NOT NULL,
    received_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 5. Least-privilege RBAC permissions for WhatsApp integration
INSERT INTO permissions (code, module, description) VALUES
    ('integration.view', 'integration', 'Melihat status dan riwayat notifikasi integrasi outlet'),
    ('integration.manage', 'integration', 'Mengelola konfigurasi gateway WhatsApp dan retry notifikasi')
ON CONFLICT (code) DO NOTHING;

-- SUPER_ADMIN & OWNER: view + manage
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM roles r JOIN permissions p ON p.code IN ('integration.view', 'integration.manage')
WHERE r.code IN ('SUPER_ADMIN', 'OWNER')
ON CONFLICT DO NOTHING;

-- MANAGER: view only (cannot alter gateway credentials/config)
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM roles r JOIN permissions p ON p.code = 'integration.view'
WHERE r.code = 'MANAGER'
ON CONFLICT DO NOTHING;
