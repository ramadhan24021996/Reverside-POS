import React, { useEffect, useState, useCallback } from 'react';
import { Plus, Trash2, Pencil } from 'lucide-react';
import { Badge, Button, Card, CurrencyText, NumberInput, Select, Spinner, TextInput } from '../atoms';
import { FormField, NotificationBanner } from '../molecules';
import { apiFetch } from '../../lib/api';
import { formatDateTime } from '../../lib/format';
import { useAuth } from '../../hooks/useAuth';
import type { IngredientRecord, Product } from '../../types';

interface RecipeDraftItem {
  ingredient_id: string;
  quantity: string;
  unit_code: string;
}

export const RecipesPage: React.FC = () => {
  const { hasPermission } = useAuth();
  const canManage = hasPermission('inventory.manage');
  const [recipes, setRecipes] = useState<any[]>([]);
  const [products, setProducts] = useState<Product[]>([]);
  const [ingredients, setIngredients] = useState<IngredientRecord[]>([]);
  const [loading, setLoading] = useState(true);
  const [notice, setNotice] = useState<{ type: 'success' | 'error'; message: string } | null>(null);

  const [productId, setProductId] = useState('');
  const [notes, setNotes] = useState('');
  const [draftItems, setDraftItems] = useState<RecipeDraftItem[]>([]);

  const load = useCallback(async () => {
    try {
      const r = await apiFetch<any[]>('/recipes');
      setRecipes(r);
      if (canManage) {
        const [pList, iList] = await Promise.all([
          apiFetch<Product[]>('/products'),
          apiFetch<IngredientRecord[]>('/inventory/ingredients'),
        ]);
        setProducts(pList);
        setIngredients(iList);
        setProductId((prev) => prev || pList[0]?.id || '');
        setDraftItems((prev) => {
          if (prev.length > 0 || iList.length === 0) return prev;
          return [{ ingredient_id: iList[0].id, quantity: '', unit_code: iList[0].unit_code }];
        });
      }
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message || 'Gagal memuat data resep.' });
    } finally {
      setLoading(false);
    }
  }, [canManage]);

  useEffect(() => {
    load();
  }, [load]);

  const addDraftRow = () => {
    if (ingredients.length === 0) return;
    setDraftItems((prev) => [
      ...prev,
      { ingredient_id: ingredients[0].id, quantity: '', unit_code: ingredients[0].unit_code },
    ]);
  };

  const updateDraftRow = (idx: number, patch: Partial<RecipeDraftItem>) => {
    setDraftItems((prev) =>
      prev.map((row, i) => {
        if (i !== idx) return row;
        const next = { ...row, ...patch };
        if (patch.ingredient_id) {
          const ing = ingredients.find((x) => x.id === patch.ingredient_id);
          if (ing) next.unit_code = ing.unit_code;
        }
        return next;
      }),
    );
  };

  const removeDraftRow = (idx: number) => {
    setDraftItems((prev) => prev.filter((_, i) => i !== idx));
  };

  const handleSaveRecipe = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!productId || draftItems.length === 0) {
      setNotice({ type: 'error', message: 'Pilih produk dan tambahkan minimal 1 bahan.' });
      return;
    }
    try {
      const res = await apiFetch<{ id: string; version: number }>('/recipes', {
        method: 'POST',
        body: JSON.stringify({
          product_id: productId,
          notes: notes.trim() || null,
          items: draftItems.map((it) => ({
            ingredient_id: it.ingredient_id,
            quantity: it.quantity,
            unit_code: it.unit_code,
          })),
        }),
      });
      setNotes('');
      setNotice({ type: 'success', message: `Resep disimpan sebagai versi v${res.version}.` });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message || 'Gagal menyimpan resep.' });
    }
  };

  if (loading) return <Spinner />;

  return (
    <div className="space-y-4">
      {notice && <NotificationBanner type={notice.type} message={notice.message} onClose={() => setNotice(null)} />}
      <p className="text-sm text-stone-500">
        Setiap resep menggunakan versi (versioned) agar histori transaksi tidak berubah saat takaran bahan diperbarui.
      </p>

      {canManage && (
        <Card className="p-4">
          <h2 className="text-sm font-bold text-stone-900 mb-3">Tambah / Perbarui Resep Menu</h2>
          <form onSubmit={handleSaveRecipe} className="space-y-3">
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <FormField label="Produk Menu">
                <Select value={productId} onChange={(e) => setProductId(e.target.value)} required disabled={products.length === 0}>
                  {products.length === 0 && <option value="">— Tambah produk menu dulu —</option>}
                  {products.map((p) => <option key={p.id} value={p.id}>{p.name} ({p.sku})</option>)}
                </Select>
              </FormField>
              <FormField label="Catatan Versi (opsional)">
                <TextInput placeholder="Contoh: Resep standar v1" value={notes} onChange={(e) => setNotes(e.target.value)} />
              </FormField>
            </div>

            {ingredients.length === 0 ? (
              <p className="text-xs text-stone-400">Belum ada bahan baku. Tambahkan bahan di menu Stok &amp; Mutasi terlebih dahulu.</p>
            ) : (
              <div className="space-y-2">
                {draftItems.map((row, idx) => (
                  <div key={idx} className="grid grid-cols-1 sm:grid-cols-12 gap-2 items-end">
                    <div className="sm:col-span-6">
                      <FormField label={idx === 0 ? 'Bahan' : ''}>
                        <Select
                          value={row.ingredient_id}
                          onChange={(e) => updateDraftRow(idx, { ingredient_id: e.target.value })}
                        >
                          {ingredients.map((i) => (
                            <option key={i.id} value={i.id}>{i.name} ({i.unit_code})</option>
                          ))}
                        </Select>
                      </FormField>
                    </div>
                    <div className="sm:col-span-3">
                      <FormField label={idx === 0 ? 'Takaran' : ''}>
                        <NumberInput
                          step="0.0001"
                          min="0.0001"
                          value={row.quantity}
                          onChange={(e) => updateDraftRow(idx, { quantity: e.target.value })}
                          required
                        />
                      </FormField>
                    </div>
                    <div className="sm:col-span-2">
                      <FormField label={idx === 0 ? 'Satuan' : ''}>
                        <TextInput value={row.unit_code} disabled />
                      </FormField>
                    </div>
                    <div className="sm:col-span-1 flex justify-end">
                      <Button
                        type="button"
                        size="sm"
                        variant="ghost"
                        disabled={draftItems.length <= 1}
                        onClick={() => removeDraftRow(idx)}
                        aria-label="Hapus baris bahan"
                      >
                        <Trash2 className="w-4 h-4 text-red-500" />
                      </Button>
                    </div>
                  </div>
                ))}
                <div className="flex flex-wrap justify-between gap-2 pt-2">
                  <Button type="button" size="sm" variant="secondary" onClick={addDraftRow}>
                    <Plus className="w-4 h-4" /> Tambah Bahan
                  </Button>
                  <Button type="submit" disabled={products.length === 0 || draftItems.length === 0}>
                    Simpan Versi Resep
                  </Button>
                </div>
              </div>
            )}
          </form>
        </Card>
      )}

      {recipes.length === 0 ? (
        <Card className="p-6 text-center text-xs text-stone-400">Belum ada resep terdaftar.</Card>
      ) : (
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          {recipes.map((r) => (
            <Card key={r.id} className="p-4 space-y-3">
              <div className="flex items-start justify-between">
                <div>
                  <h3 className="text-base font-bold text-stone-900">{r.product_name}</h3>
                  <p className="text-xs text-stone-500">{r.sku} · Harga jual <CurrencyText value={r.price} /></p>
                </div>
                <Badge tone="blue">v{r.current_version}</Badge>
              </div>
              <div className="divide-y divide-stone-100 border-t border-b border-stone-200 text-sm">
                {r.items.map((it: any) => (
                  <div key={it.ingredient_id} className="py-2 flex justify-between">
                    <span>{it.ingredient_name} ({parseFloat(it.quantity)} {it.unit_code})</span>
                    <CurrencyText value={it.estimated_cost} className="text-stone-600" />
                  </div>
                ))}
              </div>
              <div className="flex justify-between text-sm font-bold">
                <span>Estimasi HPP Bahan</span>
                <CurrencyText value={r.estimated_cost} className="text-amber-700" />
              </div>
            </Card>
          ))}
        </div>
      )}
    </div>
  );
};

export const SuppliersPage: React.FC = () => {
  const { hasPermission } = useAuth();
  const [suppliers, setSuppliers] = useState<any[]>([]);
  const [receipts, setReceipts] = useState<any[]>([]);
  const [ingredients, setIngredients] = useState<IngredientRecord[]>([]);
  const [loading, setLoading] = useState(true);

  const [newSupName, setNewSupName] = useState('');
  const [newSupContact, setNewSupContact] = useState('');
  const [newSupPhone, setNewSupPhone] = useState('');
  const [newSupAddress, setNewSupAddress] = useState('');
  const [editSup, setEditSup] = useState<any | null>(null);
  const [editSupName, setEditSupName] = useState('');
  const [editSupContact, setEditSupContact] = useState('');
  const [editSupPhone, setEditSupPhone] = useState('');
  const [editSupAddress, setEditSupAddress] = useState('');

  const [supId, setSupId] = useState('');
  const [ingId, setIngId] = useState('');
  const [qty, setQty] = useState('');
  const [cost, setCost] = useState('');
  const [notice, setNotice] = useState<{ type: 'success' | 'error'; message: string } | null>(null);

  const load = useCallback(async () => {
    try {
      const [s, r, i] = await Promise.all([
        apiFetch<any[]>('/suppliers'),
        apiFetch<any[]>('/purchase-receipts'),
        apiFetch<IngredientRecord[]>('/inventory/ingredients'),
      ]);
      setSuppliers(s);
      setReceipts(r);
      setIngredients(i);
      setSupId((prev) => prev || s[0]?.id || '');
      setIngId((prev) => prev || i[0]?.id || '');
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message || 'Gagal memuat data supplier.' });
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    load();
  }, [load]);

  const handleCreateSupplier = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newSupName.trim()) return;
    try {
      const res = await apiFetch<{ id: string }>('/suppliers', {
        method: 'POST',
        body: JSON.stringify({
          name: newSupName.trim(),
          contact_name: newSupContact.trim() || null,
          phone: newSupPhone.trim() || null,
          address: newSupAddress.trim() || null,
        }),
      });
      setNewSupName('');
      setNewSupContact('');
      setNewSupPhone('');
      setNewSupAddress('');
      if (res?.id) setSupId(res.id);
      setNotice({ type: 'success', message: 'Supplier baru ditambahkan.' });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message || 'Gagal menambahkan supplier.' });
    }
  };

  const handleSaveEditSupplier = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!editSup) return;
    try {
      await apiFetch(`/suppliers/${editSup.id}`, {
        method: 'PATCH',
        body: JSON.stringify({
          name: editSupName.trim(),
          contact_name: editSupContact.trim() || null,
          phone: editSupPhone.trim() || null,
          address: editSupAddress.trim() || null,
        }),
      });
      setNotice({ type: 'success', message: `Supplier "${editSupName.trim()}" diperbarui.` });
      setEditSup(null);
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message || 'Gagal memperbarui supplier.' });
    }
  };

  const handleDeleteSupplier = async (s: any) => {
    try {
      await apiFetch(`/suppliers/${s.id}`, { method: 'DELETE' });
      setNotice({ type: 'success', message: `Supplier "${s.name}" dinonaktifkan/dihapus.` });
      if (supId === s.id) setSupId('');
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message || 'Gagal menghapus supplier.' });
    }
  };

  const handleReceive = async (e: React.FormEvent) => {
    e.preventDefault();
    const ing = ingredients.find((x) => x.id === ingId);
    if (!supId || !ing) {
      setNotice({ type: 'error', message: 'Pilih supplier dan bahan terlebih dahulu.' });
      return;
    }
    try {
      const res = await apiFetch('/purchase-receipts', {
        method: 'POST',
        body: JSON.stringify({
          supplier_id: supId,
          items: [{ ingredient_id: ingId, quantity: qty, unit_code: ing.unit_code, unit_cost: cost }],
        }),
      });
      setQty('');
      setCost('');
      setNotice({ type: 'success', message: `Penerimaan ${res.reference_number} tercatat & menambah stok (PURCHASE_IN).` });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  if (loading) return <Spinner />;

  return (
    <div className="space-y-4">
      {notice && <NotificationBanner type={notice.type} message={notice.message} onClose={() => setNotice(null)} />}

      {hasPermission('inventory.manage') && (
        <div className="space-y-4">
          <Card className="p-4">
            <h2 className="text-sm font-bold text-stone-900 mb-3">Tambah Supplier Baru</h2>
            <form onSubmit={handleCreateSupplier} className="grid grid-cols-1 sm:grid-cols-5 gap-3 items-end">
              <FormField label="Nama Supplier">
                <TextInput placeholder="CV Roastery Nusantara" value={newSupName} onChange={(e) => setNewSupName(e.target.value)} required />
              </FormField>
              <FormField label="Nama Kontak">
                <TextInput placeholder="Budi" value={newSupContact} onChange={(e) => setNewSupContact(e.target.value)} />
              </FormField>
              <FormField label="No. Telepon">
                <TextInput placeholder="0812xxxxxxxx" value={newSupPhone} onChange={(e) => setNewSupPhone(e.target.value)} />
              </FormField>
              <FormField label="Alamat">
                <TextInput placeholder="Kota / Jalan" value={newSupAddress} onChange={(e) => setNewSupAddress(e.target.value)} />
              </FormField>
              <Button type="submit">
                <Plus className="w-4 h-4" /> Tambah
              </Button>
            </form>
          </Card>

          <Card className="p-4">
            <h2 className="text-sm font-bold text-stone-900 mb-3">Catat Barang Masuk dari Supplier (PO Receipt)</h2>
            <form onSubmit={handleReceive} className="grid grid-cols-1 sm:grid-cols-5 gap-3 items-end">
              <FormField label="Supplier">
                <Select value={supId} onChange={(e) => setSupId(e.target.value)} required disabled={suppliers.length === 0}>
                  {suppliers.length === 0 && <option value="">— Tambah supplier dulu —</option>}
                  {suppliers.map((s) => <option key={s.id} value={s.id}>{s.name}</option>)}
                </Select>
              </FormField>
              <FormField label="Bahan">
                <Select value={ingId} onChange={(e) => setIngId(e.target.value)} required disabled={ingredients.length === 0}>
                  {ingredients.length === 0 && <option value="">— Tambah bahan dulu —</option>}
                  {ingredients.map((i) => <option key={i.id} value={i.id}>{i.name} ({i.unit_code})</option>)}
                </Select>
              </FormField>
              <FormField label="Qty Diterima">
                <NumberInput step="0.01" value={qty} onChange={(e) => setQty(e.target.value)} required />
              </FormField>
              <FormField label="Harga Beli / Unit">
                <NumberInput value={cost} onChange={(e) => setCost(e.target.value)} required />
              </FormField>
              <Button type="submit" disabled={suppliers.length === 0 || ingredients.length === 0}>Terima Barang</Button>
            </form>
          </Card>
        </div>
      )}

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <Card className="overflow-x-auto">
          <div className="px-4 py-3 border-b border-stone-200 font-bold text-sm">Daftar Supplier</div>
          <table className="w-full text-sm">
            <tbody className="divide-y divide-stone-100">
              {suppliers.length === 0 ? (
                <tr><td className="px-4 py-6 text-center text-xs text-stone-400">Belum ada supplier.</td></tr>
              ) : (
                suppliers.map((s) => (
                  <tr key={s.id}>
                    <td className="px-4 py-3">
                      <p className="font-semibold">{s.name}</p>
                      <p className="text-xs text-stone-500">
                        {[s.contact_name, s.phone, s.address].filter(Boolean).join(' · ') || '-'}
                      </p>
                    </td>
                    {hasPermission('inventory.manage') && (
                      <td className="px-4 py-3 text-right space-x-1 whitespace-nowrap">
                        <Button
                          size="sm"
                          variant="secondary"
                          onClick={() => {
                            setEditSup(s);
                            setEditSupName(s.name || '');
                            setEditSupContact(s.contact_name || '');
                            setEditSupPhone(s.phone || '');
                            setEditSupAddress(s.address || '');
                          }}
                        >
                          <Pencil className="w-3.5 h-3.5" />
                        </Button>
                        <Button size="sm" variant="danger" onClick={() => handleDeleteSupplier(s)}>
                          <Trash2 className="w-3.5 h-3.5" />
                        </Button>
                      </td>
                    )}
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </Card>
        <Card className="overflow-x-auto">
          <div className="px-4 py-3 border-b border-stone-200 font-bold text-sm">Riwayat Penerimaan Barang</div>
          <table className="w-full text-sm">
            <tbody className="divide-y divide-stone-100">
              {receipts.length === 0 ? (
                <tr><td className="px-4 py-6 text-center text-xs text-stone-400">Belum ada penerimaan barang.</td></tr>
              ) : (
                receipts.map((r) => (
                  <tr key={r.id}>
                    <td className="px-4 py-3">
                      <p className="font-mono text-xs font-semibold">{r.reference_number}</p>
                      <p className="text-xs text-stone-500">{r.supplier_name} · {formatDateTime(r.received_at)}</p>
                    </td>
                    <td className="px-4 py-3 text-right text-xs">{r.item_count} bahan</td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </Card>
      </div>

      {editSup && (
        <div className="fixed inset-0 z-50 bg-black/50 flex items-center justify-center p-4">
          <form onSubmit={handleSaveEditSupplier} className="bg-white rounded-xl max-w-md w-full p-5 shadow-2xl space-y-4">
            <h3 className="text-base font-bold text-stone-900">Edit Supplier</h3>
            <FormField label="Nama Supplier">
              <TextInput value={editSupName} onChange={(e) => setEditSupName(e.target.value)} required />
            </FormField>
            <FormField label="Nama Kontak">
              <TextInput value={editSupContact} onChange={(e) => setEditSupContact(e.target.value)} />
            </FormField>
            <FormField label="No. Telepon">
              <TextInput value={editSupPhone} onChange={(e) => setEditSupPhone(e.target.value)} />
            </FormField>
            <FormField label="Alamat">
              <TextInput value={editSupAddress} onChange={(e) => setEditSupAddress(e.target.value)} />
            </FormField>
            <div className="flex justify-end gap-2">
              <Button type="button" variant="secondary" onClick={() => setEditSup(null)}>Batal</Button>
              <Button type="submit">Simpan</Button>
            </div>
          </form>
        </div>
      )}
    </div>
  );
};
