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
  const [catName, setCatName] = useState('');
  const [catDesc, setCatDesc] = useState('');
  const [sku, setSku] = useState('');
  const [name, setName] = useState('');
  const [price, setPrice] = useState('');
  const [catId, setCatId] = useState('');
  const [station, setStation] = useState<'KITCHEN' | 'BAR'>('KITCHEN');
  const [editTarget, setEditTarget] = useState<Product | null>(null);
  const [editName, setEditName] = useState('');
  const [editPrice, setEditPrice] = useState('');
  const [editStation, setEditStation] = useState<'KITCHEN' | 'BAR'>('KITCHEN');
  const [editDesc, setEditDesc] = useState('');
  const [notice, setNotice] = useState<{ type: 'success' | 'error'; message: string } | null>(null);

  const load = useCallback(async () => {
    try {
      const [c, p] = await Promise.all([
        apiFetch<Category[]>('/categories'),
        apiFetch<Product[]>('/products'),
      ]);
      setCategories(c);
      setProducts(p);
      setCatId((prev) => prev || c[0]?.id || '');
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    load();
  }, [load]);

  const handleCreateCategory = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!catName.trim()) return;
    try {
      const res = await apiFetch<{ id: string }>('/categories', {
        method: 'POST',
        body: JSON.stringify({
          name: catName.trim(),
          description: catDesc.trim() || null,
        }),
      });
      setCatName('');
      setCatDesc('');
      if (res?.id) setCatId(res.id);
      setNotice({ type: 'success', message: 'Kategori baru ditambahkan.' });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!catId) {
      setNotice({ type: 'error', message: 'Buat dan pilih kategori terlebih dahulu.' });
      return;
    }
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

  const openEdit = (p: Product) => {
    setEditTarget(p);
    setEditName(p.name);
    setEditPrice(p.price);
    setEditStation(p.station_code === 'BAR' ? 'BAR' : 'KITCHEN');
    setEditDesc(p.description || '');
  };

  const handleSaveEdit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!editTarget) return;
    try {
      await apiFetch(`/products/${editTarget.id}`, {
        method: 'PATCH',
        body: JSON.stringify({
          name: editName.trim(),
          price: editPrice,
          station_code: editStation,
          description: editDesc.trim(),
        }),
      });
      setNotice({ type: 'success', message: `Menu "${editName.trim()}" berhasil diperbarui.` });
      setEditTarget(null);
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message || 'Gagal memperbarui menu.' });
    }
  };

  if (loading) return <Spinner />;

  return (
    <div className="space-y-4">
      {notice && <NotificationBanner type={notice.type} message={notice.message} onClose={() => setNotice(null)} />}

      {hasPermission('catalog.manage') && (
        <div className="space-y-4">
          <Card className="p-4">
            <h2 className="text-sm font-bold text-stone-900 mb-3">Tambah Kategori Menu</h2>
            <form onSubmit={handleCreateCategory} className="grid grid-cols-1 sm:grid-cols-4 gap-3 items-end">
              <FormField label="Nama Kategori">
                <TextInput placeholder="Contoh: Kopi / Makanan" value={catName} onChange={(e) => setCatName(e.target.value)} required />
              </FormField>
              <div className="sm:col-span-2">
                <FormField label="Deskripsi (opsional)">
                  <TextInput placeholder="Keterangan singkat kategori" value={catDesc} onChange={(e) => setCatDesc(e.target.value)} />
                </FormField>
              </div>
              <Button type="submit">
                <Plus className="w-4 h-4" /> Tambah Kategori
              </Button>
            </form>
            {categories.length > 0 && (
              <div className="flex flex-wrap gap-1.5 mt-3">
                {categories.map((c) => (
                  <Badge key={c.id} tone={c.is_active ? 'neutral' : 'red'}>{c.name}</Badge>
                ))}
              </div>
            )}
          </Card>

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
                <Select value={catId} onChange={(e) => setCatId(e.target.value)} required disabled={categories.length === 0}>
                  {categories.length === 0 && <option value="">— Buat kategori dulu —</option>}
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
              <Button type="submit" disabled={categories.length === 0} className="sm:col-span-6 sm:justify-self-end">
                <Plus className="w-4 h-4" /> Simpan Menu
              </Button>
            </form>
          </Card>
        </div>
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
            {products.length === 0 ? (
              <tr><td colSpan={7} className="px-4 py-6 text-center text-xs text-stone-400">Belum ada produk menu. Tambahkan kategori lalu produk di atas.</td></tr>
            ) : products.map((p) => (
              <tr key={p.id}>
                <td className="px-4 py-3 font-mono text-xs">{p.sku}</td>
                <td className="px-4 py-3 font-semibold text-stone-900">{p.name}</td>
                <td className="px-4 py-3 text-stone-600">{p.category_name}</td>
                <td className="px-4 py-3"><Badge tone={p.station_code === 'BAR' ? 'amber' : 'blue'}>{p.station_code}</Badge></td>
                <td className="px-4 py-3 text-right font-semibold"><CurrencyText value={p.price} /></td>
                <td className="px-4 py-3 text-center"><Badge tone={p.is_available ? 'green' : 'red'}>{p.is_available ? 'Tersedia' : 'Habis'}</Badge></td>
                <td className="px-4 py-3 text-right space-x-1 whitespace-nowrap">
                  {hasPermission('catalog.manage') && (
                    <>
                      <Button size="sm" variant="secondary" onClick={() => openEdit(p)}>
                        Edit
                      </Button>
                      <Button size="sm" variant="secondary" onClick={() => toggleAvail(p)}>
                        {p.is_available ? 'Set Habis' : 'Set Tersedia'}
                      </Button>
                    </>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </Card>

      {editTarget && (
        <div className="fixed inset-0 z-50 bg-black/50 flex items-center justify-center p-4">
          <form onSubmit={handleSaveEdit} className="bg-white rounded-xl max-w-md w-full p-5 shadow-2xl space-y-4">
            <div>
              <h3 className="text-base font-bold text-stone-900">Edit Produk Menu</h3>
              <p className="text-xs font-mono text-stone-500">{editTarget.sku}</p>
            </div>
            <FormField label="Nama Menu">
              <TextInput value={editName} onChange={(e) => setEditName(e.target.value)} required />
            </FormField>
            <div className="grid grid-cols-2 gap-3">
              <FormField label="Harga (IDR)">
                <NumberInput min="0" value={editPrice} onChange={(e) => setEditPrice(e.target.value)} required />
              </FormField>
              <FormField label="Stasiun">
                <Select value={editStation} onChange={(e) => setEditStation(e.target.value as any)}>
                  <option value="KITCHEN">KITCHEN</option>
                  <option value="BAR">BAR</option>
                </Select>
              </FormField>
            </div>
            <FormField label="Deskripsi (opsional)">
              <TextInput value={editDesc} onChange={(e) => setEditDesc(e.target.value)} />
            </FormField>
            <div className="flex justify-end gap-2">
              <Button type="button" variant="secondary" onClick={() => setEditTarget(null)}>Batal</Button>
              <Button type="submit" variant="primary">Simpan Perubahan</Button>
            </div>
          </form>
        </div>
      )}
    </div>
  );
};
