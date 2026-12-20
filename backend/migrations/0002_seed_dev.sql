-- Reference & Development Seed Data (Idempotent)

-- Default Outlet
INSERT INTO outlets (id, code, name, address, phone)
VALUES ('00000000-0000-0000-0000-000000000001', 'MAIN', 'Kopi Senja & Kitchen', 'Jl. Kemang Raya No. 88, Jakarta Selatan', '021-5550198')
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

-- Dining Areas
INSERT INTO dining_areas (id, outlet_id, name, sort_order) VALUES
    ('10000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', 'Indoor', 1),
    ('10000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000001', 'Outdoor Terrace', 2),
    ('10000000-0000-0000-0000-000000000003', '00000000-0000-0000-0000-000000000001', 'VIP Lounge', 3)
ON CONFLICT DO NOTHING;

-- Dining Tables
INSERT INTO dining_tables (outlet_id, area_id, table_code, capacity, status) VALUES
    ('00000000-0000-0000-0000-000000000001', '10000000-0000-0000-0000-000000000001', 'A01', 2, 'AVAILABLE'),
    ('00000000-0000-0000-0000-000000000001', '10000000-0000-0000-0000-000000000001', 'A02', 4, 'AVAILABLE'),
    ('00000000-0000-0000-0000-000000000001', '10000000-0000-0000-0000-000000000001', 'A03', 4, 'AVAILABLE'),
    ('00000000-0000-0000-0000-000000000001', '10000000-0000-0000-0000-000000000001', 'A04', 6, 'AVAILABLE'),
    ('00000000-0000-0000-0000-000000000001', '10000000-0000-0000-0000-000000000002', 'B01', 2, 'AVAILABLE'),
    ('00000000-0000-0000-0000-000000000001', '10000000-0000-0000-0000-000000000002', 'B02', 4, 'AVAILABLE'),
    ('00000000-0000-0000-0000-000000000001', '10000000-0000-0000-0000-000000000002', 'B03', 4, 'RESERVED'),
    ('00000000-0000-0000-0000-000000000001', '10000000-0000-0000-0000-000000000003', 'V01', 8, 'AVAILABLE')
ON CONFLICT (outlet_id, table_code) DO NOTHING;

-- Categories
INSERT INTO categories (id, outlet_id, name, description, sort_order) VALUES
    ('20000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', 'Kopi', 'Espresso based & signature coffee', 1),
    ('20000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000001', 'Non-Kopi', 'Teh, coklat, dan minuman segar', 2),
    ('20000000-0000-0000-0000-000000000003', '00000000-0000-0000-0000-000000000001', 'Makanan Utama', 'Hidangan berat dari dapur', 3),
    ('20000000-0000-0000-0000-000000000004', '00000000-0000-0000-0000-000000000001', 'Snack & Pastry', 'Cemilan pendamping kopi', 4)
ON CONFLICT DO NOTHING;

-- Products
INSERT INTO products (id, outlet_id, category_id, station_code, sku, name, description, price) VALUES
    ('30000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', '20000000-0000-0000-0000-000000000001', 'BAR', 'BEV-001', 'Kopi Susu Gula Aren', 'Espresso, susu segar, gula aren asli', 25000.00),
    ('30000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000001', '20000000-0000-0000-0000-000000000001', 'BAR', 'BEV-002', 'Americano', 'Double shot espresso & air mineral', 22000.00),
    ('30000000-0000-0000-0000-000000000003', '00000000-0000-0000-0000-000000000001', '20000000-0000-0000-0000-000000000001', 'BAR', 'BEV-003', 'Cafe Latte', 'Espresso dengan steamed milk lembut', 28000.00),
    ('30000000-0000-0000-0000-000000000004', '00000000-0000-0000-0000-000000000001', '20000000-0000-0000-0000-000000000002', 'BAR', 'BEV-004', 'Matcha Latte', 'Bubuk matcha Jepang dengan susu segar', 32000.00),
    ('30000000-0000-0000-0000-000000000005', '00000000-0000-0000-0000-000000000001', '20000000-0000-0000-0000-000000000002', 'BAR', 'BEV-005', 'Lemon Tea', 'Teh hitam segar dengan perasan lemon', 18000.00),
    ('30000000-0000-0000-0000-000000000006', '00000000-0000-0000-0000-000000000001', '20000000-0000-0000-0000-000000000003', 'KITCHEN', 'FOD-001', 'Nasi Goreng Kampung', 'Nasi goreng spesial dengan telur & ayam suwir', 38000.00),
    ('30000000-0000-0000-0000-000000000007', '00000000-0000-0000-0000-000000000001', '20000000-0000-0000-0000-000000000003', 'KITCHEN', 'FOD-002', 'Rice Bowl Chicken Sambal Matah', 'Ayam crispy dengan sambal matah Bali', 42000.00),
    ('30000000-0000-0000-0000-000000000008', '00000000-0000-0000-0000-000000000001', '20000000-0000-0000-0000-000000000003', 'KITCHEN', 'FOD-003', 'Spaghetti Aglio Olio', 'Pasta bawang putih, cabai, dan ayam panggang', 45000.00),
    ('30000000-0000-0000-0000-000000000009', '00000000-0000-0000-0000-000000000001', '20000000-0000-0000-0000-000000000004', 'KITCHEN', 'SNK-001', 'Kentang Goreng', 'Shoestring fries renyah dengan saus sambal', 22000.00),
    ('30000000-0000-0000-0000-000000000010', '00000000-0000-0000-0000-000000000001', '20000000-0000-0000-0000-000000000004', 'KITCHEN', 'SNK-002', 'Butter Croissant', 'Croissant panggang hangat berlapis butter', 24000.00)
ON CONFLICT (sku) DO NOTHING;

-- Modifier Groups & Options
INSERT INTO modifier_groups (id, outlet_id, name, min_select, max_select, is_required) VALUES
    ('40000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', 'Suhu', 0, 1, FALSE),
    ('40000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000001', 'Level Gula', 0, 1, FALSE),
    ('40000000-0000-0000-0000-000000000003', '00000000-0000-0000-0000-000000000001', 'Tambahan Minuman', 0, 2, FALSE),
    ('40000000-0000-0000-0000-000000000004', '00000000-0000-0000-0000-000000000001', 'Level Pedas', 0, 1, FALSE)
ON CONFLICT DO NOTHING;

INSERT INTO modifier_options (id, group_id, name, price_delta, sort_order) VALUES
    ('41000000-0000-0000-0000-000000000001', '40000000-0000-0000-0000-000000000001', 'Ice', 0.00, 1),
    ('41000000-0000-0000-0000-000000000002', '40000000-0000-0000-0000-000000000001', 'Hot', 0.00, 2),
    ('41000000-0000-0000-0000-000000000003', '40000000-0000-0000-0000-000000000002', 'Normal Sugar', 0.00, 1),
    ('41000000-0000-0000-0000-000000000004', '40000000-0000-0000-0000-000000000002', 'Less Sugar', 0.00, 2),
    ('41000000-0000-0000-0000-000000000005', '40000000-0000-0000-0000-000000000002', 'No Sugar', 0.00, 3),
    ('41000000-0000-0000-0000-000000000006', '40000000-0000-0000-0000-000000000003', 'Extra Shot Espresso', 6000.00, 1),
    ('41000000-0000-0000-0000-000000000007', '40000000-0000-0000-0000-000000000003', 'Oat Milk', 8000.00, 2),
    ('41000000-0000-0000-0000-000000000008', '40000000-0000-0000-0000-000000000004', 'Tidak Pedas', 0.00, 1),
    ('41000000-0000-0000-0000-000000000009', '40000000-0000-0000-0000-000000000004', 'Sedang', 0.00, 2),
    ('41000000-0000-0000-0000-000000000010', '40000000-0000-0000-0000-000000000004', 'Pedas', 0.00, 3)
ON CONFLICT DO NOTHING;

-- Attach modifier groups to products
INSERT INTO product_modifier_groups (product_id, group_id) VALUES
    ('30000000-0000-0000-0000-000000000001', '40000000-0000-0000-0000-000000000001'),
    ('30000000-0000-0000-0000-000000000001', '40000000-0000-0000-0000-000000000002'),
    ('30000000-0000-0000-0000-000000000001', '40000000-0000-0000-0000-000000000003'),
    ('30000000-0000-0000-0000-000000000002', '40000000-0000-0000-0000-000000000001'),
    ('30000000-0000-0000-0000-000000000002', '40000000-0000-0000-0000-000000000003'),
    ('30000000-0000-0000-0000-000000000003', '40000000-0000-0000-0000-000000000001'),
    ('30000000-0000-0000-0000-000000000003', '40000000-0000-0000-0000-000000000002'),
    ('30000000-0000-0000-0000-000000000003', '40000000-0000-0000-0000-000000000003'),
    ('30000000-0000-0000-0000-000000000004', '40000000-0000-0000-0000-000000000001'),
    ('30000000-0000-0000-0000-000000000004', '40000000-0000-0000-0000-000000000002'),
    ('30000000-0000-0000-0000-000000000006', '40000000-0000-0000-0000-000000000004'),
    ('30000000-0000-0000-0000-000000000007', '40000000-0000-0000-0000-000000000004'),
    ('30000000-0000-0000-0000-000000000008', '40000000-0000-0000-0000-000000000004')
ON CONFLICT DO NOTHING;

-- Ingredients & Initial Stock Balances
INSERT INTO ingredients (id, outlet_id, sku, name, unit_code, min_stock, cost_per_unit) VALUES
    ('50000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', 'ING-COFFEE', 'Biji Kopi Arabika', 'g', 500.0000, 260.00),
    ('50000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000001', 'ING-MILK', 'Susu Segar UHT', 'ml', 2000.0000, 22.00),
    ('50000000-0000-0000-0000-000000000003', '00000000-0000-0000-0000-000000000001', 'ING-AREN', 'Gula Aren Cair', 'ml', 500.0000, 45.00),
    ('50000000-0000-0000-0000-000000000004', '00000000-0000-0000-0000-000000000001', 'ING-MATCHA', 'Bubuk Matcha', 'g', 150.0000, 750.00),
    ('50000000-0000-0000-0000-000000000005', '00000000-0000-0000-0000-000000000001', 'ING-RICE', 'Beras Putih', 'g', 2000.0000, 15.00),
    ('50000000-0000-0000-0000-000000000006', '00000000-0000-0000-0000-000000000001', 'ING-CHICKEN', 'Dada Ayam Fillet', 'g', 1000.0000, 65.00),
    ('50000000-0000-0000-0000-000000000007', '00000000-0000-0000-0000-000000000001', 'ING-EGG', 'Telur Ayam', 'pcs', 20.0000, 2500.00),
    ('50000000-0000-0000-0000-000000000008', '00000000-0000-0000-0000-000000000001', 'ING-POTATO', 'Kentang Beku', 'g', 800.0000, 38.00)
ON CONFLICT (sku) DO NOTHING;

INSERT INTO stock_balances (ingredient_id, outlet_id, quantity) VALUES
    ('50000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', 3000.0000),
    ('50000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000001', 12000.0000),
    ('50000000-0000-0000-0000-000000000003', '00000000-0000-0000-0000-000000000001', 2500.0000),
    ('50000000-0000-0000-0000-000000000004', '00000000-0000-0000-0000-000000000001', 120.0000), -- intentionally low for alert demo
    ('50000000-0000-0000-0000-000000000005', '00000000-0000-0000-0000-000000000001', 15000.0000),
    ('50000000-0000-0000-0000-000000000006', '00000000-0000-0000-0000-000000000001', 5000.0000),
    ('50000000-0000-0000-0000-000000000007', '00000000-0000-0000-0000-000000000001', 60.0000),
    ('50000000-0000-0000-0000-000000000008', '00000000-0000-0000-0000-000000000001', 4000.0000)
ON CONFLICT (ingredient_id) DO NOTHING;

-- Opening stock movement records (idempotent via source_ref)
INSERT INTO inventory_movements (outlet_id, ingredient_id, movement_type, quantity_delta, balance_after, source_ref, source_type, reason) VALUES
    ('00000000-0000-0000-0000-000000000001', '50000000-0000-0000-0000-000000000001', 'ADJUSTMENT_IN', 3000.0000, 3000.0000, 'SEED:ING-COFFEE', 'SEED', 'Stok awal development'),
    ('00000000-0000-0000-0000-000000000001', '50000000-0000-0000-0000-000000000002', 'ADJUSTMENT_IN', 12000.0000, 12000.0000, 'SEED:ING-MILK', 'SEED', 'Stok awal development'),
    ('00000000-0000-0000-0000-000000000001', '50000000-0000-0000-0000-000000000003', 'ADJUSTMENT_IN', 2500.0000, 2500.0000, 'SEED:ING-AREN', 'SEED', 'Stok awal development'),
    ('00000000-0000-0000-0000-000000000001', '50000000-0000-0000-0000-000000000004', 'ADJUSTMENT_IN', 120.0000, 120.0000, 'SEED:ING-MATCHA', 'SEED', 'Stok awal development (low stock demo)'),
    ('00000000-0000-0000-0000-000000000001', '50000000-0000-0000-0000-000000000005', 'ADJUSTMENT_IN', 15000.0000, 15000.0000, 'SEED:ING-RICE', 'SEED', 'Stok awal development'),
    ('00000000-0000-0000-0000-000000000001', '50000000-0000-0000-0000-000000000006', 'ADJUSTMENT_IN', 5000.0000, 5000.0000, 'SEED:ING-CHICKEN', 'SEED', 'Stok awal development'),
    ('00000000-0000-0000-0000-000000000001', '50000000-0000-0000-0000-000000000007', 'ADJUSTMENT_IN', 60.0000, 60.0000, 'SEED:ING-EGG', 'SEED', 'Stok awal development'),
    ('00000000-0000-0000-0000-000000000001', '50000000-0000-0000-0000-000000000008', 'ADJUSTMENT_IN', 4000.0000, 4000.0000, 'SEED:ING-POTATO', 'SEED', 'Stok awal development')
ON CONFLICT (source_ref) DO NOTHING;

-- Suppliers
INSERT INTO suppliers (id, outlet_id, name, contact_name, phone, email, address) VALUES
    ('60000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', 'CV Roastery Nusantara', 'Budi Santoso', '081234567890', 'order@roasterynusantara.example', 'Bandung'),
    ('60000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000001', 'PT Segar Pangan Jaya', 'Siti Rahma', '081298765432', 'sales@segarjaya.example', 'Jakarta Timur')
ON CONFLICT DO NOTHING;

-- Sample Recipes (Version 1)
INSERT INTO recipes (id, outlet_id, product_id, current_version) VALUES
    ('70000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', '30000000-0000-0000-0000-000000000001', 1),
    ('70000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000001', '30000000-0000-0000-0000-000000000006', 1)
ON CONFLICT (product_id) DO NOTHING;

INSERT INTO recipe_versions (id, recipe_id, version_number, notes) VALUES
    ('71000000-0000-0000-0000-000000000001', '70000000-0000-0000-0000-000000000001', 1, 'Resep standar Kopi Susu Gula Aren'),
    ('71000000-0000-0000-0000-000000000002', '70000000-0000-0000-0000-000000000002', 1, 'Resep standar Nasi Goreng Kampung')
ON CONFLICT (recipe_id, version_number) DO NOTHING;

INSERT INTO recipe_items (recipe_version_id, ingredient_id, quantity, unit_code)
SELECT '71000000-0000-0000-0000-000000000001', '50000000-0000-0000-0000-000000000001', 18.0000, 'g'
WHERE NOT EXISTS (SELECT 1 FROM recipe_items WHERE recipe_version_id = '71000000-0000-0000-0000-000000000001' AND ingredient_id = '50000000-0000-0000-0000-000000000001');
INSERT INTO recipe_items (recipe_version_id, ingredient_id, quantity, unit_code)
SELECT '71000000-0000-0000-0000-000000000001', '50000000-0000-0000-0000-000000000002', 150.0000, 'ml'
WHERE NOT EXISTS (SELECT 1 FROM recipe_items WHERE recipe_version_id = '71000000-0000-0000-0000-000000000001' AND ingredient_id = '50000000-0000-0000-0000-000000000002');
INSERT INTO recipe_items (recipe_version_id, ingredient_id, quantity, unit_code)
SELECT '71000000-0000-0000-0000-000000000001', '50000000-0000-0000-0000-000000000003', 25.0000, 'ml'
WHERE NOT EXISTS (SELECT 1 FROM recipe_items WHERE recipe_version_id = '71000000-0000-0000-0000-000000000001' AND ingredient_id = '50000000-0000-0000-0000-000000000003');
INSERT INTO recipe_items (recipe_version_id, ingredient_id, quantity, unit_code)
SELECT '71000000-0000-0000-0000-000000000002', '50000000-0000-0000-0000-000000000005', 200.0000, 'g'
WHERE NOT EXISTS (SELECT 1 FROM recipe_items WHERE recipe_version_id = '71000000-0000-0000-0000-000000000002' AND ingredient_id = '50000000-0000-0000-0000-000000000005');
INSERT INTO recipe_items (recipe_version_id, ingredient_id, quantity, unit_code)
SELECT '71000000-0000-0000-0000-000000000002', '50000000-0000-0000-0000-000000000006', 80.0000, 'g'
WHERE NOT EXISTS (SELECT 1 FROM recipe_items WHERE recipe_version_id = '71000000-0000-0000-0000-000000000002' AND ingredient_id = '50000000-0000-0000-0000-000000000006');
INSERT INTO recipe_items (recipe_version_id, ingredient_id, quantity, unit_code)
SELECT '71000000-0000-0000-0000-000000000002', '50000000-0000-0000-0000-000000000007', 1.0000, 'pcs'
WHERE NOT EXISTS (SELECT 1 FROM recipe_items WHERE recipe_version_id = '71000000-0000-0000-0000-000000000002' AND ingredient_id = '50000000-0000-0000-0000-000000000007');

-- Sample Customer & Member
INSERT INTO customers (id, outlet_id, display_name, phone, email, consent_marketing) VALUES
    ('80000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', 'Andi Wijaya', '08111222333', 'andi@example.com', TRUE),
    ('80000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000001', 'Rina Kusuma', '081444555666', 'rina@example.com', TRUE)
ON CONFLICT DO NOTHING;

INSERT INTO members (id, outlet_id, customer_id, member_code, tier) VALUES
    ('81000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000001', '80000000-0000-0000-0000-000000000001', 'MBR-0001', 'GOLD')
ON CONFLICT (member_code) DO NOTHING;

INSERT INTO points_ledger (outlet_id, member_id, entry_type, points_delta, source_ref, reason) VALUES
    ('00000000-0000-0000-0000-000000000001', '81000000-0000-0000-0000-000000000001', 'ADJUST', 250, 'SEED:MBR-0001:OPENING', 'Saldo poin awal demo')
ON CONFLICT (source_ref) DO NOTHING;
