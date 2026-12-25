import React, { useEffect, useState, useCallback } from 'react';
import { Plus, Pencil, Trash2 } from 'lucide-react';
import { Badge, Button, Card, CurrencyText, NumberInput, Select, Spinner, TextInput } from '../atoms';
import { FormField, NotificationBanner, StockLevelIndicator } from '../molecules';
import { apiFetch } from '../../lib/api';
import { formatDateTime } from '../../lib/format';
import { useAuth } from '../../hooks/useAuth';
import type { IngredientRecord } from '../../types';

interface UnitRecord {
  code: string;
  name: string;
  dimension: string;
}

export const InventoryPage: React.FC = () => {
  const { hasPermission } = useAuth();
  const [ingredients, setIngredients] = useState<IngredientRecord[]>([]);
  const [units, setUnits] = useState<UnitRecord[]>([]);
  const [movements, setMovements] = useState<any[]>([]);
  const [loading, setLoading] = useState(true);
  const [tab, setTab] = useState<'STOCK' | 'MOVEMENTS' | 'OPNAME'>('STOCK');

  const [ingSku, setIngSku] = useState('');
  const [ingName, setIngName] = useState('');
  const [ingUnit, setIngUnit] = useState('g');
  const [ingMinStock, setIngMinStock] = useState('0');
  const [ingCost, setIngCost] = useState('0');
  const [ingOpeningQty, setIngOpeningQty] = useState('0');
  const [editIng, setEditIng] = useState<IngredientRecord | null>(null);
  const [editIngName, setEditIngName] = useState('');
  const [editIngMin, setEditIngMin] = useState('0');
  const [editIngCost, setEditIngCost] = useState('0');

  const [movIng, setMovIng] = useState('');
  const [movType, setMovType] = useState('ADJUSTMENT_IN');
  const [movQty, setMovQty] = useState('');
  const [movReason, setMovReason] = useState('');

  const [opnameMap, setOpnameMap] = useState<Record<string, string>>({});
  const [opnameNotes, setOpnameNotes] = useState('');

  const [notice, setNotice] = useState<{ type: 'success' | 'warning' | 'error'; message: string } | null>(null);

  const load = useCallback(async () => {
    try {
      const [ings, movs, uList] = await Promise.all([
        apiFetch<IngredientRecord[]>('/inventory/ingredients'),
        apiFetch<any[]>('/inventory/movements'),
        apiFetch<UnitRecord[]>('/inventory/units'),
      ]);
      setIngredients(ings);
      setMovements(movs);
      setUnits(uList);
      setIngUnit((prev) => (uList.some((u) => u.code === prev) ? prev : uList[0]?.code || 'g'));
      setMovIng((prev) => prev || ings[0]?.id || '');
      const initialOp: Record<string, string> = {};
      ings.forEach((i) => (initialOp[i.id] = i.quantity));
      setOpnameMap(initialOp);
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    load();
  }, [load]);

  const handleCreateIngredient = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      const res = await apiFetch<{ id: string }>('/inventory/ingredients', {
        method: 'POST',
        body: JSON.stringify({
          sku: ingSku.trim(),
          name: ingName.trim(),
          unit_code: ingUnit,
          min_stock: ingMinStock || '0',
          cost_per_unit: ingCost || '0',
          opening_quantity: parseFloat(ingOpeningQty || '0') > 0 ? ingOpeningQty : null,
        }),
      });
      setIngSku('');
      setIngName('');
      setIngMinStock('0');
      setIngCost('0');
      setIngOpeningQty('0');
      if (res?.id) setMovIng(res.id);
      setNotice({ type: 'success', message: 'Bahan baku baru ditambahkan.' });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleSaveEditIngredient = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!editIng) return;
    try {
      await apiFetch(`/inventory/ingredients/${editIng.id}`, {
        method: 'PATCH',
        body: JSON.stringify({
          name: editIngName.trim(),
          min_stock: editIngMin || '0',
          cost_per_unit: editIngCost || '0',
        }),
      });
      setNotice({ type: 'success', message: `Bahan "${editIngName.trim()}" diperbarui.` });
      setEditIng(null);
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleDeleteIngredient = async (i: IngredientRecord) => {
    try {
      await apiFetch(`/inventory/ingredients/${i.id}`, { method: 'DELETE' });
      setNotice({ type: 'success', message: `Bahan "${i.name}" dinonaktifkan/dihapus.` });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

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
            <div className="space-y-4">
              <Card className="p-4">
                <h2 className="text-sm font-bold text-stone-900 mb-3">Tambah Bahan Baku Baru</h2>
                <form onSubmit={handleCreateIngredient} className="grid grid-cols-1 sm:grid-cols-6 gap-3 items-end">
                  <FormField label="SKU">
                    <TextInput placeholder="ING-001" value={ingSku} onChange={(e) => setIngSku(e.target.value)} required />
                  </FormField>
                  <div className="sm:col-span-2">
                    <FormField label="Nama Bahan">
                      <TextInput placeholder="Biji Kopi Arabica" value={ingName} onChange={(e) => setIngName(e.target.value)} required />
                    </FormField>
                  </div>
                  <FormField label="Satuan">
                    <Select value={ingUnit} onChange={(e) => setIngUnit(e.target.value)}>
                      {units.map((u) => <option key={u.code} value={u.code}>{u.code} ({u.name})</option>)}
                    </Select>
                  </FormField>
                  <FormField label="Min. Stok">
                    <NumberInput step="0.01" min="0" value={ingMinStock} onChange={(e) => setIngMinStock(e.target.value)} required />
                  </FormField>
                  <FormField label="Harga/Unit (IDR)">
                    <NumberInput step="0.01" min="0" value={ingCost} onChange={(e) => setIngCost(e.target.value)} required />
                  </FormField>
                  <FormField label="Stok Awal (opsional)">
                    <NumberInput step="0.01" min="0" value={ingOpeningQty} onChange={(e) => setIngOpeningQty(e.target.value)} />
                  </FormField>
                  <Button type="submit" className="sm:col-span-5 sm:justify-self-end">
                    <Plus className="w-4 h-4" /> Tambah Bahan
                  </Button>
                </form>
              </Card>

              <Card className="p-4">
                <h2 className="text-sm font-bold text-stone-900 mb-3">Catat Mutasi Manual (Adjustment / Waste)</h2>
                <form onSubmit={handleManualMove} className="grid grid-cols-1 sm:grid-cols-5 gap-3 items-end">
                  <FormField label="Bahan">
                    <Select value={movIng} onChange={(e) => setMovIng(e.target.value)} required disabled={ingredients.length === 0}>
                      {ingredients.length === 0 && <option value="">— Tambah bahan dulu —</option>}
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
                  <Button type="submit" disabled={ingredients.length === 0}>Simpan</Button>
                </form>
              </Card>
            </div>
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
                  {hasPermission('inventory.manage') && <th className="px-4 py-3 text-right">Aksi</th>}
                </tr>
              </thead>
              <tbody className="divide-y divide-stone-100">
                {ingredients.length === 0 ? (
                  <tr><td colSpan={7} className="px-4 py-6 text-center text-xs text-stone-400">Belum ada bahan baku. Tambahkan bahan di atas.</td></tr>
                ) : ingredients.map((i) => (
                  <tr key={i.id}>
                    <td className="px-4 py-3 font-mono text-xs">{i.sku}</td>
                    <td className="px-4 py-3 font-semibold text-stone-900">{i.name}</td>
                    <td className="px-4 py-3"><StockLevelIndicator quantity={i.quantity} minStock={i.min_stock} unit={i.unit_code} /></td>
                    <td className="px-4 py-3 text-right text-stone-600">{parseFloat(i.min_stock).toLocaleString('id-ID')} {i.unit_code}</td>
                    <td className="px-4 py-3 text-right"><CurrencyText value={i.cost_per_unit} /></td>
                    <td className="px-4 py-3 text-right font-semibold"><CurrencyText value={i.valuation} /></td>
                    {hasPermission('inventory.manage') && (
                      <td className="px-4 py-3 text-right space-x-1 whitespace-nowrap">
                        <Button
                          size="sm"
                          variant="secondary"
                          onClick={() => {
                            setEditIng(i);
                            setEditIngName(i.name);
                            setEditIngMin(i.min_stock);
                            setEditIngCost(i.cost_per_unit);
                          }}
                        >
                          <Pencil className="w-3.5 h-3.5" />
                        </Button>
                        <Button size="sm" variant="danger" onClick={() => handleDeleteIngredient(i)}>
                          <Trash2 className="w-3.5 h-3.5" />
                        </Button>
                      </td>
                    )}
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

      {editIng && (
        <div className="fixed inset-0 z-50 bg-black/50 flex items-center justify-center p-4">
          <form onSubmit={handleSaveEditIngredient} className="bg-white rounded-xl max-w-md w-full p-5 shadow-2xl space-y-4">
            <div>
              <h3 className="text-base font-bold text-stone-900">Edit Bahan Baku</h3>
              <p className="text-xs font-mono text-stone-500">{editIng.sku} ({editIng.unit_code})</p>
            </div>
            <FormField label="Nama Bahan">
              <TextInput value={editIngName} onChange={(e) => setEditIngName(e.target.value)} required />
            </FormField>
            <div className="grid grid-cols-2 gap-3">
              <FormField label="Min. Stok">
                <NumberInput step="0.01" min="0" value={editIngMin} onChange={(e) => setEditIngMin(e.target.value)} required />
              </FormField>
              <FormField label="Harga/Unit (IDR)">
                <NumberInput step="0.01" min="0" value={editIngCost} onChange={(e) => setEditIngCost(e.target.value)} required />
              </FormField>
            </div>
            <div className="flex justify-end gap-2">
              <Button type="button" variant="secondary" onClick={() => setEditIng(null)}>Batal</Button>
              <Button type="submit">Simpan</Button>
            </div>
          </form>
        </div>
      )}
    </div>
  );
};
