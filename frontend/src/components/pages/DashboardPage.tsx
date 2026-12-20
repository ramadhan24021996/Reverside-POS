import React, { useEffect, useState, useCallback } from 'react';
import { DollarSign, ShoppingBag, Grid3X3, AlertTriangle, ChefHat, Wine } from 'lucide-react';
import { Card, CurrencyText, Spinner, Badge } from '../atoms';
import { MetricCard, NotificationBanner } from '../molecules';
import { apiFetch } from '../../lib/api';
import type { PageKey } from '../organisms';

interface DashboardData {
  today_sales: string;
  today_transactions: number;
  active_orders: number;
  occupied_tables: number;
  total_tables: number;
  low_stock_count: number;
  kitchen_queue: number;
  bar_queue: number;
  payment_breakdown: { method: string; tx_count: number; total: string }[];
  top_products: { name: string; qty: number; revenue: string }[];
}

export const DashboardPage: React.FC<{ refreshSignal: number; onNavigate: (p: PageKey) => void }> = ({
  refreshSignal,
  onNavigate,
}) => {
  const [data, setData] = useState<DashboardData | null>(null);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    try {
      const res = await apiFetch<DashboardData>('/reports/dashboard');
      setData(res);
      setError(null);
    } catch (e: any) {
      setError(e.message);
    }
  }, []);

  useEffect(() => {
    load();
  }, [load, refreshSignal]);

  if (error) return <NotificationBanner type="error" message={error} />;
  if (!data) return <Spinner label="Memuat dashboard..." />;

  return (
    <div className="space-y-6">
      <div className="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-4">
        <MetricCard
          label="Penjualan Hari Ini"
          value={<CurrencyText value={data.today_sales} />}
          sublabel={`${data.today_transactions} transaksi lunas`}
          icon={<DollarSign className="w-5 h-5" />}
          tone="green"
        />
        <MetricCard
          label="Order Aktif"
          value={data.active_orders}
          sublabel="Draft, antrian & diproses"
          icon={<ShoppingBag className="w-5 h-5" />}
          tone="amber"
        />
        <MetricCard
          label="Okupansi Meja"
          value={`${data.occupied_tables} / ${data.total_tables}`}
          sublabel="Meja terisi saat ini"
          icon={<Grid3X3 className="w-5 h-5" />}
        />
        <MetricCard
          label="Peringatan Stok Rendah"
          value={data.low_stock_count}
          sublabel="Bahan di bawah batas minimum"
          icon={<AlertTriangle className="w-5 h-5" />}
          tone={data.low_stock_count > 0 ? 'red' : 'green'}
        />
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        <button
          type="button"
          onClick={() => onNavigate('kitchen')}
          className="text-left"
        >
          <Card className="p-4 hover:border-amber-400 transition-colors flex items-center justify-between">
            <div className="flex items-center gap-3">
              <div className="p-3 rounded-xl bg-sky-100 text-sky-700">
                <ChefHat className="w-6 h-6" />
              </div>
              <div>
                <p className="text-sm font-bold text-stone-900">Antrian Dapur (KDS)</p>
                <p className="text-xs text-stone-500">Item makanan menunggu / sedang dimasak</p>
              </div>
            </div>
            <Badge tone={data.kitchen_queue > 0 ? 'amber' : 'green'}>{data.kitchen_queue} item</Badge>
          </Card>
        </button>
        <button type="button" onClick={() => onNavigate('bar')} className="text-left">
          <Card className="p-4 hover:border-amber-400 transition-colors flex items-center justify-between">
            <div className="flex items-center gap-3">
              <div className="p-3 rounded-xl bg-amber-100 text-amber-700">
                <Wine className="w-6 h-6" />
              </div>
              <div>
                <p className="text-sm font-bold text-stone-900">Antrian Bar (BDS)</p>
                <p className="text-xs text-stone-500">Item minuman menunggu / sedang diracik</p>
              </div>
            </div>
            <Badge tone={data.bar_queue > 0 ? 'amber' : 'green'}>{data.bar_queue} item</Badge>
          </Card>
        </button>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <Card className="p-4">
          <h2 className="text-sm font-bold text-stone-900 mb-3">Ringkasan Metode Pembayaran</h2>
          {data.payment_breakdown.length === 0 ? (
            <p className="text-xs text-stone-400 py-6 text-center">Belum ada pembayaran selesai.</p>
          ) : (
            <div className="space-y-2.5">
              {data.payment_breakdown.map((p) => (
                <div key={p.method} className="flex items-center justify-between text-sm border-b border-stone-100 pb-2 last:border-b-0">
                  <div>
                    <span className="font-semibold text-stone-800">{p.method}</span>
                    <span className="text-xs text-stone-400 ml-2">({p.tx_count} tx)</span>
                  </div>
                  <CurrencyText value={p.total} className="font-bold text-stone-900" />
                </div>
              ))}
            </div>
          )}
        </Card>

        <Card className="p-4">
          <h2 className="text-sm font-bold text-stone-900 mb-3">Produk Terlaris</h2>
          {data.top_products.length === 0 ? (
            <p className="text-xs text-stone-400 py-6 text-center">Belum ada data penjualan produk.</p>
          ) : (
            <div className="space-y-2.5">
              {data.top_products.map((p, idx) => (
                <div key={p.name} className="flex items-center justify-between text-sm border-b border-stone-100 pb-2 last:border-b-0">
                  <div className="flex items-center gap-2">
                    <span className="w-5 h-5 rounded-full bg-amber-100 text-amber-800 text-[11px] font-bold flex items-center justify-center">
                      {idx + 1}
                    </span>
                    <span className="font-medium text-stone-800">{p.name}</span>
                  </div>
                  <div className="text-right">
                    <span className="text-xs text-stone-500 mr-3">{p.qty}x</span>
                    <CurrencyText value={p.revenue} className="font-bold text-stone-900" />
                  </div>
                </div>
              ))}
            </div>
          )}
        </Card>
      </div>
    </div>
  );
};
