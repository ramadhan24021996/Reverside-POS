import React from 'react';
import { Loader2, Minus, Plus } from 'lucide-react';
import { formatIDR } from '../../lib/format';

// ─── Button ───────────────────────────────────────────────────
export interface ButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: 'primary' | 'secondary' | 'danger' | 'ghost' | 'success';
  size?: 'sm' | 'md' | 'lg';
  loading?: boolean;
}

export const Button: React.FC<ButtonProps> = ({
  variant = 'primary',
  size = 'md',
  loading = false,
  disabled,
  className = '',
  children,
  ...rest
}) => {
  const base =
    'inline-flex items-center justify-center gap-2 font-medium rounded-lg transition-colors focus:outline-none focus:ring-2 focus:ring-offset-1 disabled:opacity-50 disabled:cursor-not-allowed';
  const variants: Record<string, string> = {
    primary: 'bg-amber-600 text-white hover:bg-amber-700 focus:ring-amber-500',
    secondary: 'bg-white text-stone-700 border border-stone-300 hover:bg-stone-50 focus:ring-stone-400',
    danger: 'bg-red-600 text-white hover:bg-red-700 focus:ring-red-500',
    success: 'bg-emerald-600 text-white hover:bg-emerald-700 focus:ring-emerald-500',
    ghost: 'bg-transparent text-stone-600 hover:bg-stone-100 focus:ring-stone-300',
  };
  const sizes: Record<string, string> = {
    sm: 'px-3 py-1.5 text-xs',
    md: 'px-4 py-2 text-sm',
    lg: 'px-5 py-2.5 text-base',
  };
  return (
    <button
      disabled={disabled || loading}
      className={`${base} ${variants[variant]} ${sizes[size]} ${className}`}
      {...rest}
    >
      {loading && <Loader2 className="w-4 h-4 animate-spin" />}
      {children}
    </button>
  );
};

// ─── TextInput / NumberInput / Textarea / Select / Checkbox ───
export const TextInput: React.FC<React.InputHTMLAttributes<HTMLInputElement>> = ({
  className = '',
  ...rest
}) => (
  <input
    className={`w-full rounded-lg border border-stone-300 bg-white px-3 py-2 text-sm text-stone-900 placeholder:text-stone-400 focus:border-amber-500 focus:outline-none focus:ring-2 focus:ring-amber-500/20 disabled:bg-stone-100 ${className}`}
    {...rest}
  />
);

export const NumberInput: React.FC<React.InputHTMLAttributes<HTMLInputElement>> = ({
  className = '',
  ...rest
}) => (
  <input
    type="number"
    className={`w-full rounded-lg border border-stone-300 bg-white px-3 py-2 text-sm text-stone-900 tabular-nums focus:border-amber-500 focus:outline-none focus:ring-2 focus:ring-amber-500/20 ${className}`}
    {...rest}
  />
);

export const Textarea: React.FC<React.TextareaHTMLAttributes<HTMLTextAreaElement>> = ({
  className = '',
  ...rest
}) => (
  <textarea
    className={`w-full rounded-lg border border-stone-300 bg-white px-3 py-2 text-sm text-stone-900 placeholder:text-stone-400 focus:border-amber-500 focus:outline-none focus:ring-2 focus:ring-amber-500/20 ${className}`}
    {...rest}
  />
);

export const Select: React.FC<React.SelectHTMLAttributes<HTMLSelectElement>> = ({
  className = '',
  children,
  ...rest
}) => (
  <select
    className={`w-full rounded-lg border border-stone-300 bg-white px-3 py-2 text-sm text-stone-900 focus:border-amber-500 focus:outline-none focus:ring-2 focus:ring-amber-500/20 ${className}`}
    {...rest}
  >
    {children}
  </select>
);

export const Checkbox: React.FC<React.InputHTMLAttributes<HTMLInputElement>> = ({
  className = '',
  ...rest
}) => (
  <input
    type="checkbox"
    className={`h-4 w-4 rounded border-stone-300 text-amber-600 focus:ring-amber-500 ${className}`}
    {...rest}
  />
);

export const Label: React.FC<React.LabelHTMLAttributes<HTMLLabelElement>> = ({
  className = '',
  children,
  ...rest
}) => (
  <label className={`block text-xs font-medium text-stone-700 mb-1 ${className}`} {...rest}>
    {children}
  </label>
);

// ─── Badge & StatusDot ────────────────────────────────────────
export type BadgeTone = 'neutral' | 'amber' | 'green' | 'red' | 'blue' | 'purple';

export const StatusDot: React.FC<{ tone: BadgeTone }> = ({ tone }) => {
  const colors: Record<BadgeTone, string> = {
    neutral: 'bg-stone-400',
    amber: 'bg-amber-500',
    green: 'bg-emerald-500',
    red: 'bg-red-500',
    blue: 'bg-sky-500',
    purple: 'bg-violet-500',
  };
  return <span className={`inline-block w-2 h-2 rounded-full ${colors[tone]}`} aria-hidden="true" />;
};

export const Badge: React.FC<{ tone?: BadgeTone; dot?: boolean; children: React.ReactNode; className?: string }> = ({
  tone = 'neutral',
  dot = false,
  children,
  className = '',
}) => {
  const tones: Record<BadgeTone, string> = {
    neutral: 'bg-stone-100 text-stone-700 border-stone-200',
    amber: 'bg-amber-50 text-amber-800 border-amber-200',
    green: 'bg-emerald-50 text-emerald-800 border-emerald-200',
    red: 'bg-red-50 text-red-800 border-red-200',
    blue: 'bg-sky-50 text-sky-800 border-sky-200',
    purple: 'bg-violet-50 text-violet-800 border-violet-200',
  };
  return (
    <span
      className={`inline-flex items-center gap-1.5 px-2 py-0.5 rounded-full border text-xs font-medium whitespace-nowrap ${tones[tone]} ${className}`}
    >
      {dot && <StatusDot tone={tone} />}
      {children}
    </span>
  );
};

// ─── Card / Divider / Avatar / Spinner / Skeleton ─────────────
export const Card: React.FC<{ children: React.ReactNode; className?: string }> = ({
  children,
  className = '',
}) => (
  <div className={`bg-white border border-stone-200 rounded-xl shadow-sm ${className}`}>{children}</div>
);

export const Divider: React.FC<{ className?: string }> = ({ className = '' }) => (
  <hr className={`border-stone-200 ${className}`} />
);

export const Avatar: React.FC<{ name: string; size?: 'sm' | 'md' }> = ({ name, size = 'md' }) => {
  const initials = name
    .split(' ')
    .slice(0, 2)
    .map((p) => p[0])
    .join('')
    .toUpperCase();
  const sz = size === 'sm' ? 'w-7 h-7 text-xs' : 'w-9 h-9 text-sm';
  return (
    <div
      className={`${sz} rounded-full bg-amber-100 text-amber-800 font-semibold inline-flex items-center justify-center shrink-0`}
      aria-hidden="true"
    >
      {initials}
    </div>
  );
};

export const Spinner: React.FC<{ label?: string }> = ({ label = 'Memuat...' }) => (
  <div className="flex items-center justify-center gap-2 py-10 text-stone-500 text-sm">
    <Loader2 className="w-5 h-5 animate-spin text-amber-600" />
    <span>{label}</span>
  </div>
);

export const Skeleton: React.FC<{ className?: string }> = ({ className = 'h-6 w-full' }) => (
  <div className={`animate-pulse bg-stone-200 rounded ${className}`} />
);

// ─── CurrencyText ─────────────────────────────────────────────
export const CurrencyText: React.FC<{ value: string | number | undefined | null; className?: string }> = ({
  value,
  className = '',
}) => <span className={`tabular-nums ${className}`}>{formatIDR(value)}</span>;

// ─── QuantityStepper ──────────────────────────────────────────
export const QuantityStepper: React.FC<{
  value: number;
  onChange: (next: number) => void;
  min?: number;
  max?: number;
}> = ({ value, onChange, min = 1, max = 999 }) => (
  <div className="inline-flex items-center border border-stone-300 rounded-lg bg-white overflow-hidden">
    <button
      type="button"
      aria-label="Kurangi jumlah"
      onClick={() => onChange(Math.max(min, value - 1))}
      className="px-2 py-1 hover:bg-stone-100 text-stone-700"
    >
      <Minus className="w-3.5 h-3.5" />
    </button>
    <span className="px-2.5 py-1 text-sm font-semibold tabular-nums min-w-[2rem] text-center">
      {value}
    </span>
    <button
      type="button"
      aria-label="Tambah jumlah"
      onClick={() => onChange(Math.min(max, value + 1))}
      className="px-2 py-1 hover:bg-stone-100 text-stone-700"
    >
      <Plus className="w-3.5 h-3.5" />
    </button>
  </div>
);

// Helper mapping statuses to Badge tone + label
export function statusTone(status: string): BadgeTone {
  switch (status) {
    case 'AVAILABLE':
    case 'PAID':
    case 'SUCCEEDED':
    case 'READY':
    case 'SERVED':
    case 'COMPLETED':
    case 'CLOSED':
    case 'SUCCESS':
      return 'green';
    case 'OCCUPIED':
    case 'PREPARING':
    case 'IN_PREPARATION':
    case 'IN_PROGRESS':
    case 'PENDING':
    case 'PENDING_APPROVAL':
    case 'CLEANING':
    case 'RESERVED':
    case 'PARTIALLY_REFUNDED':
      return 'amber';
    case 'SUBMITTED':
    case 'QUEUED':
    case 'ACCEPTED':
    case 'OPEN':
      return 'blue';
    case 'CANCELLED':
    case 'REJECTED':
    case 'FAILED':
    case 'PAYMENT_FAILED':
    case 'OUT_OF_SERVICE':
    case 'REFUNDED':
    case 'DENIED':
      return 'red';
    default:
      return 'neutral';
  }
}
