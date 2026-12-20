import React, { useEffect, useState, useCallback } from 'react';
import { Badge, Button, Card, CurrencyText, Spinner, TextInput } from '../atoms';
import { FormField, MetricCard } from '../molecules';
import { apiFetch } from '../../lib/api';

export const ReportsPage: React.FC = () => {
  const [from, setFrom] = useState(() => {
    const d = new Date();
    d.setDate(d.getDate() - 30);
    return d.toISOString().slice(0, 10);
  });
  const [to, setTo] = useState(() => new Date().toISOString().slice(0, 10));
  const [sales, setSales] = useState<any | null>(null);
  const [products, setProducts] = useState<any[]>([]);
  const [payments, setPayments] = useState<any[]>([]);
  const [voidsRefunds, setVoidsRefunds] = useState<any | null>(null);
  const [loading, setLoading] = useState(true);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const q = `?from=${from}&to=${to}`;
      const [s, p, pm, vr] = await Promise.all([
        apiFetch(`/reports/sales${q}`),
        apiFetch<any[]>(`/reports/products${q}`),
        apiFetch<any[]>(`/reports/payments${q}`),
        apiFetch(`/reports/voids-refunds${q}`),
      ]);
      setSales(s);
      setProducts(p);
      setPayments(pm);
      setVoidsRefunds(vr);
    } finally {
      setLoading(false);
    }
  }, [from, to]);

  useEffect(() => {
    load();
  }, [load]);

  if (loading || !sales) return <Spinner label="Menghitung rekonsiliasi laporan..." />;

  return (
    <div className="space-y-4">
      <Card className="p-4 flex flex-wrap items-end gap-3">
        <FormField label="Dari Tanggal"><TextInput type="date" value={from} onChange={(e) => setFrom(e.target.value)} /></FormField>
        <FormField label="Sampai Tanggal"><TextInput type="date" value={to} onChange={(e) => setTo(e.target.value)} /></FormField>
        <Button onClick={load}>Terapkan Filter</Button>
        <div className="ml-auto">
          <Badge tone={sales.reconciled ? 'green' : 'amber'}>
            {sales.reconciled ? 'Terekonsiliasi dengan Ledger' : 'Perlu Cek Selisih'}
          </Badge>
        </div>
      </Card>

      <div className="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-4">
        <MetricCard label="Penjualan Kotor" value={<CurrencyText value={sales.gross_sales} />} sublabel={`${sales.order_count} order lunas`} />
        <MetricCard label="Diskon & Void" value={<CurrencyText value={sales.total_discounts} />} sublabel={`${sales.void_count} order void`} tone="amber" />
        <MetricCard label="Total Refund" value={<CurrencyText value={sales.total_refunds} />} tone="red" />
        <MetricCard label="Penjualan Bersih" value={<CurrencyText value={sales.net_sales} />} sublabel={`PPN: Rp ${parseFloat(sales.total_tax).toLocaleString('id-ID')}`} tone="green" />
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <Card className="overflow-x-auto">
          <div className="px-4 py-3 border-b border-stone-200 font-bold text-sm">Penjualan per Produk</div>
          <table className="w-full text-sm">
            <thead className="bg-stone-50 text-xs text-stone-500 uppercase">
              <tr><th className="px-4 py-2 text-left">Menu</th><th className="px-4 py-2 text-right">Qty</th><th className="px-4 py-2 text-right">Revenue</th></tr>
            </thead>
            <tbody className="divide-y divide-stone-100">
              {products.map((p) => (
                <tr key={p.sku}>
                  <td className="px-4 py-2">{p.product_name} <span className="text-[10px] text-stone-400">({p.station_code})</span></td>
                  <td className="px-4 py-2 text-right">{p.qty_sold}</td>
                  <td className="px-4 py-2 text-right font-semibold"><CurrencyText value={p.revenue} /></td>
                </tr>
              ))}
            </tbody>
          </table>
        </Card>

        <Card className="overflow-x-auto">
          <div className="px-4 py-3 border-b border-stone-200 font-bold text-sm">Metode Pembayaran</div>
          <table className="w-full text-sm">
            <thead className="bg-stone-50 text-xs text-stone-500 uppercase">
              <tr><th className="px-4 py-2 text-left">Metode</th><th className="px-4 py-2 text-left">Status</th><th className="px-4 py-2 text-right">Total</th></tr>
            </thead>
            <tbody className="divide-y divide-stone-100">
              {payments.map((p, idx) => (
                <tr key={idx}>
                  <td className="px-4 py-2 font-medium">{p.method} ({p.tx_count})</td>
                  <td className="px-4 py-2"><Badge tone="neutral">{p.status}</Badge></td>
                  <td className="px-4 py-2 text-right font-semibold"><CurrencyText value={p.total_amount} /></td>
                </tr>
              ))}
            </tbody>
          </table>
        </Card>
      </div>

      {voidsRefunds && (
        <Card className="p-4">
          <h3 className="text-sm font-bold mb-2">Void &amp; Refund</h3>
          <div className="grid grid-cols-1 md:grid-cols-2 gap-4 text-xs">
            <div>
              <p className="font-semibold text-stone-700 mb-1">Void ({voidsRefunds.voids.length})</p>
              {voidsRefunds.voids.map((v: any) => (
                <div key={v.order_number} className="border-b border-stone-100 py-1.5 flex justify-between">
                  <span>{v.order_number} — {v.reason}</span>
                  <CurrencyText value={v.total_amount} />
                </div>
              ))}
            </div>
            <div>
              <p className="font-semibold text-stone-700 mb-1">Refund ({voidsRefunds.refunds.length})</p>
              {voidsRefunds.refunds.map((r: any, idx: number) => (
                <div key={idx} className="border-b border-stone-100 py-1.5 flex justify-between">
                  <span>{r.order_number} ({r.actor_name}) — {r.reason}</span>
                  <CurrencyText value={r.amount} className="text-red-600 font-semibold" />
                </div>
              ))}
            </div>
          </div>
        </Card>
      )}
    </div>
  );
};
