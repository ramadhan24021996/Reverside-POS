-- Additive, non-destructive migration for ONLINE / Delivery orders
-- Compatible with all existing DINE_IN and TAKEAWAY orders.

ALTER TABLE orders DROP CONSTRAINT IF EXISTS orders_order_type_check;
ALTER TABLE orders ADD CONSTRAINT orders_order_type_check
    CHECK (order_type IN ('DINE_IN', 'TAKEAWAY', 'ONLINE'));

ALTER TABLE orders
    ADD COLUMN IF NOT EXISTS order_channel VARCHAR(32),
    ADD COLUMN IF NOT EXISTS external_order_ref VARCHAR(80);

CREATE INDEX IF NOT EXISTS idx_orders_channel_ref
    ON orders(outlet_id, order_channel, external_order_ref)
    WHERE order_channel IS NOT NULL;
