import React, { useEffect, useState, useCallback } from 'react';
import { Badge, Button, Card, CurrencyText, NumberInput, Select, Spinner, TextInput } from '../atoms';
import { FormField, NotificationBanner, StockLevelIndicator } from '../molecules';
import { apiFetch } from '../../lib/api';
import { formatDateTime } from '../../lib/format';
import { useAuth } from '../../hooks/useAuth';
import type { IngredientRecord } from '../../types';

export const InventoryPage: React.FC = () => {
  const { hasPermission } = useAuth();
  const [ingredients, setIngredients] = useState<IngredientRecord[]>([]);
  const [movements, setMovements] = useState<any[]>([]);
  const [loading, setLoading] = useState(true);
  const [tab, setTab] = useState<'STOCK' | 'MOVEMENTS' | 'OPNAME'>('STOCK');

  const [movIng, setMovIng] = useState('');
  const [movType, setMovType] = useState('ADJUSTMENT_IN');
  const [movQty, setMovQty] = useState('');
  const [movReason, setMovReason] = useState('');

  const [opnameMap, setOpnameMap] = useState<Record<string, string>>({});
  const [opnameNotes, setOpnameNotes] = useState('');

  const [notice, setNotice] = useState<{ type: 'success' | 'warning' | 'error'; message: string } | null>(null);

  const load = useCallback(async () => {
    try {
      const [ings, movs] = await Promise.all([
        apiFetch<IngredientRecord[]>('/inventory/ingredients'),
        apiFetch<any[]>('/inventory/movements'),
      ]);
      setIngredients(ings);
      setMovements(movs);
      if (!movIng && ings[0]) setMovIng(ings[0].id);
      const initialOp: Record<string, string> = {};
      ings.forEach((i) => (initialOp[i.id] = i.quantity));
      setOpnameMap(initialOp);
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setLoading(false);
    }
  }, [movIng]);

  useEffect(() => {
    load();
  }, [load]);

  const handleManualMove = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      const res = await apiFetch('/inventory/movements', {
        method: 'POST',
        body: JSON.stringify({ ingredient_id: movIng, movement_type: movType, quantity: movQty, reason: movReason }),
      });
      setMovQty('');
      setMovReason('');
      setNotice({
        type: res.warning ? 'warning' : 'success',
        message: res.warning ? `Mutasi tersimpan. ${res.warning}` : 'Mutasi stok berhasil dicatat.',
      });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleSaveOpname = async () => {
    try {
      const items = ingredients.map((i) => ({
        ingredient_id: i.id,
        counted_quantity: opnameMap[i.id] ?? i.quantity,
      }));
      const res = await apiFetch('/inventory/opname', {
        method: 'POST',
        body: JSON.stringify({ notes: opnameNotes || 'Stock opname berkala', items }),
      });
      setNotice({ type: 'success', message: `Stock opname ${res.count_number} disimpan.` });
      setOpnameNotes('');
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  if (loading) return <Spinner />;

  return (
    <div className="space-y-4">
      {notice && <NotificationBanner type={notice.type} message={notice.message} onClose={() => setNotice(null)} />}

      <div className="flex gap-2">
        <Button size="sm" variant={tab === 'STOCK' ? 'primary' : 'secondary'} onClick={() => setTab('STOCK')}>Saldo Stok</Button>
        <Button size="sm" variant={tab === 'MOVEMENTS' ? 'primary' : 'secondary'} onClick={() => setTab('MOVEMENTS')}>Riwayat Mutasi</Button>
        {hasPermission('inventory.manage') && (
          <Button size="sm" variant={tab === 'OPNAME' ? 'primary' : 'secondary'} onClick={() => setTab('OPNAME')}>Stock Opname</Button>
        )}
      </div>

      {tab === 'STOCK' && (
        <>
          {hasPermission('inventory.manage') && (
            <Card className="p-4">
              <h2 className="text-sm font-bold text-stone-900 mb-3">Catat Mutasi Manual (Adjustment / Waste)</h2>
              <form onSubmit={handleManualMove} className="grid grid-cols-1 sm:grid-cols-5 gap-3 items-end">
                <FormField label="Bahan">
                  <Select value={movIng} onChange={(e) => setMovIng(e.target.value)}>
                    {ingredients.map((i) => <option key={i.id} value={i.id}>{i.name} ({i.unit_code})</option>)}
                  </Select>
                </FormField>
                <FormField label="Tipe">
                  <Select value={movType} onChange={(e) => setMovType(e.target.value)}>
                    <option value="ADJUSTMENT_IN">ADJUSTMENT_IN</option>
                    <option value="ADJUSTMENT_OUT">ADJUSTMENT_OUT</option>
                    <option value="WASTE">WASTE</option>
                    <option value="PURCHASE_IN">PURCHASE_IN</option>
                  </Select>
                </FormField>
                <FormField label="Jumlah">
                  <NumberInput step="0.01" value={movQty} onChange={(e) => setMovQty(e.target.value)} required />
                </FormField>
                <FormField label="Alasan (Wajib)">
                  <TextInput value={movReason} onChange={(e) => setMovReason(e.target.value)} required />
                </FormField>
                <Button type="submit">Simpan</Button>
              </form>
            </Card>
          )}
          <Card className="overflow-x-auto">
            <table className="w-full text-sm">
              <thead className="bg-stone-50 text-xs text-stone-500 uppercase border-b border-stone-200">
                <tr>
                  <th className="px-4 py-3 text-left">SKU</th>
                  <th className="px-4 py-3 text-left">Bahan</th>
                  <th className="px-4 py-3 text-left">Stok Saat Ini</th>
                  <th className="px-4 py-3 text-right">Min. Stok</th>
                  <th className="px-4 py-3 text-right">Harga/Unit</th>
                  <th className="px-4 py-3 text-right">Valuasi</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-stone-100">
                {ingredients.map((i) => (
                  <tr key={i.id}>
                    <td className="px-4 py-3 font-mono text-xs">{i.sku}</td>
                    <td className="px-4 py-3 font-semibold text-stone-900">{i.name}</td>
                    <td className="px-4 py-3"><StockLevelIndicator quantity={i.quantity} minStock={i.min_stock} unit={i.unit_code} /></td>
                    <td className="px-4 py-3 text-right text-stone-600">{parseFloat(i.min_stock).toLocaleString('id-ID')} {i.unit_code}</td>
                    <td className="px-4 py-3 text-right"><CurrencyText value={i.cost_per_unit} /></td>
                    <td className="px-4 py-3 text-right font-semibold"><CurrencyText value={i.valuation} /></td>
                  </tr>
                ))}
              </tbody>
            </table>
          </Card>
        </>
      )}

      {tab === 'MOVEMENTS' && (
        <Card className="overflow-x-auto">
          <table className="w-full text-sm">
            <thead className="bg-stone-50 text-xs text-stone-500 uppercase border-b border-stone-200">
              <tr>
                <th className="px-4 py-3 text-left">Waktu</th>
                <th className="px-4 py-3 text-left">Bahan</th>
                <th className="px-4 py-3 text-left">Tipe</th>
                <th className="px-4 py-3 text-right">Delta</th>
                <th className="px-4 py-3 text-right">Saldo Akhir</th>
                <th className="px-4 py-3 text-left">Alasan / Ref</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-stone-100">
              {movements.map((m) => (
                <tr key={m.id}>
                  <td className="px-4 py-2.5 text-xs text-stone-500">{formatDateTime(m.created_at)}</td>
                  <td className="px-4 py-2.5 font-medium">{m.ingredient_name}</td>
                  <td className="px-4 py-2.5"><Badge tone={parseFloat(m.quantity_delta) >= 0 ? 'green' : 'amber'}>{m.movement_type}</Badge></td>
                  <td className={`px-4 py-2.5 text-right font-mono font-semibold ${parseFloat(m.quantity_delta) >= 0 ? 'text-emerald-700' : 'text-red-600'}`}>
                    {parseFloat(m.quantity_delta) > 0 ? '+' : ''}{parseFloat(m.quantity_delta).toLocaleString('id-ID')} {m.unit_code}
                  </td>
                  <td className="px-4 py-2.5 text-right font-mono">{parseFloat(m.balance_after).toLocaleString('id-ID')} {m.unit_code}</td>
                  <td className="px-4 py-2.5 text-xs text-stone-600">{m.reason}<div className="font-mono text-[10px] text-stone-400">{m.source_ref}</div></td>
                </tr>
              ))}
            </tbody>
          </table>
        </Card>
      )}

      {tab === 'OPNAME' && (
        <Card className="p-4 space-y-4">
          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
            {ingredients.map((i) => (
              <div key={i.id} className="flex items-center justify-between gap-3 border border-stone-200 rounded-lg p-3">
                <div>
                  <p className="text-sm font-semibold">{i.name}</p>
                  <p className="text-xs text-stone-500">Sistem: {parseFloat(i.quantity).toLocaleString('id-ID')} {i.unit_code}</p>
                </div>
                <div className="w-32">
                  <NumberInput
                    step="0.01"
                    value={opnameMap[i.id] ?? ''}
                    onChange={(e) => setOpnameMap((prev) => ({ ...prev, [i.id]: e.target.value }))}
                  />
                </div>
              </div>
            ))}
          </div>
          <div className="flex flex-col sm:flex-row gap-3 items-end">
            <div className="flex-1">
              <FormField label="Catatan Stock Opname">
                <TextInput value={opnameNotes} onChange={(e) => setOpnameNotes(e.target.value)} placeholder="Contoh: Opname akhir minggu" />
              </FormField>
            </div>
            <Button onClick={handleSaveOpname}>Simpan Penyesuaian Opname</Button>
          </div>
        </Card>
      )}
    </div>
  );
};
