-- Native SMTP email configuration per outlet (managed via Settings UI or .env fallback)
CREATE TABLE IF NOT EXISTS smtp_settings (
    outlet_id UUID PRIMARY KEY REFERENCES outlets(id) ON DELETE CASCADE,
    enabled BOOLEAN NOT NULL DEFAULT FALSE,
    host VARCHAR(255) NOT NULL DEFAULT '',
    port INT NOT NULL DEFAULT 587 CHECK (port BETWEEN 1 AND 65535),
    tls_mode VARCHAR(16) NOT NULL DEFAULT 'STARTTLS'
        CHECK (tls_mode IN ('STARTTLS', 'TLS', 'NONE')),
    username VARCHAR(255) NOT NULL DEFAULT '',
    password TEXT NOT NULL DEFAULT '',
    from_email VARCHAR(255) NOT NULL DEFAULT '',
    from_name VARCHAR(150) NOT NULL DEFAULT 'Reverside POS',
    updated_by UUID REFERENCES users(id),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
