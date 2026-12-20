# Atomic Design Mapping

Hierarki komponen UI frontend mengikuti Atomic Design (PRD §6). Backend service, repository, dan tabel database tetap diorganisasi berdasarkan domain, bukan atom/molecule.

| Atomic Level | Path | Komponen Utama | Tanggung Jawab |
|---|---|---|---|
| **Atoms** | `frontend/src/components/atoms/` | `Button`, `TextInput`, `NumberInput`, `Textarea`, `Checkbox`, `Select`, `Label`, `Badge`, `StatusDot`, `Avatar`, `Spinner`, `Skeleton`, `Divider`, `CurrencyText`, `QuantityStepper`, `Card` | Satu tanggung jawab visual, props bertipe, token bersama, tanpa akses DB atau side-effect transaksi |
| **Molecules** | `frontend/src/components/molecules/` | `FormField`, `SearchField`, `DateRangePicker`, `ProductTile`, `OrderLineItem`, `TableStatusCard`, `PaymentMethodSelector`, `CustomerSummary`, `StockLevelIndicator`, `PriceBreakdown`, `ConfirmationDialog`, `UserMenu`, `NotificationBanner`, `EmptyState`, `MetricCard` | Komposisi atoms, interaksi kecil, menerima data & callback bertipe |
| **Organisms** | `frontend/src/components/organisms/` | `ApplicationSidebar`, `ApplicationHeader`, `POSProductCatalog`, `POSCartPanel`, `POSCheckoutPanel`, `TableMap`, `KitchenOrderBoard`, `BarOrderBoard`, `CashierShiftPanel`, `ReceiptPreviewModal`, `SalesSummaryPanel`, `InventoryMovementTable`, `DataTable` | Bagian UI bermakna, loading/empty/error/permission-denied states, responsif |
| **Templates** | `frontend/src/components/templates/` | `AuthenticationTemplate`, `DashboardTemplate`, `POSWorkspaceTemplate`, `StationDisplayTemplate`, `ManagementListTemplate`, `ReportTemplate` | Tata letak halaman, slot navigasi, responsivitas tanpa logika bisnis otoritatif |
| **Pages** | `frontend/src/components/pages/` | `LoginPage`, `DashboardPage`, `POSPage`, `OrdersPage`, `TablesPage`, `KitchenPage`, `BarPage`, `PaymentsPage`, `ShiftsPage`, `ReceiptsPage`, `CatalogPage`, `InventoryPage`, `RecipesPage`, `SuppliersPage`, `MembersPage`, `CustomersPage`, `ReportsPage`, `UsersRolesPage`, `AuditLogPage`, `SettingsPage` | Menghubungkan route, izin akses, pemuatan data API, dan template |

## Aturan Kualitas
- Tidak ada duplikasi primitive UI antar modul.
- `CurrencyText` memformat Rupiah (IDR) konsisten menggunakan `Intl.NumberFormat('id-ID')`.
- `Badge` + `StatusDot` + teks label dipakai bersama agar status tidak bergantung warna saja (NFR-008 / PRD §14.4).
- Komponen tidak melakukan perhitungan final uang secara otoritatif (tampilan pratinjau saja; nilai resmi berasal dari API backend).
