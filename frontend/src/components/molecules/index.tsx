import React from 'react';
import { AlertCircle, CheckCircle2, Info, Search, X, Coffee, UtensilsCrossed } from 'lucide-react';
import {
  Badge,
  Button,
  Card,
  CurrencyText,
  Label,
  QuantityStepper,
  TextInput,
  statusTone,
} from '../atoms';
import type { CartItem, DiningTable, Product } from '../../types';

// ─── FormField ────────────────────────────────────────────────
export const FormField: React.FC<{
  label: string;
  error?: string;
  hint?: string;
  children: React.ReactNode;
}> = ({ label, error, hint, children }) => (
  <div>
    <Label>{label}</Label>
    {children}
    {error && <p className="mt-1 text-xs text-red-600">{error}</p>}
    {!error && hint && <p className="mt-1 text-xs text-stone-500">{hint}</p>}
  </div>
);

// ─── SearchField ──────────────────────────────────────────────
export const SearchField: React.FC<{
  value: string;
  onChange: (v: string) => void;
  placeholder?: string;
}> = ({ value, onChange, placeholder = 'Cari...' }) => (
  <div className="relative">
    <Search className="w-4 h-4 text-stone-400 absolute left-3 top-1/2 -translate-y-1/2" />
    <TextInput
      value={value}
      onChange={(e) => onChange(e.target.value)}
      placeholder={placeholder}
      className="pl-9 pr-8"
    />
    {value && (
      <button
        type="button"
        aria-label="Hapus pencarian"
        onClick={() => onChange('')}
        className="absolute right-2.5 top-1/2 -translate-y-1/2 text-stone-400 hover:text-stone-600"
      >
        <X className="w-4 h-4" />
      </button>
    )}
  </div>
);

// ─── MetricCard ───────────────────────────────────────────────
export const MetricCard: React.FC<{
  label: string;
  value: React.ReactNode;
  sublabel?: string;
  icon?: React.ReactNode;
  tone?: 'default' | 'amber' | 'green' | 'red';
}> = ({ label, value, sublabel, icon, tone = 'default' }) => {
  const accent: Record<string, string> = {
    default: 'bg-stone-100 text-stone-700',
    amber: 'bg-amber-100 text-amber-700',
    green: 'bg-emerald-100 text-emerald-700',
    red: 'bg-red-100 text-red-700',
  };
  return (
    <Card className="p-4 flex items-start justify-between gap-3">
      <div>
        <p className="text-xs font-medium text-stone-500 uppercase tracking-wide">{label}</p>
        <div className="mt-1.5 text-2xl font-bold text-stone-900 tabular-nums">{value}</div>
        {sublabel && <p className="mt-1 text-xs text-stone-500">{sublabel}</p>}
      </div>
      {icon && <div className={`p-2.5 rounded-lg shrink-0 ${accent[tone]}`}>{icon}</div>}
    </Card>
  );
};

// ─── NotificationBanner ───────────────────────────────────────
export const NotificationBanner: React.FC<{
  type: 'info' | 'success' | 'warning' | 'error';
  message: string;
  onClose?: () => void;
}> = ({ type, message, onClose }) => {
  const styles = {
    info: 'bg-sky-50 border-sky-200 text-sky-900',
    success: 'bg-emerald-50 border-emerald-200 text-emerald-900',
    warning: 'bg-amber-50 border-amber-200 text-amber-900',
    error: 'bg-red-50 border-red-200 text-red-900',
  };
  const Icon = type === 'success' ? CheckCircle2 : type === 'info' ? Info : AlertCircle;
  return (
    <div className={`flex items-start gap-2.5 rounded-lg border px-3.5 py-2.5 text-sm ${styles[type]}`} role="alert">
      <Icon className="w-4 h-4 mt-0.5 shrink-0" />
      <span className="flex-1">{message}</span>
      {onClose && (
        <button type="button" onClick={onClose} aria-label="Tutup" className="opacity-70 hover:opacity-100">
          <X className="w-4 h-4" />
        </button>
      )}
    </div>
  );
};

// ─── EmptyState ───────────────────────────────────────────────
export const EmptyState: React.FC<{ title: string; description?: string; action?: React.ReactNode }> = ({
  title,
  description,
  action,
}) => (
  <div className="flex flex-col items-center justify-center text-center py-12 px-4 text-stone-500">
    <p className="text-sm font-semibold text-stone-700">{title}</p>
    {description && <p className="text-xs mt-1 max-w-sm">{description}</p>}
    {action && <div className="mt-4">{action}</div>}
  </div>
);

// ─── ProductTile ──────────────────────────────────────────────
export const ProductTile: React.FC<{
  product: Product;
  onSelect: (p: Product) => void;
}> = ({ product, onSelect }) => (
  <button
    type="button"
    disabled={!product.is_available}
    onClick={() => onSelect(product)}
    className={`text-left p-3 rounded-xl border transition-all flex flex-col justify-between min-h-[112px] ${
      product.is_available
        ? 'bg-white border-stone-200 hover:border-amber-500 hover:shadow-md active:scale-[0.98]'
        : 'bg-stone-100 border-stone-200 opacity-60 cursor-not-allowed'
    }`}
  >
    <div className="flex items-start justify-between gap-2">
      <span className="font-semibold text-sm text-stone-900 leading-snug line-clamp-2">
        {product.name}
      </span>
      <span
        className={`p-1 rounded-md shrink-0 ${
          product.station_code === 'BAR' ? 'bg-amber-50 text-amber-700' : 'bg-sky-50 text-sky-700'
        }`}
        title={`Stasiun ${product.station_code}`}
      >
        {product.station_code === 'BAR' ? (
          <Coffee className="w-3.5 h-3.5" />
        ) : (
          <UtensilsCrossed className="w-3.5 h-3.5" />
        )}
      </span>
    </div>
    <div className="mt-3 flex items-center justify-between">
      <CurrencyText value={product.price} className="text-sm font-bold text-amber-700" />
      {!product.is_available ? (
        <Badge tone="red">Habis</Badge>
      ) : (
        <span className="text-[10px] font-medium text-stone-400">{product.sku}</span>
      )}
    </div>
  </button>
);

// ─── OrderLineItem ────────────────────────────────────────────
export const OrderLineItem: React.FC<{
  item: CartItem;
  onQtyChange: (qty: number) => void;
  onRemove: () => void;
}> = ({ item, onQtyChange, onRemove }) => {
  const modSum = item.selectedModifiers.reduce((acc, m) => acc + parseFloat(m.price_delta), 0);
  const unitTotal = parseFloat(item.product.price) + modSum;
  return (
    <div className="py-2.5 border-b border-stone-100 last:border-b-0">
      <div className="flex items-start justify-between gap-2">
        <div className="min-w-0">
          <div className="flex items-center gap-1.5">
            <span className="text-sm font-semibold text-stone-900 truncate">{item.product.name}</span>
            <Badge tone={item.product.station_code === 'BAR' ? 'amber' : 'blue'} className="text-[10px]">
              {item.product.station_code}
            </Badge>
          </div>
          {item.selectedModifiers.length > 0 && (
            <p className="text-xs text-stone-500 mt-0.5">
              {item.selectedModifiers.map((m) => m.name).join(', ')}
            </p>
          )}
          {item.notes && <p className="text-xs italic text-amber-700 mt-0.5">“{item.notes}”</p>}
        </div>
        <button
          type="button"
          onClick={onRemove}
          aria-label="Hapus item"
          className="text-stone-400 hover:text-red-600 p-0.5"
        >
          <X className="w-4 h-4" />
        </button>
      </div>
      <div className="mt-2 flex items-center justify-between">
        <QuantityStepper value={item.quantity} onChange={onQtyChange} />
        <CurrencyText value={unitTotal * item.quantity} className="text-sm font-semibold text-stone-900" />
      </div>
    </div>
  );
};

// ─── TableStatusCard ──────────────────────────────────────────
export const TableStatusCard: React.FC<{
  table: DiningTable;
  selected?: boolean;
  onClick: (t: DiningTable) => void;
}> = ({ table, selected, onClick }) => (
  <button
    type="button"
    onClick={() => onClick(table)}
    className={`p-3.5 rounded-xl border text-left transition-all ${
      selected
        ? 'border-amber-600 bg-amber-50 ring-2 ring-amber-500/30'
        : 'border-stone-200 bg-white hover:border-amber-400'
    }`}
  >
    <div className="flex items-center justify-between">
      <span className="text-lg font-bold text-stone-900">{table.table_code}</span>
      <Badge tone={statusTone(table.status)} dot>
        {table.status}
      </Badge>
    </div>
    <p className="text-xs text-stone-500 mt-1">
      {table.area_name} · {table.capacity} kursi
    </p>
    {table.order_number && (
      <div className="mt-2 pt-2 border-t border-stone-100 flex items-center justify-between text-xs">
        <span className="font-medium text-stone-700">{table.order_number}</span>
        <CurrencyText value={table.order_total} className="font-semibold text-amber-700" />
      </div>
    )}
  </button>
);

// ─── PriceBreakdown ───────────────────────────────────────────
export const PriceBreakdown: React.FC<{
  subtotal: number;
  discount?: number;
  loyaltyDiscount?: number;
  serviceCharge?: number;
  tax?: number;
  total: number;
  note?: string;
}> = ({ subtotal, discount = 0, loyaltyDiscount = 0, serviceCharge = 0, tax = 0, total, note }) => (
  <div className="space-y-1.5 text-sm">
    <div className="flex justify-between text-stone-600">
      <span>Subtotal</span>
      <CurrencyText value={subtotal} />
    </div>
    {discount > 0 && (
      <div className="flex justify-between text-emerald-700">
        <span>Diskon</span>
        <span>-<CurrencyText value={discount} /></span>
      </div>
    )}
    {loyaltyDiscount > 0 && (
      <div className="flex justify-between text-emerald-700">
        <span>Diskon Poin</span>
        <span>-<CurrencyText value={loyaltyDiscount} /></span>
      </div>
    )}
    {serviceCharge > 0 && (
      <div className="flex justify-between text-stone-600">
        <span>Service Charge</span>
        <CurrencyText value={serviceCharge} />
      </div>
    )}
    {tax > 0 && (
      <div className="flex justify-between text-stone-600">
        <span>PPN / Pajak</span>
        <CurrencyText value={tax} />
      </div>
    )}
    <div className="flex justify-between pt-2 border-t border-stone-200 font-bold text-base text-stone-900">
      <span>Total</span>
      <CurrencyText value={total} className="text-amber-700" />
    </div>
    {note && <p className="text-[11px] text-stone-400">{note}</p>}
  </div>
);

// ─── StockLevelIndicator ──────────────────────────────────────
export const StockLevelIndicator: React.FC<{ quantity: string; minStock: string; unit: string }> = ({
  quantity,
  minStock,
  unit,
}) => {
  const q = parseFloat(quantity);
  const m = parseFloat(minStock);
  const isNeg = q < 0;
  const isLow = q <= m;
  return (
    <Badge tone={isNeg ? 'red' : isLow ? 'amber' : 'green'} dot>
      {parseFloat(quantity).toLocaleString('id-ID')} {unit}
      {isNeg ? ' (Negatif)' : isLow ? ' (Rendah)' : ''}
    </Badge>
  );
};

// ─── ConfirmationDialog ───────────────────────────────────────
export const ConfirmationDialog: React.FC<{
  open: boolean;
  title: string;
  description?: string;
  confirmLabel?: string;
  cancelLabel?: string;
  danger?: boolean;
  onConfirm: () => void;
  onCancel: () => void;
  children?: React.ReactNode;
}> = ({
  open,
  title,
  description,
  confirmLabel = 'Konfirmasi',
  cancelLabel = 'Batal',
  danger = false,
  onConfirm,
  onCancel,
  children,
}) => {
  if (!open) return null;
  return (
    <div className="fixed inset-0 z-50 bg-black/40 flex items-center justify-center p-4">
      <div className="bg-white rounded-xl max-w-md w-full p-5 shadow-xl border border-stone-200">
        <h3 className="text-base font-bold text-stone-900">{title}</h3>
        {description && <p className="text-sm text-stone-600 mt-1">{description}</p>}
        {children && <div className="mt-3">{children}</div>}
        <div className="mt-5 flex justify-end gap-2">
          <Button variant="secondary" onClick={onCancel}>
            {cancelLabel}
          </Button>
          <Button variant={danger ? 'danger' : 'primary'} onClick={onConfirm}>
            {confirmLabel}
          </Button>
        </div>
      </div>
    </div>
  );
};
