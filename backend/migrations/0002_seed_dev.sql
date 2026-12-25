-- Reference Data Only (Idempotent)
-- Optional development demo data (outlet profile, dining areas, tables, menu, stock, recipes, customers)
-- has been separated into backend/seeds/dev_demo_data.sql and only runs when ENABLE_DEV_SEED=true.

-- Default neutral outlet (updated by First-Run Setup Wizard on clean install)
INSERT INTO outlets (id, code, name, address, phone)
VALUES ('00000000-0000-0000-0000-000000000001', 'MAIN', 'Reverside POS', NULL, NULL)
ON CONFLICT (code) DO NOTHING;

INSERT INTO outlet_settings (outlet_id)
VALUES ('00000000-0000-0000-0000-000000000001')
ON CONFLICT (outlet_id) DO NOTHING;

-- Units of measure
INSERT INTO units (code, name, dimension, to_base_factor) VALUES
    ('g', 'Gram', 'MASS', 1.000000),
    ('kg', 'Kilogram', 'MASS', 1000.000000),
    ('ml', 'Mililiter', 'VOLUME', 1.000000),
    ('l', 'Liter', 'VOLUME', 1000.000000),
    ('pcs', 'Pieces', 'COUNT', 1.000000)
ON CONFLICT (code) DO NOTHING;

-- Stations
INSERT INTO stations (outlet_id, code, name) VALUES
    ('00000000-0000-0000-0000-000000000001', 'KITCHEN', 'Dapur (Kitchen)'),
    ('00000000-0000-0000-0000-000000000001', 'BAR', 'Bar (Minuman)')
ON CONFLICT (code) DO NOTHING;

-- Permissions
INSERT INTO permissions (code, module, description) VALUES
    ('dashboard.view', 'dashboard', 'Melihat dashboard operasional'),
    ('order.view', 'order', 'Melihat daftar dan detail order'),
    ('order.create', 'order', 'Membuat dan mengirim order'),
    ('order.cancel', 'order', 'Membatalkan order atau item'),
    ('order.discount', 'order', 'Memberikan diskon pada order'),
    ('table.view', 'table', 'Melihat status meja'),
    ('table.manage', 'table', 'Mengelola area, meja, dan transfer meja'),
    ('kitchen.view', 'kitchen', 'Melihat antrian Kitchen Display System'),
    ('kitchen.update', 'kitchen', 'Mengubah status item dapur'),
    ('bar.view', 'bar', 'Melihat antrian Bar Display System'),
    ('bar.update', 'bar', 'Mengubah status item bar'),
    ('catalog.view', 'catalog', 'Melihat kategori, menu, dan modifier'),
    ('catalog.manage', 'catalog', 'Mengelola kategori, menu, dan modifier'),
    ('payment.view', 'payment', 'Melihat transaksi pembayaran'),
    ('payment.create', 'payment', 'Memproses pembayaran pelanggan'),
    ('payment.refund', 'payment', 'Melakukan refund pembayaran'),
    ('shift.view', 'shift', 'Melihat shift kasir'),
    ('shift.manage', 'shift', 'Membuka/menutup shift dan cash-in/out'),
    ('shift.approve', 'shift', 'Menyetujui selisih kas shift'),
    ('receipt.view', 'receipt', 'Melihat struk transaksi'),
    ('receipt.reprint', 'receipt', 'Mencetak ulang struk'),
    ('inventory.view', 'inventory', 'Melihat bahan dan mutasi stok'),
    ('inventory.manage', 'inventory', 'Mengelola stok, opname, supplier, resep'),
    ('customer.view', 'customer', 'Melihat pelanggan dan member'),
    ('customer.manage', 'customer', 'Mengelola pelanggan, member, poin'),
    ('report.view', 'report', 'Melihat laporan penjualan & inventori'),
    ('user.manage', 'admin', 'Mengelola user, role, dan permission'),
    ('audit.view', 'admin', 'Melihat audit log'),
    ('settings.manage', 'admin', 'Mengubah pengaturan outlet')
ON CONFLICT (code) DO NOTHING;

-- Roles
INSERT INTO roles (code, name, description, is_system) VALUES
    ('SUPER_ADMIN', 'Super Admin', 'Akses penuh seluruh sistem', TRUE),
    ('OWNER', 'Owner', 'Pemilik bisnis: dashboard, laporan, pengaturan', TRUE),
    ('MANAGER', 'Manager', 'Operasional harian & persetujuan', TRUE),
    ('CASHIER', 'Kasir', 'Pembayaran, shift, struk, order takeaway', TRUE),
    ('WAITER', 'Pelayan', 'Meja dan pemesanan pelanggan', TRUE),
    ('KITCHEN', 'Staf Dapur', 'Kitchen Display System (KDS)', TRUE),
    ('BAR', 'Staf Bar', 'Bar Display System (BDS)', TRUE),
    ('INVENTORY', 'Staf Inventori', 'Stok bahan, opname, supplier, resep', TRUE)
ON CONFLICT (code) DO NOTHING;

-- SUPER_ADMIN & OWNER get all permissions
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM roles r CROSS JOIN permissions p
WHERE r.code IN ('SUPER_ADMIN', 'OWNER')
ON CONFLICT DO NOTHING;

-- MANAGER permissions
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM roles r JOIN permissions p ON p.code NOT IN ('user.manage', 'settings.manage')
WHERE r.code = 'MANAGER'
ON CONFLICT DO NOTHING;

-- CASHIER permissions
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM roles r JOIN permissions p ON p.code IN (
    'dashboard.view','order.view','order.create','order.discount','table.view',
    'catalog.view','payment.view','payment.create','shift.view','shift.manage',
    'receipt.view','receipt.reprint','customer.view','customer.manage'
) WHERE r.code = 'CASHIER'
ON CONFLICT DO NOTHING;

-- WAITER permissions
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM roles r JOIN permissions p ON p.code IN (
    'order.view','order.create','table.view','table.manage','catalog.view','customer.view','receipt.view'
) WHERE r.code = 'WAITER'
ON CONFLICT DO NOTHING;

-- KITCHEN permissions
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM roles r JOIN permissions p ON p.code IN ('kitchen.view','kitchen.update','catalog.view')
WHERE r.code = 'KITCHEN'
ON CONFLICT DO NOTHING;

-- BAR permissions
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM roles r JOIN permissions p ON p.code IN ('bar.view','bar.update','catalog.view')
WHERE r.code = 'BAR'
ON CONFLICT DO NOTHING;

-- INVENTORY permissions
INSERT INTO role_permissions (role_id, permission_id)
SELECT r.id, p.id FROM roles r JOIN permissions p ON p.code IN (
    'dashboard.view','catalog.view','inventory.view','inventory.manage','report.view'
) WHERE r.code = 'INVENTORY'
ON CONFLICT DO NOTHING;
