import React, { useEffect, useState, useCallback } from 'react';
import { Plus, Trash2, Pencil, SlidersHorizontal } from 'lucide-react';
import { Badge, Button, Card, Checkbox, CurrencyText, NumberInput, Select, Spinner, TextInput } from '../atoms';
import { FormField, NotificationBanner } from '../molecules';
import { apiFetch } from '../../lib/api';
import { useAuth } from '../../hooks/useAuth';
import type { Category, ModifierGroup, Product } from '../../types';

interface ModifierOptionDraft {
  name: string;
  price_delta: string;
}

export const CatalogPage: React.FC = () => {
  const { hasPermission } = useAuth();
  const canManage = hasPermission('catalog.manage');

  const [categories, setCategories] = useState<Category[]>([]);
  const [products, setProducts] = useState<Product[]>([]);
  const [modifierGroups, setModifierGroups] = useState<ModifierGroup[]>([]);
  const [loading, setLoading] = useState(true);

  const [catName, setCatName] = useState('');
  const [catDesc, setCatDesc] = useState('');
  const [editCat, setEditCat] = useState<Category | null>(null);
  const [editCatName, setEditCatName] = useState('');
  const [editCatDesc, setEditCatDesc] = useState('');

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

  const [modTargetProd, setModTargetProd] = useState<Product | null>(null);
  const [pickedGroupIds, setPickedGroupIds] = useState<string[]>([]);

  const [newModName, setNewModName] = useState('');
  const [newModMin, setNewMin] = useState('0');
  const [newModMax, setNewModMax] = useState('1');
  const [newModReq, setNewModReq] = useState(false);
  const [newModOpts, setNewModOpts] = useState<ModifierOptionDraft[]>([
    { name: '', price_delta: '0' },
  ]);

  const [notice, setNotice] = useState<{ type: 'success' | 'error'; message: string } | null>(null);

  const load = useCallback(async () => {
    try {
      const [c, p, m] = await Promise.all([
        apiFetch<Category[]>('/categories'),
        apiFetch<Product[]>('/products'),
        apiFetch<ModifierGroup[]>('/modifiers'),
      ]);
      setCategories(c);
      setProducts(p);
      setModifierGroups(m);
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

  const handleSaveEditCategory = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!editCat) return;
    try {
      await apiFetch(`/categories/${editCat.id}`, {
        method: 'PATCH',
        body: JSON.stringify({
          name: editCatName.trim(),
          description: editCatDesc.trim(),
        }),
      });
      setNotice({ type: 'success', message: `Kategori "${editCatName.trim()}" diperbarui.` });
      setEditCat(null);
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleDeleteCategory = async (c: Category) => {
    try {
      await apiFetch(`/categories/${c.id}`, { method: 'DELETE' });
      setNotice({ type: 'success', message: `Kategori "${c.name}" dihapus.` });
      if (catId === c.id) setCatId('');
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

  const handleDeleteProduct = async (p: Product) => {
    try {
      await apiFetch(`/products/${p.id}`, { method: 'DELETE' });
      setNotice({ type: 'success', message: `Menu "${p.name}" dinonaktifkan/dihapus.` });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message || 'Gagal menghapus menu.' });
    }
  };

  const openProductModifiers = (p: Product) => {
    setModTargetProd(p);
    setPickedGroupIds((p.modifier_groups || []).map((g) => g.id));
  };

  const handleSaveProductModifiers = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!modTargetProd) return;
    try {
      await apiFetch(`/products/${modTargetProd.id}/modifiers`, {
        method: 'PUT',
        body: JSON.stringify({ modifier_group_ids: pickedGroupIds }),
      });
      setNotice({ type: 'success', message: `Modifier untuk "${modTargetProd.name}" disimpan.` });
      setModTargetProd(null);
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message || 'Gagal menyimpan modifier produk.' });
    }
  };

  const handleCreateModifierGroup = async (e: React.FormEvent) => {
    e.preventDefault();
    const cleanOpts = newModOpts
      .filter((o) => o.name.trim().length > 0)
      .map((o) => ({ name: o.name.trim(), price_delta: o.price_delta || '0' }));
    if (!newModName.trim() || cleanOpts.length === 0) {
      setNotice({ type: 'error', message: 'Nama grup modifier dan minimal 1 opsi wajib diisi.' });
      return;
    }
    try {
      await apiFetch('/modifiers', {
        method: 'POST',
        body: JSON.stringify({
          name: newModName.trim(),
          min_select: parseInt(newModMin, 10) || 0,
          max_select: parseInt(newModMax, 10) || 1,
          is_required: newModReq,
          options: cleanOpts,
        }),
      });
      setNewModName('');
      setNewMin('0');
      setNewModMax('1');
      setNewModReq(false);
      setNewModOpts([{ name: '', price_delta: '0' }]);
      setNotice({ type: 'success', message: 'Grup modifier baru ditambahkan.' });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message || 'Gagal membuat grup modifier.' });
    }
  };

  const handleDeleteModifierGroup = async (g: ModifierGroup) => {
    try {
      await apiFetch(`/modifiers/${g.id}`, { method: 'DELETE' });
      setNotice({ type: 'success', message: `Grup modifier "${g.name}" dihapus.` });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message || 'Gagal menghapus grup modifier.' });
    }
  };

  if (loading) return <Spinner />;

  return (
    <div className="space-y-4">
      {notice && <NotificationBanner type={notice.type} message={notice.message} onClose={() => setNotice(null)} />}

      {canManage && (
        <div className="space-y-4">
          <Card className="p-4">
            <h2 className="text-sm font-bold text-stone-900 mb-3">Kategori Menu</h2>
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
              <div className="flex flex-wrap gap-2 mt-3">
                {categories.map((c) => (
                  <div key={c.id} className="inline-flex items-center gap-1.5 rounded-lg border border-stone-200 bg-stone-50 px-2.5 py-1 text-xs">
                    <span className="font-semibold text-stone-800">{c.name}</span>
                    <button
                      type="button"
                      title="Edit kategori"
                      onClick={() => {
                        setEditCat(c);
                        setEditCatName(c.name);
                        setEditCatDesc(c.description || '');
                      }}
                      className="text-stone-500 hover:text-amber-700"
                    >
                      <Pencil className="w-3.5 h-3.5" />
                    </button>
                    <button
                      type="button"
                      title="Hapus kategori"
                      onClick={() => handleDeleteCategory(c)}
                      className="text-stone-400 hover:text-red-600"
                    >
                      <Trash2 className="w-3.5 h-3.5" />
                    </button>
                  </div>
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
                <td className="px-4 py-3">
                  <div className="font-semibold text-stone-900">{p.name}</div>
                  {p.modifier_groups?.length > 0 && (
                    <div className="text-[11px] text-stone-500">
                      Modifier: {p.modifier_groups.map((g) => g.name).join(', ')}
                    </div>
                  )}
                </td>
                <td className="px-4 py-3 text-stone-600">{p.category_name}</td>
                <td className="px-4 py-3"><Badge tone={p.station_code === 'BAR' ? 'amber' : 'blue'}>{p.station_code}</Badge></td>
                <td className="px-4 py-3 text-right font-semibold"><CurrencyText value={p.price} /></td>
                <td className="px-4 py-3 text-center"><Badge tone={p.is_available ? 'green' : 'red'}>{p.is_available ? 'Tersedia' : 'Habis'}</Badge></td>
                <td className="px-4 py-3 text-right space-x-1 whitespace-nowrap">
                  {canManage && (
                    <>
                      <Button size="sm" variant="secondary" onClick={() => openProductModifiers(p)} title="Atur Modifier">
                        <SlidersHorizontal className="w-3.5 h-3.5" />
                      </Button>
                      <Button size="sm" variant="secondary" onClick={() => openEdit(p)}>
                        Edit
                      </Button>
                      <Button size="sm" variant="secondary" onClick={() => toggleAvail(p)}>
                        {p.is_available ? 'Set Habis' : 'Set Tersedia'}
                      </Button>
                      <Button size="sm" variant="danger" onClick={() => handleDeleteProduct(p)} title="Hapus produk">
                        <Trash2 className="w-3.5 h-3.5" />
                      </Button>
                    </>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </Card>

      {/* Modifier Groups */}
      <Card className="p-4 space-y-4">
        <div>
          <h2 className="text-sm font-bold text-stone-900">Grup Modifier (Ukuran, Level Gula, Topping)</h2>
          <p className="text-xs text-stone-500">Buat grup modifier lalu pasangkan ke menu melalui ikon slider di tabel produk.</p>
        </div>

        {canManage && (
          <form onSubmit={handleCreateModifierGroup} className="space-y-3 border-b border-stone-200 pb-4">
            <div className="grid grid-cols-1 sm:grid-cols-5 gap-3 items-end">
              <div className="sm:col-span-2">
                <FormField label="Nama Grup Modifier">
                  <TextInput placeholder="Contoh: Ukuran / Level Gula" value={newModName} onChange={(e) => setNewModName(e.target.value)} required />
                </FormField>
              </div>
              <FormField label="Min. Pilih">
                <NumberInput min="0" value={newModMin} onChange={(e) => setNewMin(e.target.value)} />
              </FormField>
              <FormField label="Maks. Pilih">
                <NumberInput min="1" value={newModMax} onChange={(e) => setNewModMax(e.target.value)} />
              </FormField>
              <label className="flex items-center gap-2 text-xs pb-2">
                <Checkbox checked={newModReq} onChange={(e) => setNewModReq(e.target.checked)} />
                <span>Wajib pilih</span>
              </label>
            </div>

            <div className="space-y-2">
              {newModOpts.map((opt, idx) => (
                <div key={idx} className="grid grid-cols-1 sm:grid-cols-12 gap-2 items-end">
                  <div className="sm:col-span-7">
                    <FormField label={idx === 0 ? 'Nama Opsi' : ''}>
                      <TextInput
                        placeholder="Contoh: Less Sugar / Extra Shot"
                        value={opt.name}
                        onChange={(e) =>
                          setNewModOpts((prev) => prev.map((o, i) => (i === idx ? { ...o, name: e.target.value } : o)))
                        }
                        required
                      />
                    </FormField>
                  </div>
                  <div className="sm:col-span-4">
                    <FormField label={idx === 0 ? 'Tambahan Harga (IDR)' : ''}>
                      <NumberInput
                        min="0"
                        value={opt.price_delta}
                        onChange={(e) =>
                          setNewModOpts((prev) => prev.map((o, i) => (i === idx ? { ...o, price_delta: e.target.value } : o)))
                        }
                      />
                    </FormField>
                  </div>
                  <div className="sm:col-span-1 flex justify-end">
                    <Button
                      type="button"
                      size="sm"
                      variant="ghost"
                      disabled={newModOpts.length <= 1}
                      onClick={() => setNewModOpts((prev) => prev.filter((_, i) => i !== idx))}
                    >
                      <Trash2 className="w-4 h-4 text-red-500" />
                    </Button>
                  </div>
                </div>
              ))}
              <div className="flex justify-between gap-2 pt-1">
                <Button
                  type="button"
                  size="sm"
                  variant="secondary"
                  onClick={() => setNewModOpts((prev) => [...prev, { name: '', price_delta: '0' }])}
                >
                  <Plus className="w-4 h-4" /> Tambah Opsi
                </Button>
                <Button type="submit" size="sm">Simpan Grup Modifier</Button>
              </div>
            </div>
          </form>
        )}

        {modifierGroups.length === 0 ? (
          <p className="text-xs text-stone-400">Belum ada grup modifier.</p>
        ) : (
          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-3">
            {modifierGroups.map((g) => (
              <div key={g.id} className="border border-stone-200 rounded-lg p-3 space-y-2">
                <div className="flex items-start justify-between gap-2">
                  <div>
                    <p className="text-sm font-bold text-stone-900">{g.name}</p>
                    <p className="text-[11px] text-stone-500">
                      Pilih {g.min_select}–{g.max_select} {g.is_required ? '· Wajib' : '· Opsional'}
                    </p>
                  </div>
                  {canManage && (
                    <Button size="sm" variant="ghost" onClick={() => handleDeleteModifierGroup(g)}>
                      <Trash2 className="w-3.5 h-3.5 text-red-500" />
                    </Button>
                  )}
                </div>
                <div className="flex flex-wrap gap-1.5">
                  {g.options.map((o) => (
                    <Badge key={o.id} tone="neutral">
                      {o.name} {parseFloat(o.price_delta) > 0 ? `(+Rp ${parseFloat(o.price_delta).toLocaleString('id-ID')})` : ''}
                    </Badge>
                  ))}
                </div>
              </div>
            ))}
          </div>
        )}
      </Card>

      {editCat && (
        <div className="fixed inset-0 z-50 bg-black/50 flex items-center justify-center p-4">
          <form onSubmit={handleSaveEditCategory} className="bg-white rounded-xl max-w-md w-full p-5 shadow-2xl space-y-4">
            <h3 className="text-base font-bold text-stone-900">Edit Kategori Menu</h3>
            <FormField label="Nama Kategori">
              <TextInput value={editCatName} onChange={(e) => setEditCatName(e.target.value)} required />
            </FormField>
            <FormField label="Deskripsi (opsional)">
              <TextInput value={editCatDesc} onChange={(e) => setEditCatDesc(e.target.value)} />
            </FormField>
            <div className="flex justify-end gap-2">
              <Button type="button" variant="secondary" onClick={() => setEditCat(null)}>Batal</Button>
              <Button type="submit">Simpan</Button>
            </div>
          </form>
        </div>
      )}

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

      {modTargetProd && (
        <div className="fixed inset-0 z-50 bg-black/50 flex items-center justify-center p-4">
          <form onSubmit={handleSaveProductModifiers} className="bg-white rounded-xl max-w-md w-full p-5 shadow-2xl space-y-4">
            <div>
              <h3 className="text-base font-bold text-stone-900">Pasang Modifier ke Menu</h3>
              <p className="text-xs text-stone-500">{modTargetProd.name}</p>
            </div>
            {modifierGroups.length === 0 ? (
              <p className="text-xs text-stone-500">Belum ada grup modifier. Buat grup modifier di bawah tabel terlebih dahulu.</p>
            ) : (
              <div className="space-y-2 max-h-60 overflow-y-auto border border-stone-200 rounded-lg p-3">
                {modifierGroups.map((g) => (
                  <label key={g.id} className="flex items-center gap-2 text-sm cursor-pointer">
                    <Checkbox
                      checked={pickedGroupIds.includes(g.id)}
                      onChange={() =>
                        setPickedGroupIds((prev) =>
                          prev.includes(g.id) ? prev.filter((x) => x !== g.id) : [...prev, g.id],
                        )
                      }
                    />
                    <span className="font-medium text-stone-800">{g.name}</span>
                  </label>
                ))}
              </div>
            )}
            <div className="flex justify-end gap-2">
              <Button type="button" variant="secondary" onClick={() => setModTargetProd(null)}>Batal</Button>
              <Button type="submit">Simpan</Button>
            </div>
          </form>
        </div>
      )}
    </div>
  );
};
