import React, { useEffect, useState, useCallback } from 'react';
import { Badge, Button, Card, CurrencyText, NumberInput, Select, Spinner, TextInput } from '../atoms';
import { FormField, NotificationBanner } from '../molecules';
import { apiFetch } from '../../lib/api';
import { formatDateTime } from '../../lib/format';
import { useAuth } from '../../hooks/useAuth';
import type { IngredientRecord } from '../../types';

export const RecipesPage: React.FC = () => {
  const [recipes, setRecipes] = useState<any[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    apiFetch<any[]>('/recipes').then(setRecipes).finally(() => setLoading(false));
  }, []);

  if (loading) return <Spinner />;

  return (
    <div className="space-y-4">
      <p className="text-sm text-stone-500">
        Setiap resep menggunakan versi (versioned) agar histori transaksi tidak berubah saat takaran bahan diperbarui.
      </p>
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
    </div>
  );
};

export const SuppliersPage: React.FC = () => {
  const { hasPermission } = useAuth();
  const [suppliers, setSuppliers] = useState<any[]>([]);
  const [receipts, setReceipts] = useState<any[]>([]);
  const [ingredients, setIngredients] = useState<IngredientRecord[]>([]);
  const [loading, setLoading] = useState(true);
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
      if (!supId && s[0]) setSupId(s[0].id);
      if (!ingId && i[0]) setIngId(i[0].id);
    } finally {
      setLoading(false);
    }
  }, [supId, ingId]);

  useEffect(() => {
    load();
  }, [load]);

  const handleReceive = async (e: React.FormEvent) => {
    e.preventDefault();
    const ing = ingredients.find((x) => x.id === ingId);
    if (!ing) return;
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
        <Card className="p-4">
          <h2 className="text-sm font-bold text-stone-900 mb-3">Catat Barang Masuk dari Supplier (PO Receipt)</h2>
          <form onSubmit={handleReceive} className="grid grid-cols-1 sm:grid-cols-5 gap-3 items-end">
            <FormField label="Supplier">
              <Select value={supId} onChange={(e) => setSupId(e.target.value)}>
                {suppliers.map((s) => <option key={s.id} value={s.id}>{s.name}</option>)}
              </Select>
            </FormField>
            <FormField label="Bahan">
              <Select value={ingId} onChange={(e) => setIngId(e.target.value)}>
                {ingredients.map((i) => <option key={i.id} value={i.id}>{i.name} ({i.unit_code})</option>)}
              </Select>
            </FormField>
            <FormField label="Qty Diterima">
              <NumberInput step="0.01" value={qty} onChange={(e) => setQty(e.target.value)} required />
            </FormField>
            <FormField label="Harga Beli / Unit">
              <NumberInput value={cost} onChange={(e) => setCost(e.target.value)} required />
            </FormField>
            <Button type="submit">Terima Barang</Button>
          </form>
        </Card>
      )}

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <Card className="overflow-x-auto">
          <div className="px-4 py-3 border-b border-stone-200 font-bold text-sm">Daftar Supplier</div>
          <table className="w-full text-sm">
            <tbody className="divide-y divide-stone-100">
              {suppliers.map((s) => (
                <tr key={s.id}>
                  <td className="px-4 py-3">
                    <p className="font-semibold">{s.name}</p>
                    <p className="text-xs text-stone-500">{s.contact_name} · {s.phone} · {s.address}</p>
                  </td>
                </tr>
              ))}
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
    </div>
  );
};
