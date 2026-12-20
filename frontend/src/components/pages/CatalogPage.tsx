import React, { useEffect, useState, useCallback } from 'react';
import { Plus } from 'lucide-react';
import { Badge, Button, Card, CurrencyText, NumberInput, Select, Spinner, TextInput } from '../atoms';
import { FormField, NotificationBanner } from '../molecules';
import { apiFetch } from '../../lib/api';
import { useAuth } from '../../hooks/useAuth';
import type { Category, Product } from '../../types';

export const CatalogPage: React.FC = () => {
  const { hasPermission } = useAuth();
  const [categories, setCategories] = useState<Category[]>([]);
  const [products, setProducts] = useState<Product[]>([]);
  const [loading, setLoading] = useState(true);
  const [sku, setSku] = useState('');
  const [name, setName] = useState('');
  const [price, setPrice] = useState('');
  const [catId, setCatId] = useState('');
  const [station, setStation] = useState<'KITCHEN' | 'BAR'>('KITCHEN');
  const [notice, setNotice] = useState<{ type: 'success' | 'error'; message: string } | null>(null);

  const load = useCallback(async () => {
    try {
      const [c, p] = await Promise.all([
        apiFetch<Category[]>('/categories'),
        apiFetch<Product[]>('/products'),
      ]);
      setCategories(c);
      setProducts(p);
      if (!catId && c[0]) setCatId(c[0].id);
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setLoading(false);
    }
  }, [catId]);

  useEffect(() => {
    load();
  }, [load]);

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await apiFetch('/products', {
        method: 'POST',
        body: JSON.stringify({ category_id: catId, station_code: station, sku, name, price }),
      });
      setSku('');
      setName('');
      setPrice('');
      setNotice({ type: 'success', message: 'Produk baru ditambahkan.' });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const toggleAvail = async (p: Product) => {
    try {
      await apiFetch(`/products/${p.id}`, {
        method: 'PATCH',
        body: JSON.stringify({ is_available: !p.is_available }),
      });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  if (loading) return <Spinner />;

  return (
    <div className="space-y-4">
      {notice && <NotificationBanner type={notice.type} message={notice.message} onClose={() => setNotice(null)} />}

      {hasPermission('catalog.manage') && (
        <Card className="p-4">
          <h2 className="text-sm font-bold text-stone-900 mb-3">Tambah Produk Menu</h2>
          <form onSubmit={handleCreate} className="grid grid-cols-1 sm:grid-cols-6 gap-3 items-end">
            <FormField label="SKU">
              <TextInput placeholder="BEV-099" value={sku} onChange={(e) => setSku(e.target.value)} required />
            </FormField>
            <div className="sm:col-span-2">
              <FormField label="Nama Menu">
                <TextInput value={name} onChange={(e) => setName(e.target.value)} required />
              </FormField>
            </div>
            <FormField label="Kategori">
              <Select value={catId} onChange={(e) => setCatId(e.target.value)}>
                {categories.map((c) => <option key={c.id} value={c.id}>{c.name}</option>)}
              </Select>
            </FormField>
            <FormField label="Stasiun">
              <Select value={station} onChange={(e) => setStation(e.target.value as any)}>
                <option value="KITCHEN">KITCHEN</option>
                <option value="BAR">BAR</option>
              </Select>
            </FormField>
            <FormField label="Harga (IDR)">
              <NumberInput value={price} onChange={(e) => setPrice(e.target.value)} required />
            </FormField>
            <Button type="submit" className="sm:col-span-6 sm:justify-self-end">
              <Plus className="w-4 h-4" /> Simpan Menu
            </Button>
          </form>
        </Card>
      )}

      <Card className="overflow-x-auto">
        <table className="w-full text-sm">
          <thead className="bg-stone-50 text-xs text-stone-500 uppercase border-b border-stone-200">
            <tr>
              <th className="px-4 py-3 text-left">SKU</th>
              <th className="px-4 py-3 text-left">Nama Menu</th>
              <th className="px-4 py-3 text-left">Kategori</th>
              <th className="px-4 py-3 text-left">Stasiun</th>
              <th className="px-4 py-3 text-right">Harga</th>
              <th className="px-4 py-3 text-center">Status</th>
              <th className="px-4 py-3 text-right">Aksi</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-stone-100">
            {products.map((p) => (
              <tr key={p.id}>
                <td className="px-4 py-3 font-mono text-xs">{p.sku}</td>
                <td className="px-4 py-3 font-semibold text-stone-900">{p.name}</td>
                <td className="px-4 py-3 text-stone-600">{p.category_name}</td>
                <td className="px-4 py-3"><Badge tone={p.station_code === 'BAR' ? 'amber' : 'blue'}>{p.station_code}</Badge></td>
                <td className="px-4 py-3 text-right font-semibold"><CurrencyText value={p.price} /></td>
                <td className="px-4 py-3 text-center"><Badge tone={p.is_available ? 'green' : 'red'}>{p.is_available ? 'Tersedia' : 'Habis'}</Badge></td>
                <td className="px-4 py-3 text-right">
                  {hasPermission('catalog.manage') && (
                    <Button size="sm" variant="secondary" onClick={() => toggleAvail(p)}>
                      {p.is_available ? 'Set Habis' : 'Set Tersedia'}
                    </Button>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </Card>
    </div>
  );
};
