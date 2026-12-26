import React, { useState, useCallback, useEffect } from 'react';
import { useAuth } from './hooks/useAuth';
import { useRealtime } from './hooks/useRealtime';
import { Spinner } from './components/atoms';
import { AppShellTemplate } from './components/templates';
import { type PageKey, NAV_GROUPS } from './components/organisms';
import { LoginPage } from './components/pages/LoginPage';
import { DashboardPage } from './components/pages/DashboardPage';
import { POSPage } from './components/pages/POSPage';
import { OrdersPage } from './components/pages/OrdersPage';
import { TablesPage } from './components/pages/TablesPage';
import { StationDisplayPage } from './components/pages/StationDisplayPage';
import { PaymentsPage } from './components/pages/PaymentsPage';
import { ShiftsPage } from './components/pages/ShiftsPage';
import { ReceiptsPage } from './components/pages/ReceiptsPage';
import { CatalogPage } from './components/pages/CatalogPage';
import { InventoryPage } from './components/pages/InventoryPage';
import { RecipesPage, SuppliersPage } from './components/pages/RecipesSuppliersPage';
import { CustomersPage, MembersPage } from './components/pages/CustomersMembersPage';
import { ReportsPage } from './components/pages/ReportsPage';
import { AuditLogPage, SettingsPage, UsersRolesPage } from './components/pages/AdminPages';
import { WhatsAppIntegrationPage } from './components/pages/WhatsAppIntegrationPage';
import { PrintersPage } from './components/pages/PrintersPage';

const PAGE_TITLES: Record<PageKey, string> = {
  dashboard: 'Dashboard Operasional',
  pos: 'POS Kasir & Pemesanan',
  orders: 'Daftar & Detail Order',
  tables: 'Meja & Dining Area',
  kitchen: 'Kitchen Display System (KDS)',
  bar: 'Bar Display System (BDS)',
  payments: 'Manajemen Pembayaran',
  shifts: 'Shift Kasir & Rekonsiliasi',
  receipts: 'Riwayat Struk',
  catalog: 'Katalog Menu & Modifier',
  inventory: 'Stok Bahan & Mutasi',
  recipes: 'Resep & Estimasi HPP',
  suppliers: 'Supplier & Penerimaan Barang',
  customers: 'Pelanggan',
  members: 'Member & Points Ledger',
  reports: 'Laporan Bisnis & Rekonsiliasi',
  users: 'Manajemen User & Role',
  audit: 'Audit Log Sistem',
  whatsapp: 'Integrasi — WhatsApp Gateway (Sandbox)',
  printers: 'Master–Slave Printer Hub',
  settings: 'Pengaturan Outlet',
};

function firstAllowedPage(perms: string[]): PageKey {
  for (const g of NAV_GROUPS) {
    for (const item of g.items) {
      if (!item.perm || perms.includes(item.perm)) return item.key;
    }
  }
  return 'dashboard';
}

const AuthenticatedApp: React.FC = () => {
  const { user, logout } = useAuth();
  const [active, setActive] = useState<PageKey>(() => firstAllowedPage(user?.permissions || []));
  const [refreshSignal, setRefreshSignal] = useState(0);

  const onRealtime = useCallback(() => {
    setRefreshSignal((s) => s + 1);
  }, []);
  const { connected } = useRealtime(onRealtime);

  useEffect(() => {
    if (user) {
      setActive(firstAllowedPage(user.permissions));
    }
  }, [user?.id]);

  if (!user) return null;

  const renderPage = () => {
    switch (active) {
      case 'dashboard': return <DashboardPage refreshSignal={refreshSignal} onNavigate={setActive} />;
      case 'pos': return <POSPage refreshSignal={refreshSignal} />;
      case 'orders': return <OrdersPage refreshSignal={refreshSignal} />;
      case 'tables': return <TablesPage refreshSignal={refreshSignal} />;
      case 'kitchen': return <StationDisplayPage station="KITCHEN" refreshSignal={refreshSignal} />;
      case 'bar': return <StationDisplayPage station="BAR" refreshSignal={refreshSignal} />;
      case 'payments': return <PaymentsPage refreshSignal={refreshSignal} />;
      case 'shifts': return <ShiftsPage />;
      case 'receipts': return <ReceiptsPage />;
      case 'catalog': return <CatalogPage />;
      case 'inventory': return <InventoryPage />;
      case 'recipes': return <RecipesPage />;
      case 'suppliers': return <SuppliersPage />;
      case 'customers': return <CustomersPage />;
      case 'members': return <MembersPage />;
      case 'reports': return <ReportsPage />;
      case 'users': return <UsersRolesPage />;
      case 'audit': return <AuditLogPage />;
      case 'whatsapp': return <WhatsAppIntegrationPage />;
      case 'printers': return <PrintersPage />;
      case 'settings': return <SettingsPage />;
    }
  };

  return (
    <AppShellTemplate
      title={PAGE_TITLES[active]}
      user={user}
      active={active}
      connected={connected}
      onSelect={setActive}
      onLogout={logout}
    >
      {renderPage()}
    </AppShellTemplate>
  );
};

export default function App() {
  const { user, loading } = useAuth();
  if (loading) {
    return (
      <div className="min-h-screen flex items-center justify-center bg-stone-50">
        <Spinner label="Memuat sesi..." />
      </div>
    );
  }
  return user ? <AuthenticatedApp /> : <LoginPage />;
}
