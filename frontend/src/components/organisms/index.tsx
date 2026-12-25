import React from 'react';
import {
  LayoutDashboard,
  ShoppingCart,
  ClipboardList,
  Grid3X3,
  ChefHat,
  Wine,
  CreditCard,
  Clock,
  Receipt,
  BookOpen,
  Package,
  Utensils,
  Truck,
  Users,
  Award,
  BarChart3,
  Shield,
  FileSearch,
  Settings,
  LogOut,
  Wifi,
  WifiOff,
  Menu,
  X,
  Sun,
  Moon,
  PanelLeftClose,
  PanelLeftOpen,
  Printer,
} from 'lucide-react';
import { Avatar, Badge, Button, CurrencyText, statusTone } from '../atoms';
import { useTheme } from '../../hooks/useTheme';
import { formatDateTime, formatElapsed } from '../../lib/format';
import type { PrepItem, ReceiptRecord, UserInfo } from '../../types';

export type PageKey =
  | 'dashboard'
  | 'pos'
  | 'orders'
  | 'tables'
  | 'kitchen'
  | 'bar'
  | 'payments'
  | 'shifts'
  | 'receipts'
  | 'catalog'
  | 'inventory'
  | 'recipes'
  | 'suppliers'
  | 'customers'
  | 'members'
  | 'reports'
  | 'users'
  | 'audit'
  | 'whatsapp'
  | 'printers'
  | 'settings';

interface NavGroup {
  title: string;
  items: { key: PageKey; label: string; icon: React.ReactNode; perm?: string }[];
}

export const NAV_GROUPS: NavGroup[] = [
  {
    title: 'Overview',
    items: [{ key: 'dashboard', label: 'Dashboard', icon: <LayoutDashboard className="w-4 h-4" />, perm: 'dashboard.view' }],
  },
  {
    title: 'Front of House',
    items: [
      { key: 'pos', label: 'POS Kasir / Order', icon: <ShoppingCart className="w-4 h-4" />, perm: 'order.create' },
      { key: 'orders', label: 'Daftar Order', icon: <ClipboardList className="w-4 h-4" />, perm: 'order.view' },
      { key: 'tables', label: 'Meja & Area', icon: <Grid3X3 className="w-4 h-4" />, perm: 'table.view' },
      { key: 'customers', label: 'Pelanggan', icon: <Users className="w-4 h-4" />, perm: 'customer.view' },
    ],
  },
  {
    title: 'Preparation',
    items: [
      { key: 'kitchen', label: 'Kitchen Display (KDS)', icon: <ChefHat className="w-4 h-4" />, perm: 'kitchen.view' },
      { key: 'bar', label: 'Bar Display (BDS)', icon: <Wine className="w-4 h-4" />, perm: 'bar.view' },
    ],
  },
  {
    title: 'Catalog',
    items: [
      { key: 'catalog', label: 'Menu & Modifier', icon: <BookOpen className="w-4 h-4" />, perm: 'catalog.view' },
      { key: 'recipes', label: 'Resep & HPP', icon: <Utensils className="w-4 h-4" />, perm: 'inventory.view' },
    ],
  },
  {
    title: 'Finance',
    items: [
      { key: 'payments', label: 'Pembayaran', icon: <CreditCard className="w-4 h-4" />, perm: 'payment.view' },
      { key: 'shifts', label: 'Shift Kasir', icon: <Clock className="w-4 h-4" />, perm: 'shift.view' },
      { key: 'receipts', label: 'Struk', icon: <Receipt className="w-4 h-4" />, perm: 'receipt.view' },
    ],
  },
  {
    title: 'Inventory',
    items: [
      { key: 'inventory', label: 'Stok & Mutasi', icon: <Package className="w-4 h-4" />, perm: 'inventory.view' },
      { key: 'suppliers', label: 'Supplier & PO', icon: <Truck className="w-4 h-4" />, perm: 'inventory.view' },
    ],
  },
  {
    title: 'Loyalty & Reports',
    items: [
      { key: 'members', label: 'Member & Poin', icon: <Award className="w-4 h-4" />, perm: 'customer.view' },
      { key: 'reports', label: 'Laporan', icon: <BarChart3 className="w-4 h-4" />, perm: 'report.view' },
    ],
  },
  {
    title: 'Administration',
    items: [
      { key: 'users', label: 'User & Role', icon: <Shield className="w-4 h-4" />, perm: 'user.manage' },
      { key: 'audit', label: 'Audit Log', icon: <FileSearch className="w-4 h-4" />, perm: 'audit.view' },
      { key: 'whatsapp', label: 'WhatsApp Gateway', icon: <Wifi className="w-4 h-4" />, perm: 'integration.view' },
      { key: 'printers', label: 'Printer Hub', icon: <Printer className="w-4 h-4" />, perm: 'settings.manage' },
      { key: 'settings', label: 'Pengaturan', icon: <Settings className="w-4 h-4" />, perm: 'settings.manage' },
    ],
  },
];

// ─── ApplicationSidebar ───────────────────────────────────────
export const ApplicationSidebar: React.FC<{
  user: UserInfo;
  active: PageKey;
  onSelect: (k: PageKey) => void;
  mobileOpen: boolean;
  onCloseMobile: () => void;
  collapsed: boolean;
  onToggleCollapse: () => void;
  outletName?: string;
  outletPhone?: string;
}> = ({ user, active, onSelect, mobileOpen, onCloseMobile, collapsed, onToggleCollapse, outletName, outletPhone }) => {
  const canSee = (perm?: string) => !perm || user.permissions.includes(perm);
  const content = (
    <div className="flex flex-col h-full bg-stone-900 text-stone-200 w-64">
      <div className="px-4 py-4 flex items-center justify-between border-b border-stone-800">
        <div className="flex items-center gap-2.5 min-w-0">
          <img
            src="/logo-emblem.png"
            alt="Reverside POS"
            className="w-9 h-9 rounded-lg object-cover shrink-0 shadow-sm"
          />
          <div className="min-w-0">
            <p className="font-bold text-sm text-white leading-tight truncate">Reverside POS</p>
            <p className="text-[11px] text-stone-300 leading-tight truncate">
              {outletName?.trim() || 'POS Cafe & Resto'}
            </p>
            {outletPhone?.trim() && (
              <p className="text-[10px] text-stone-400 leading-tight truncate mt-0.5">
                Telp: {outletPhone.trim()}
              </p>
            )}
          </div>
        </div>
        <button
          type="button"
          onClick={onToggleCollapse}
          title="Sembunyikan sidebar"
          aria-label="Sembunyikan sidebar"
          className="hidden lg:inline-flex p-1.5 rounded-lg text-stone-400 hover:text-white hover:bg-stone-800 transition-colors shrink-0"
        >
          <PanelLeftClose className="w-4 h-4" />
        </button>
        <button className="lg:hidden text-stone-400 hover:text-white" onClick={onCloseMobile}>
          <X className="w-5 h-5" />
        </button>
      </div>
      <nav className="flex-1 overflow-y-auto px-3 py-3 space-y-4">
        {NAV_GROUPS.map((group) => {
          const visible = group.items.filter((i) => canSee(i.perm));
          if (visible.length === 0) return null;
          return (
            <div key={group.title}>
              <p className="px-2.5 mb-1 text-[10px] font-semibold uppercase tracking-wider text-stone-500">
                {group.title}
              </p>
              <div className="space-y-0.5">
                {visible.map((item) => (
                  <button
                    key={item.key}
                    type="button"
                    onClick={() => {
                      onSelect(item.key);
                      onCloseMobile();
                    }}
                    className={`w-full flex items-center gap-2.5 px-2.5 py-2 rounded-lg text-sm transition-colors ${
                      active === item.key
                        ? 'bg-amber-600 text-white font-medium'
                        : 'text-stone-300 hover:bg-stone-800 hover:text-white'
                    }`}
                  >
                    {item.icon}
                    <span>{item.label}</span>
                  </button>
                ))}
              </div>
            </div>
          );
        })}
      </nav>
      <div className="p-3 border-t border-stone-800 text-[11px] text-stone-500">
        Mode Pembayaran Elektronik: <span className="text-amber-400 font-semibold">SANDBOX</span>
      </div>
    </div>
  );

  return (
    <>
      {!collapsed && <aside className="hidden lg:block shrink-0">{content}</aside>}
      {mobileOpen && (
        <div className="fixed inset-0 z-40 lg:hidden flex">
          <div className="fixed inset-0 bg-black/50" onClick={onCloseMobile} />
          <div className="relative z-50 h-full">{content}</div>
        </div>
      )}
    </>
  );
};

// ─── ApplicationHeader ────────────────────────────────────────
export const ApplicationHeader: React.FC<{
  title: string;
  user: UserInfo;
  connected: boolean;
  onLogout: () => void;
  onOpenMobile: () => void;
  sidebarCollapsed?: boolean;
  onExpandSidebar?: () => void;
}> = ({ title, user, connected, onLogout, onOpenMobile, sidebarCollapsed, onExpandSidebar }) => {
  const { theme, setTheme } = useTheme();
  return (
    <header className="h-14 bg-white dark:bg-stone-900 border-b border-stone-200 dark:border-stone-800 px-4 flex items-center justify-between gap-3 shrink-0 transition-colors">
      <div className="flex items-center gap-3 min-w-0">
        <button
          type="button"
          aria-label="Buka menu"
          onClick={onOpenMobile}
          className="lg:hidden p-1.5 rounded-lg hover:bg-stone-100 dark:hover:bg-stone-800 text-stone-700 dark:text-stone-200"
        >
          <Menu className="w-5 h-5" />
        </button>
        {sidebarCollapsed && onExpandSidebar && (
          <button
            type="button"
            aria-label="Tampilkan sidebar"
            title="Tampilkan sidebar"
            onClick={onExpandSidebar}
            className="hidden lg:inline-flex p-1.5 rounded-lg hover:bg-stone-100 dark:hover:bg-stone-800 text-stone-700 dark:text-stone-200 transition-colors"
          >
            <PanelLeftOpen className="w-4 h-4" />
          </button>
        )}
        <h1 className="text-base font-bold text-stone-900 dark:text-stone-100 truncate">{title}</h1>
      </div>
      <div className="flex items-center gap-2 sm:gap-3">
        <Badge tone={connected ? 'green' : 'amber'} className="hidden sm:inline-flex">
          {connected ? <Wifi className="w-3 h-3" /> : <WifiOff className="w-3 h-3" />}
          {connected ? 'Realtime Aktif' : 'Menghubungkan...'}
        </Badge>
        <div
          role="group"
          aria-label="Pilih tema tampilan"
          className="inline-flex items-center rounded-lg border border-stone-200 dark:border-stone-700 bg-stone-100 dark:bg-stone-800 p-0.5"
        >
          <button
            type="button"
            onClick={() => setTheme('light')}
            title="Mode Terang (Light)"
            aria-label="Mode Terang"
            aria-pressed={theme === 'light'}
            className={`p-1.5 rounded-md transition-colors ${
              theme === 'light'
                ? 'bg-white text-amber-600 shadow-sm'
                : 'text-stone-500 hover:text-stone-800 dark:text-stone-400 dark:hover:text-stone-200'
            }`}
          >
            <Sun className="w-3.5 h-3.5" />
          </button>
          <button
            type="button"
            onClick={() => setTheme('dark')}
            title="Mode Malam (Night)"
            aria-label="Mode Malam"
            aria-pressed={theme === 'dark'}
            className={`p-1.5 rounded-md transition-colors ${
              theme === 'dark'
                ? 'bg-stone-950 text-amber-400 shadow-sm'
                : 'text-stone-500 hover:text-stone-800 dark:text-stone-400 dark:hover:text-stone-200'
            }`}
          >
            <Moon className="w-3.5 h-3.5" />
          </button>
        </div>
        <div className="flex items-center gap-2">
          <Avatar name={user.full_name} size="sm" />
          <div className="hidden sm:block leading-tight">
            <p className="text-xs font-semibold text-stone-900 dark:text-stone-100">{user.full_name}</p>
            <p className="text-[10px] text-stone-500 dark:text-stone-400">{user.roles.join(', ')}</p>
          </div>
        </div>
        <Button variant="ghost" size="sm" onClick={onLogout} title="Keluar">
          <LogOut className="w-4 h-4" />
          <span className="hidden md:inline">Keluar</span>
        </Button>
      </div>
    </header>
  );
};

// ─── StationOrderBoard (shared organism for KDS & BDS) ────────
export const StationOrderBoard: React.FC<{
  stationLabel: string;
  items: PrepItem[];
  canUpdate: boolean;
  onTransition: (id: string, nextStatus: string) => void;
  onFlagIssue: (id: string) => void;
}> = ({ stationLabel, items, canUpdate, onTransition, onFlagIssue }) => {
  const columns: { status: string; label: string }[] = [
    { status: 'QUEUED', label: 'Antrian Baru' },
    { status: 'PREPARING', label: 'Sedang Diproses' },
    { status: 'READY', label: 'Siap Disajikan' },
    { status: 'CANCELLED', label: 'Dibatalkan' },
  ];

  const grouped = (st: string) =>
    items.filter((i) => (st === 'PREPARING' ? i.status === 'PREPARING' || i.status === 'ACCEPTED' : i.status === st));

  return (
    <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-4 gap-4">
      {columns.map((col) => {
        const list = grouped(col.status);
        return (
          <div key={col.status} className="bg-stone-100 rounded-xl p-3 flex flex-col min-h-[300px]">
            <div className="flex items-center justify-between mb-3">
              <h2 className="text-sm font-bold text-stone-800">{col.label}</h2>
              <Badge tone={statusTone(col.status)}>{list.length}</Badge>
            </div>
            <div className="space-y-2.5 flex-1">
              {list.length === 0 && (
                <p className="text-xs text-stone-400 text-center py-8">Kosong</p>
              )}
              {list.map((it) => (
                <div
                  key={it.id}
                  className={`bg-white rounded-lg border p-3 shadow-sm ${
                    it.status === 'CANCELLED' ? 'border-red-300 opacity-75' : 'border-stone-200'
                  }`}
                >
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-xs font-bold text-stone-900">
                      {it.table_code
                        ? `Meja ${it.table_code}`
                        : it.order_type === 'ONLINE'
                        ? `Online${it.order_channel ? ` · ${it.order_channel.replace(/^ONLINE_/, '')}` : ''}`
                        : 'Takeaway'}
                    </span>
                    <span className="text-[11px] font-mono text-stone-500">
                      {formatElapsed(it.created_at)}
                    </span>
                  </div>
                  <p className="text-[11px] text-stone-400">{it.order_number} · {it.ticket_number}</p>
                  {(it.external_order_ref || it.created_by_name) && (
                    <p className="text-[11px] text-stone-600 mt-0.5 flex flex-wrap gap-x-2">
                      {it.external_order_ref && (
                        <span className="font-semibold text-amber-700">Ref: {it.external_order_ref}</span>
                      )}
                      {it.created_by_name && <span>Oleh: {it.created_by_name}</span>}
                    </p>
                  )}
                  <div className="mt-2">
                    <p className={`text-sm font-bold ${it.status === 'CANCELLED' ? 'line-through text-red-700' : 'text-stone-900'}`}>
                      {it.quantity}× {it.product_name}
                    </p>
                    {it.modifiers_text && (
                      <p className="text-xs text-stone-600 mt-0.5">{it.modifiers_text}</p>
                    )}
                    {it.notes && (
                      <p className="text-xs text-amber-700 italic mt-0.5">Catatan: {it.notes}</p>
                    )}
                    {it.issue_flag && (
                      <p className="mt-1.5 text-xs bg-red-50 text-red-700 border border-red-200 rounded px-2 py-1">
                        Isu {stationLabel}: {it.issue_flag}
                      </p>
                    )}
                  </div>
                  {canUpdate && it.status !== 'CANCELLED' && (
                    <div className="mt-3 flex flex-wrap gap-1.5">
                      {it.status === 'QUEUED' && (
                        <Button size="sm" onClick={() => onTransition(it.id, 'PREPARING')}>
                          Mulai
                        </Button>
                      )}
                      {(it.status === 'ACCEPTED' || it.status === 'PREPARING') && (
                        <Button size="sm" variant="success" onClick={() => onTransition(it.id, 'READY')}>
                          Selesai / Ready
                        </Button>
                      )}
                      {it.status === 'READY' && (
                        <Button size="sm" variant="secondary" onClick={() => onTransition(it.id, 'SERVED')}>
                          Disajikan
                        </Button>
                      )}
                      {it.status !== 'READY' && it.status !== 'SERVED' && (
                        <Button size="sm" variant="ghost" onClick={() => onFlagIssue(it.id)}>
                          Lapor Isu
                        </Button>
                      )}
                    </div>
                  )}
                </div>
              ))}
            </div>
          </div>
        );
      })}
    </div>
  );
};

// ─── ReceiptPreviewModal ──────────────────────────────────────
export const ReceiptPreviewModal: React.FC<{
  receipt: ReceiptRecord | null;
  onClose: () => void;
  onReprint?: (id: string) => void;
  onEmail?: (id: string, toEmail: string) => Promise<void>;
}> = ({ receipt, onClose, onReprint, onEmail }) => {
  const [emailInput, setEmailInput] = React.useState('');
  const [sendingEmail, setSendingEmail] = React.useState(false);
  const [emailStatus, setEmailStatus] = React.useState<{ type: 'success' | 'error'; message: string } | null>(null);

  React.useEffect(() => {
    setEmailInput('');
    setSendingEmail(false);
    setEmailStatus(null);
  }, [receipt?.id]);

  if (!receipt) return null;
  const s = receipt.snapshot;
  const handleSendEmail = async () => {
    if (!onEmail || !emailInput.trim()) return;
    setSendingEmail(true);
    setEmailStatus(null);
    try {
      const target = emailInput.trim();
      await onEmail(receipt.id, target);
      setEmailInput('');
      setEmailStatus({ type: 'success', message: `Struk terkirim ke ${target}.` });
    } catch (err: any) {
      setEmailStatus({
        type: 'error',
        message: err?.message || 'Gagal mengirim struk via email.',
      });
    } finally {
      setSendingEmail(false);
    }
  };
  return (
    <div className="fixed inset-0 z-50 bg-black/50 flex items-center justify-center p-4">
      <div className="bg-white rounded-xl max-w-sm w-full shadow-2xl border border-stone-200 overflow-hidden">
        <div id="printable-receipt" className="p-5 font-mono text-xs text-stone-900">
          <div className="text-center border-b border-dashed border-stone-400 pb-3">
            <p className="text-sm font-bold">{s.outlet_name}</p>
            {s.outlet_address && <p className="text-[11px]">{s.outlet_address}</p>}
            {s.outlet_phone && <p className="text-[11px]">Telp: {s.outlet_phone}</p>}
          </div>
          <div className="py-2 border-b border-dashed border-stone-400 space-y-0.5 text-[11px]">
            <div className="flex justify-between"><span>No. Struk:</span><span>{s.receipt_number}</span></div>
            <div className="flex justify-between"><span>Order:</span><span>{s.order_number}</span></div>
            {s.order_channel && (
              <div className="flex justify-between"><span>Channel:</span><span>{s.order_channel.replace(/^ONLINE_/, '')}</span></div>
            )}
            {s.external_order_ref && (
              <div className="flex justify-between font-semibold"><span>Ref:</span><span>{s.external_order_ref}</span></div>
            )}
            {s.cashier_name && (
              <div className="flex justify-between"><span>Kasir:</span><span>{s.cashier_name}</span></div>
            )}
            <div className="flex justify-between"><span>Waktu:</span><span>{formatDateTime(s.issued_at)}</span></div>
            <div className="flex justify-between"><span>Metode:</span><span>{s.payment_method} ({s.provider_mode})</span></div>
            {receipt.reprint_count > 0 && (
              <div className="text-center font-bold mt-1">*** CETAK ULANG #{receipt.reprint_count} ***</div>
            )}
          </div>
          <div className="py-2 border-b border-dashed border-stone-400 space-y-1.5">
            {s.items.map((it, idx) => (
              <div key={idx}>
                <div className="flex justify-between font-semibold">
                  <span>{it.quantity}× {it.name}</span>
                  <CurrencyText value={it.line_total} />
                </div>
                {it.modifiers?.length > 0 && (
                  <p className="text-[10px] text-stone-600 pl-3">{it.modifiers.join(', ')}</p>
                )}
              </div>
            ))}
          </div>
          <div className="py-2 space-y-0.5">
            <div className="flex justify-between"><span>Subtotal</span><CurrencyText value={s.subtotal} /></div>
            {parseFloat(s.discount_amount) > 0 && (
              <div className="flex justify-between"><span>Diskon</span><span>-<CurrencyText value={s.discount_amount} /></span></div>
            )}
            {parseFloat(s.loyalty_discount_amount) > 0 && (
              <div className="flex justify-between"><span>Diskon Poin</span><span>-<CurrencyText value={s.loyalty_discount_amount} /></span></div>
            )}
            <div className="flex justify-between"><span>Service</span><CurrencyText value={s.service_charge_amount} /></div>
            <div className="flex justify-between"><span>PPN</span><CurrencyText value={s.tax_amount} /></div>
            <div className="flex justify-between font-bold text-sm pt-1 border-t border-stone-300">
              <span>TOTAL</span><CurrencyText value={s.total_amount} />
            </div>
            {s.tendered_amount && (
              <>
                <div className="flex justify-between"><span>Tunai</span><CurrencyText value={s.tendered_amount} /></div>
                <div className="flex justify-between"><span>Kembali</span><CurrencyText value={s.change_amount} /></div>
              </>
            )}
          </div>
          <p className="text-center text-[11px] pt-3 border-t border-dashed border-stone-400">
            {s.footer || 'Terima kasih atas kunjungan Anda!'}
          </p>
        </div>
        {onEmail && (
          <div className="px-4 py-2.5 bg-stone-50 border-t border-stone-200 space-y-1.5">
            <div className="flex gap-2">
              <input
                type="email"
                placeholder="email.pelanggan@contoh.com"
                value={emailInput}
                onChange={(e) => setEmailInput(e.target.value)}
                className="flex-1 min-w-0 px-2.5 py-1.5 text-xs rounded-lg border border-stone-300 bg-white text-stone-900 focus:outline-none focus:ring-2 focus:ring-amber-500"
              />
              <Button
                size="sm"
                variant="secondary"
                disabled={sendingEmail || !emailInput.trim()}
                onClick={handleSendEmail}
              >
                {sendingEmail ? 'Kirim...' : 'Email'}
              </Button>
            </div>
            {emailStatus && (
              <p
                className={`text-[11px] font-medium ${
                  emailStatus.type === 'success' ? 'text-emerald-700' : 'text-red-600'
                }`}
              >
                {emailStatus.message}
              </p>
            )}
          </div>
        )}
        <div className="px-4 py-3 bg-stone-50 border-t border-stone-200 flex justify-end gap-2">
          <Button variant="secondary" size="sm" onClick={onClose}>Tutup</Button>
          {onReprint && (
            <Button size="sm" onClick={() => onReprint(receipt.id)}>
              Cetak Ulang (Audited)
            </Button>
          )}
        </div>
      </div>
    </div>
  );
};
