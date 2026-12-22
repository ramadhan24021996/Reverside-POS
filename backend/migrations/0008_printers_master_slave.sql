-- Additive, non-destructive migration for Master-Slave Printer Hub (Runchise-style)
-- Supports MASTER (cashier/fallback hub) and SLAVE (kitchen/bar/checker) printers per outlet.

CREATE TABLE IF NOT EXISTS printers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    name VARCHAR(80) NOT NULL,
    role VARCHAR(16) NOT NULL CHECK (role IN ('MASTER', 'SLAVE')),
    station_code VARCHAR(24) NOT NULL CHECK (station_code IN ('CASHIER', 'KITCHEN', 'BAR', 'CHECKER')),
    connection_type VARCHAR(16) NOT NULL CHECK (connection_type IN ('LAN', 'USB', 'BLUETOOTH', 'BROWSER')),
    host VARCHAR(120),
    port INT NOT NULL DEFAULT 9100 CHECK (port BETWEEN 1 AND 65535),
    paper_width INT NOT NULL DEFAULT 80 CHECK (paper_width IN (58, 80)),
    auto_cut BOOLEAN NOT NULL DEFAULT true,
    cash_drawer BOOLEAN NOT NULL DEFAULT false,
    fallback_to_master BOOLEAN NOT NULL DEFAULT true,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- At most one active MASTER printer per outlet
CREATE UNIQUE INDEX IF NOT EXISTS idx_printers_one_active_master
    ON printers(outlet_id)
    WHERE role = 'MASTER' AND is_active = true;

CREATE INDEX IF NOT EXISTS idx_printers_outlet_station
    ON printers(outlet_id, station_code, is_active);

CREATE TABLE IF NOT EXISTS print_jobs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    printer_id UUID REFERENCES printers(id) ON DELETE SET NULL,
    target_role VARCHAR(16) NOT NULL,
    station_code VARCHAR(24) NOT NULL,
    job_type VARCHAR(24) NOT NULL CHECK (job_type IN ('RECEIPT', 'TICKET', 'SHIFT', 'TEST')),
    payload JSONB NOT NULL DEFAULT '{}'::jsonb,
    status VARCHAR(24) NOT NULL CHECK (status IN ('QUEUED', 'SENT', 'FAILED', 'FALLBACK_MASTER')),
    last_error TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    processed_at TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS idx_print_jobs_outlet_created
    ON print_jobs(outlet_id, created_at DESC);
