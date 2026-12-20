-- POS Cafe & Resto Management System — Initial Schema
-- Multi-outlet ready (outlet_id on operational tables)
-- Exact numeric precision for money (NUMERIC(14,2)) and stock quantities (NUMERIC(14,4))

CREATE EXTENSION IF NOT EXISTS "pgcrypto";

-- ============================================================
-- 1. OUTLET & SETTINGS
-- ============================================================
CREATE TABLE outlets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code VARCHAR(32) NOT NULL UNIQUE,
    name VARCHAR(150) NOT NULL,
    address TEXT,
    phone VARCHAR(40),
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE outlet_settings (
    outlet_id UUID PRIMARY KEY REFERENCES outlets(id),
    timezone VARCHAR(64) NOT NULL DEFAULT 'Asia/Jakarta',
    currency VARCHAR(8) NOT NULL DEFAULT 'IDR',
    business_day_cutoff VARCHAR(8) NOT NULL DEFAULT '00:00',
    tax_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    tax_rate NUMERIC(6,4) NOT NULL DEFAULT 0.1100,
    service_charge_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    service_charge_rate NUMERIC(6,4) NOT NULL DEFAULT 0.0500,
    stock_deduction_trigger VARCHAR(32) NOT NULL DEFAULT 'PAYMENT_SUCCEEDED'
        CHECK (stock_deduction_trigger IN ('PAYMENT_SUCCEEDED', 'ORDER_SUBMITTED')),
    negative_stock_policy VARCHAR(16) NOT NULL DEFAULT 'WARN'
        CHECK (negative_stock_policy IN ('WARN', 'BLOCK', 'ALLOW')),
    loyalty_earn_amount_per_point NUMERIC(14,2) NOT NULL DEFAULT 10000.00,
    loyalty_redeem_value_per_point NUMERIC(14,2) NOT NULL DEFAULT 100.00,
    receipt_footer TEXT DEFAULT 'Terima kasih atas kunjungan Anda!',
    payment_provider_mode VARCHAR(16) NOT NULL DEFAULT 'SANDBOX'
        CHECK (payment_provider_mode IN ('SANDBOX', 'LIVE')),
    shift_variance_approval_threshold NUMERIC(14,2) NOT NULL DEFAULT 20000.00,
    updated_by UUID,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ============================================================
-- 2. IDENTITY, RBAC & SESSIONS
-- ============================================================
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    username VARCHAR(64) NOT NULL UNIQUE,
    email VARCHAR(150) UNIQUE,
    full_name VARCHAR(150) NOT NULL,
    password_hash TEXT NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    last_login_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE roles (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code VARCHAR(40) NOT NULL UNIQUE,
    name VARCHAR(80) NOT NULL,
    description TEXT,
    is_system BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE permissions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code VARCHAR(80) NOT NULL UNIQUE,
    module VARCHAR(40) NOT NULL,
    description TEXT NOT NULL
);

CREATE TABLE user_roles (
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role_id UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    assigned_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (user_id, role_id)
);

CREATE TABLE role_permissions (
    role_id UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    permission_id UUID NOT NULL REFERENCES permissions(id) ON DELETE CASCADE,
    PRIMARY KEY (role_id, permission_id)
);

CREATE TABLE sessions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token_hash VARCHAR(128) NOT NULL UNIQUE,
    expires_at TIMESTAMPTZ NOT NULL,
    revoked_at TIMESTAMPTZ,
    ip_address VARCHAR(64),
    user_agent TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_seen_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_sessions_user ON sessions(user_id);

CREATE TABLE employees (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    user_id UUID UNIQUE REFERENCES users(id),
    employee_code VARCHAR(32) NOT NULL UNIQUE,
    full_name VARCHAR(150) NOT NULL,
    position VARCHAR(64) NOT NULL,
    phone VARCHAR(40),
    employment_status VARCHAR(24) NOT NULL DEFAULT 'ACTIVE'
        CHECK (employment_status IN ('ACTIVE', 'INACTIVE', 'TERMINATED')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ============================================================
-- 3. CUSTOMERS & LOYALTY
-- ============================================================
CREATE TABLE customers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    display_name VARCHAR(150) NOT NULL,
    phone VARCHAR(40),
    email VARCHAR(150),
    notes TEXT,
    consent_marketing BOOLEAN NOT NULL DEFAULT FALSE,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE UNIQUE INDEX idx_customers_phone_unique ON customers(outlet_id, phone) WHERE phone IS NOT NULL AND phone <> '';

CREATE TABLE members (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    customer_id UUID NOT NULL UNIQUE REFERENCES customers(id),
    member_code VARCHAR(40) NOT NULL UNIQUE,
    tier VARCHAR(24) NOT NULL DEFAULT 'REGULAR'
        CHECK (tier IN ('REGULAR', 'SILVER', 'GOLD', 'PLATINUM')),
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    joined_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE points_ledger (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    member_id UUID NOT NULL REFERENCES members(id),
    entry_type VARCHAR(24) NOT NULL
        CHECK (entry_type IN ('EARN', 'REDEEM', 'REVERSE', 'ADJUST')),
    points_delta INT NOT NULL,
    order_id UUID,
    source_ref VARCHAR(160) NOT NULL UNIQUE,
    reason TEXT,
    created_by UUID REFERENCES users(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_points_ledger_member ON points_ledger(member_id);

-- ============================================================
-- 4. STATIONS, DINING AREAS & TABLES
-- ============================================================
CREATE TABLE stations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    code VARCHAR(24) NOT NULL UNIQUE,
    name VARCHAR(80) NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE
);

CREATE TABLE dining_areas (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    name VARCHAR(80) NOT NULL,
    sort_order INT NOT NULL DEFAULT 0,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE dining_tables (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    area_id UUID NOT NULL REFERENCES dining_areas(id),
    table_code VARCHAR(24) NOT NULL,
    capacity INT NOT NULL DEFAULT 4 CHECK (capacity > 0),
    status VARCHAR(24) NOT NULL DEFAULT 'AVAILABLE'
        CHECK (status IN ('AVAILABLE', 'OCCUPIED', 'RESERVED', 'CLEANING', 'OUT_OF_SERVICE')),
    assigned_waiter_id UUID REFERENCES users(id),
    active_order_id UUID,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (outlet_id, table_code)
);

-- ============================================================
-- 5. CATALOG: CATEGORIES, PRODUCTS, MODIFIERS
-- ============================================================
CREATE TABLE categories (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    name VARCHAR(100) NOT NULL,
    description TEXT,
    sort_order INT NOT NULL DEFAULT 0,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE products (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    category_id UUID NOT NULL REFERENCES categories(id),
    station_code VARCHAR(24) NOT NULL REFERENCES stations(code),
    sku VARCHAR(48) NOT NULL UNIQUE,
    name VARCHAR(150) NOT NULL,
    description TEXT,
    price NUMERIC(14,2) NOT NULL CHECK (price >= 0),
    image_url TEXT,
    is_available BOOLEAN NOT NULL DEFAULT TRUE,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE modifier_groups (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    name VARCHAR(100) NOT NULL,
    min_select INT NOT NULL DEFAULT 0,
    max_select INT NOT NULL DEFAULT 1,
    is_required BOOLEAN NOT NULL DEFAULT FALSE,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE modifier_options (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    group_id UUID NOT NULL REFERENCES modifier_groups(id) ON DELETE CASCADE,
    name VARCHAR(100) NOT NULL,
    price_delta NUMERIC(14,2) NOT NULL DEFAULT 0.00,
    is_available BOOLEAN NOT NULL DEFAULT TRUE,
    sort_order INT NOT NULL DEFAULT 0
);

CREATE TABLE product_modifier_groups (
    product_id UUID NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    group_id UUID NOT NULL REFERENCES modifier_groups(id) ON DELETE CASCADE,
    PRIMARY KEY (product_id, group_id)
);

-- ============================================================
-- 6. CASHIER SHIFTS & CASH DRAWER
-- ============================================================
CREATE TABLE cashier_shifts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    shift_number VARCHAR(40) NOT NULL UNIQUE,
    cashier_id UUID NOT NULL REFERENCES users(id),
    status VARCHAR(24) NOT NULL DEFAULT 'OPEN'
        CHECK (status IN ('OPEN', 'CLOSED', 'PENDING_APPROVAL')),
    opening_float NUMERIC(14,2) NOT NULL DEFAULT 0.00 CHECK (opening_float >= 0),
    expected_cash NUMERIC(14,2),
    counted_cash NUMERIC(14,2),
    variance NUMERIC(14,2),
    variance_reason TEXT,
    approved_by UUID REFERENCES users(id),
    approved_at TIMESTAMPTZ,
    notes TEXT,
    opened_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    closed_at TIMESTAMPTZ
);
CREATE UNIQUE INDEX idx_one_open_shift_per_cashier ON cashier_shifts(cashier_id) WHERE status = 'OPEN';

CREATE TABLE cash_drawer_movements (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    shift_id UUID NOT NULL REFERENCES cashier_shifts(id),
    movement_type VARCHAR(24) NOT NULL
        CHECK (movement_type IN ('CASH_IN', 'CASH_OUT', 'CASH_SALE', 'CASH_REFUND')),
    amount NUMERIC(14,2) NOT NULL CHECK (amount > 0),
    reason TEXT NOT NULL,
    reference_id UUID,
    created_by UUID NOT NULL REFERENCES users(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ============================================================
-- 7. ORDERS & PREPARATION (KDS / BDS)
-- ============================================================
CREATE TABLE orders (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    order_number VARCHAR(40) NOT NULL UNIQUE,
    order_type VARCHAR(20) NOT NULL CHECK (order_type IN ('DINE_IN', 'TAKEAWAY')),
    table_id UUID REFERENCES dining_tables(id),
    customer_id UUID REFERENCES customers(id),
    member_id UUID REFERENCES members(id),
    created_by UUID NOT NULL REFERENCES users(id),
    status VARCHAR(24) NOT NULL DEFAULT 'DRAFT'
        CHECK (status IN ('DRAFT', 'SUBMITTED', 'CONFIRMED', 'IN_PREPARATION', 'READY', 'SERVED', 'COMPLETED', 'CANCELLED', 'REJECTED')),
    payment_status VARCHAR(24) NOT NULL DEFAULT 'UNPAID'
        CHECK (payment_status IN ('UNPAID', 'PARTIALLY_PAID', 'PAID', 'REFUND_PENDING', 'PARTIALLY_REFUNDED', 'REFUNDED', 'PAYMENT_FAILED')),
    subtotal NUMERIC(14,2) NOT NULL DEFAULT 0.00,
    discount_amount NUMERIC(14,2) NOT NULL DEFAULT 0.00,
    discount_reason TEXT,
    loyalty_discount_amount NUMERIC(14,2) NOT NULL DEFAULT 0.00,
    loyalty_points_redeemed INT NOT NULL DEFAULT 0,
    tax_rate NUMERIC(6,4) NOT NULL DEFAULT 0.0000,
    tax_amount NUMERIC(14,2) NOT NULL DEFAULT 0.00,
    service_charge_rate NUMERIC(6,4) NOT NULL DEFAULT 0.0000,
    service_charge_amount NUMERIC(14,2) NOT NULL DEFAULT 0.00,
    total_amount NUMERIC(14,2) NOT NULL DEFAULT 0.00,
    notes TEXT,
    cancel_reason TEXT,
    submitted_at TIMESTAMPTZ,
    completed_at TIMESTAMPTZ,
    cancelled_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_orders_status ON orders(outlet_id, status);
CREATE INDEX idx_orders_created_at ON orders(outlet_id, created_at DESC);

CREATE TABLE order_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    order_id UUID NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    product_id UUID NOT NULL REFERENCES products(id),
    product_name_snapshot VARCHAR(150) NOT NULL,
    sku_snapshot VARCHAR(48) NOT NULL,
    station_code VARCHAR(24) NOT NULL REFERENCES stations(code),
    unit_price NUMERIC(14,2) NOT NULL,
    modifier_total NUMERIC(14,2) NOT NULL DEFAULT 0.00,
    quantity INT NOT NULL CHECK (quantity > 0),
    line_total NUMERIC(14,2) NOT NULL,
    notes TEXT,
    status VARCHAR(24) NOT NULL DEFAULT 'PENDING'
        CHECK (status IN ('PENDING', 'QUEUED', 'ACCEPTED', 'PREPARING', 'READY', 'SERVED', 'CANCELLED')),
    cancel_reason TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_order_items_order ON order_items(order_id);

CREATE TABLE order_item_modifiers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    order_item_id UUID NOT NULL REFERENCES order_items(id) ON DELETE CASCADE,
    modifier_option_id UUID REFERENCES modifier_options(id),
    group_name_snapshot VARCHAR(100) NOT NULL,
    option_name_snapshot VARCHAR(100) NOT NULL,
    price_delta NUMERIC(14,2) NOT NULL DEFAULT 0.00
);

CREATE TABLE order_status_history (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    order_id UUID NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    from_status VARCHAR(24),
    to_status VARCHAR(24) NOT NULL,
    changed_by UUID REFERENCES users(id),
    reason TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE preparation_tickets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    order_id UUID NOT NULL REFERENCES orders(id),
    station_code VARCHAR(24) NOT NULL REFERENCES stations(code),
    ticket_number VARCHAR(48) NOT NULL UNIQUE,
    status VARCHAR(24) NOT NULL DEFAULT 'QUEUED'
        CHECK (status IN ('QUEUED', 'IN_PROGRESS', 'READY', 'SERVED', 'CANCELLED')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE preparation_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    ticket_id UUID NOT NULL REFERENCES preparation_tickets(id) ON DELETE CASCADE,
    order_id UUID NOT NULL REFERENCES orders(id),
    order_item_id UUID NOT NULL UNIQUE REFERENCES order_items(id),
    station_code VARCHAR(24) NOT NULL REFERENCES stations(code),
    product_name VARCHAR(150) NOT NULL,
    quantity INT NOT NULL,
    modifiers_text TEXT,
    notes TEXT,
    status VARCHAR(24) NOT NULL DEFAULT 'QUEUED'
        CHECK (status IN ('QUEUED', 'ACCEPTED', 'PREPARING', 'READY', 'SERVED', 'CANCELLED')),
    issue_flag TEXT,
    started_at TIMESTAMPTZ,
    ready_at TIMESTAMPTZ,
    updated_by UUID REFERENCES users(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_prep_items_station_status ON preparation_items(station_code, status);

CREATE TABLE preparation_status_history (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    preparation_item_id UUID NOT NULL REFERENCES preparation_items(id) ON DELETE CASCADE,
    from_status VARCHAR(24),
    to_status VARCHAR(24) NOT NULL,
    changed_by UUID REFERENCES users(id),
    note TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ============================================================
-- 8. PAYMENTS, REFUNDS & RECEIPTS
-- ============================================================
CREATE TABLE payments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    order_id UUID NOT NULL REFERENCES orders(id),
    shift_id UUID REFERENCES cashier_shifts(id),
    payment_ref VARCHAR(64) NOT NULL UNIQUE,
    method VARCHAR(24) NOT NULL
        CHECK (method IN ('CASH', 'QRIS', 'DEBIT_CARD', 'CREDIT_CARD')),
    provider VARCHAR(40) NOT NULL DEFAULT 'INTERNAL',
    provider_mode VARCHAR(16) NOT NULL DEFAULT 'INTERNAL'
        CHECK (provider_mode IN ('INTERNAL', 'SANDBOX', 'LIVE')),
    provider_ref VARCHAR(120),
    amount NUMERIC(14,2) NOT NULL CHECK (amount > 0),
    tendered_amount NUMERIC(14,2),
    change_amount NUMERIC(14,2),
    status VARCHAR(24) NOT NULL DEFAULT 'INITIATED'
        CHECK (status IN ('INITIATED', 'PENDING', 'SUCCEEDED', 'FAILED', 'CANCELLED', 'REFUND_PENDING', 'PARTIALLY_REFUNDED', 'REFUNDED')),
    refunded_amount NUMERIC(14,2) NOT NULL DEFAULT 0.00,
    idempotency_key VARCHAR(120) UNIQUE,
    failure_reason TEXT,
    created_by UUID NOT NULL REFERENCES users(id),
    verified_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_payments_order ON payments(order_id);

CREATE TABLE payment_attempts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    payment_id UUID NOT NULL REFERENCES payments(id) ON DELETE CASCADE,
    attempt_number INT NOT NULL DEFAULT 1,
    status VARCHAR(24) NOT NULL,
    payload JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE refunds (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    payment_id UUID NOT NULL REFERENCES payments(id),
    order_id UUID NOT NULL REFERENCES orders(id),
    amount NUMERIC(14,2) NOT NULL CHECK (amount > 0),
    reason TEXT NOT NULL,
    status VARCHAR(24) NOT NULL DEFAULT 'SUCCEEDED',
    created_by UUID NOT NULL REFERENCES users(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE receipts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    order_id UUID NOT NULL REFERENCES orders(id),
    payment_id UUID NOT NULL UNIQUE REFERENCES payments(id),
    receipt_number VARCHAR(64) NOT NULL UNIQUE,
    snapshot JSONB NOT NULL,
    reprint_count INT NOT NULL DEFAULT 0,
    issued_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE receipt_delivery_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    receipt_id UUID NOT NULL REFERENCES receipts(id) ON DELETE CASCADE,
    action VARCHAR(24) NOT NULL CHECK (action IN ('ISSUE', 'REPRINT', 'RESEND')),
    channel VARCHAR(24) NOT NULL DEFAULT 'PRINT',
    actor_id UUID REFERENCES users(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ============================================================
-- 9. INVENTORY, RECIPES & SUPPLIERS
-- ============================================================
CREATE TABLE units (
    code VARCHAR(16) PRIMARY KEY,
    name VARCHAR(48) NOT NULL,
    dimension VARCHAR(24) NOT NULL CHECK (dimension IN ('MASS', 'VOLUME', 'COUNT')),
    to_base_factor NUMERIC(14,6) NOT NULL CHECK (to_base_factor > 0)
);

CREATE TABLE ingredients (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    sku VARCHAR(48) NOT NULL UNIQUE,
    name VARCHAR(150) NOT NULL,
    unit_code VARCHAR(16) NOT NULL REFERENCES units(code),
    min_stock NUMERIC(14,4) NOT NULL DEFAULT 0.0000,
    cost_per_unit NUMERIC(14,2) NOT NULL DEFAULT 0.00,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE stock_balances (
    ingredient_id UUID PRIMARY KEY REFERENCES ingredients(id),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    quantity NUMERIC(14,4) NOT NULL DEFAULT 0.0000,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE suppliers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    name VARCHAR(150) NOT NULL,
    contact_name VARCHAR(100),
    phone VARCHAR(40),
    email VARCHAR(150),
    address TEXT,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE purchase_receipts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    supplier_id UUID NOT NULL REFERENCES suppliers(id),
    reference_number VARCHAR(64) NOT NULL UNIQUE,
    notes TEXT,
    received_by UUID NOT NULL REFERENCES users(id),
    received_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE purchase_receipt_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    purchase_receipt_id UUID NOT NULL REFERENCES purchase_receipts(id) ON DELETE CASCADE,
    ingredient_id UUID NOT NULL REFERENCES ingredients(id),
    quantity NUMERIC(14,4) NOT NULL CHECK (quantity > 0),
    unit_code VARCHAR(16) NOT NULL REFERENCES units(code),
    unit_cost NUMERIC(14,2) NOT NULL DEFAULT 0.00
);

CREATE TABLE recipes (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    product_id UUID NOT NULL UNIQUE REFERENCES products(id),
    current_version INT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE recipe_versions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    recipe_id UUID NOT NULL REFERENCES recipes(id) ON DELETE CASCADE,
    version_number INT NOT NULL,
    effective_from TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    notes TEXT,
    created_by UUID REFERENCES users(id),
    UNIQUE (recipe_id, version_number)
);

CREATE TABLE recipe_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    recipe_version_id UUID NOT NULL REFERENCES recipe_versions(id) ON DELETE CASCADE,
    ingredient_id UUID NOT NULL REFERENCES ingredients(id),
    quantity NUMERIC(14,4) NOT NULL CHECK (quantity > 0),
    unit_code VARCHAR(16) NOT NULL REFERENCES units(code)
);

CREATE TABLE inventory_movements (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    ingredient_id UUID NOT NULL REFERENCES ingredients(id),
    movement_type VARCHAR(24) NOT NULL
        CHECK (movement_type IN ('PURCHASE_IN', 'SALE_CONSUMPTION', 'WASTE', 'TRANSFER_IN', 'TRANSFER_OUT', 'ADJUSTMENT_IN', 'ADJUSTMENT_OUT', 'RETURN')),
    quantity_delta NUMERIC(14,4) NOT NULL,
    balance_after NUMERIC(14,4) NOT NULL,
    source_ref VARCHAR(180) NOT NULL UNIQUE,
    source_type VARCHAR(40),
    source_id UUID,
    reason TEXT,
    created_by UUID REFERENCES users(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_inv_movements_ingredient ON inventory_movements(ingredient_id, created_at DESC);

CREATE TABLE stock_counts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    count_number VARCHAR(48) NOT NULL UNIQUE,
    status VARCHAR(24) NOT NULL DEFAULT 'COMPLETED',
    notes TEXT,
    created_by UUID NOT NULL REFERENCES users(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE stock_count_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    stock_count_id UUID NOT NULL REFERENCES stock_counts(id) ON DELETE CASCADE,
    ingredient_id UUID NOT NULL REFERENCES ingredients(id),
    system_quantity NUMERIC(14,4) NOT NULL,
    counted_quantity NUMERIC(14,4) NOT NULL,
    variance NUMERIC(14,4) NOT NULL,
    reason TEXT
);

-- ============================================================
-- 10. RELIABILITY: IDEMPOTENCY, OUTBOX & AUDIT LOG
-- ============================================================
CREATE TABLE idempotency_keys (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    key VARCHAR(160) NOT NULL UNIQUE,
    scope VARCHAR(64) NOT NULL,
    response_status INT NOT NULL,
    response_body JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE outbox_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID NOT NULL REFERENCES outlets(id),
    event_type VARCHAR(80) NOT NULL,
    aggregate_type VARCHAR(48) NOT NULL,
    aggregate_id UUID NOT NULL,
    payload JSONB NOT NULL,
    status VARCHAR(24) NOT NULL DEFAULT 'PUBLISHED',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    published_at TIMESTAMPTZ
);
CREATE INDEX idx_outbox_created ON outbox_events(created_at DESC);

CREATE TABLE audit_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    outlet_id UUID,
    actor_id UUID REFERENCES users(id),
    actor_username VARCHAR(64),
    action VARCHAR(80) NOT NULL,
    resource_type VARCHAR(48) NOT NULL,
    resource_id VARCHAR(120),
    outcome VARCHAR(24) NOT NULL DEFAULT 'SUCCESS',
    reason TEXT,
    metadata JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_audit_created ON audit_logs(created_at DESC);
