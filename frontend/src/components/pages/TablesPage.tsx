import React, { useEffect, useState, useCallback } from 'react';
import { ArrowRightLeft, Plus, Pencil, Trash2 } from 'lucide-react';
import { Button, Card, NumberInput, Select, Spinner, TextInput } from '../atoms';
import { FormField, NotificationBanner, TableStatusCard } from '../molecules';
import { PageToolbar } from '../templates';
import { apiFetch } from '../../lib/api';
import { useAuth } from '../../hooks/useAuth';
import type { DiningArea, DiningTable } from '../../types';

export const TablesPage: React.FC<{ refreshSignal: number }> = ({ refreshSignal }) => {
  const { hasPermission } = useAuth();
  const canManage = hasPermission('table.manage');

  const [areas, setAreas] = useState<DiningArea[]>([]);
  const [tables, setTables] = useState<DiningTable[]>([]);
  const [loading, setLoading] = useState(true);
  const [selected, setSelected] = useState<DiningTable | null>(null);
  const [targetTableId, setTargetTableId] = useState('');
  const [newCode, setNewCode] = useState('');
  const [newCap, setNewCap] = useState('4');
  const [newArea, setNewArea] = useState('');
  const [areaName, setAreaName] = useState('');

  const [editArea, setEditArea] = useState<DiningArea | null>(null);
  const [editAreaName, setEditAreaName] = useState('');
  const [editTable, setEditTable] = useState<DiningTable | null>(null);
  const [editTableCode, setEditTableCode] = useState('');
  const [editTableCap, setEditTableCap] = useState('4');
  const [editTableArea, setEditTableArea] = useState('');

  const [notice, setNotice] = useState<{ type: 'success' | 'error'; message: string } | null>(null);

  const load = useCallback(async () => {
    try {
      const [a, t] = await Promise.all([
        apiFetch<DiningArea[]>('/dining-areas'),
        apiFetch<DiningTable[]>('/tables'),
      ]);
      setAreas(a);
      setTables(t);
      setNewArea((prev) => prev || a[0]?.id || '');
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    load();
  }, [load, refreshSignal]);

  const handleAddArea = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!areaName.trim()) return;
    try {
      const res = await apiFetch<{ id: string }>('/dining-areas', {
        method: 'POST',
        body: JSON.stringify({ name: areaName.trim(), sort_order: areas.length + 1 }),
      });
      setAreaName('');
      if (res?.id) setNewArea(res.id);
      setNotice({ type: 'success', message: 'Area meja baru ditambahkan.' });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleSaveEditArea = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!editArea) return;
    try {
      await apiFetch(`/dining-areas/${editArea.id}`, {
        method: 'PATCH',
        body: JSON.stringify({ name: editAreaName.trim() }),
      });
      setNotice({ type: 'success', message: `Area "${editAreaName.trim()}" diperbarui.` });
      setEditArea(null);
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleDeleteArea = async (a: DiningArea) => {
    try {
      await apiFetch(`/dining-areas/${a.id}`, { method: 'DELETE' });
      setNotice({ type: 'success', message: `Area "${a.name}" dihapus.` });
      if (newArea === a.id) setNewArea('');
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const updateStatus = async (status: string) => {
    if (!selected) return;
    try {
      await apiFetch(`/tables/${selected.id}/status`, {
        method: 'PATCH',
        body: JSON.stringify({ status }),
      });
      setNotice({ type: 'success', message: `Status meja ${selected.table_code} diperbarui menjadi ${status}.` });
      setSelected(null);
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleSaveEditTable = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!editTable) return;
    try {
      await apiFetch(`/tables/${editTable.id}`, {
        method: 'PATCH',
        body: JSON.stringify({
          area_id: editTableArea,
          table_code: editTableCode.trim(),
          capacity: parseInt(editTableCap, 10) || 1,
        }),
      });
      setNotice({ type: 'success', message: `Meja ${editTableCode.trim()} diperbarui.` });
      setEditTable(null);
      setSelected(null);
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleDeleteTable = async (t: DiningTable) => {
    try {
      await apiFetch(`/tables/${t.id}`, { method: 'DELETE' });
      setNotice({ type: 'success', message: `Meja ${t.table_code} dihapus.` });
      setSelected(null);
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleTransfer = async () => {
    if (!selected || !targetTableId) return;
    try {
      await apiFetch('/tables/transfer', {
        method: 'POST',
        body: JSON.stringify({ from_table_id: selected.id, to_table_id: targetTableId }),
      });
      setNotice({ type: 'success', message: 'Order berhasil dipindahkan antar meja.' });
      setSelected(null);
      setTargetTableId('');
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleAddTable = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newArea) {
      setNotice({ type: 'error', message: 'Buat dan pilih area meja terlebih dahulu.' });
      return;
    }
    try {
      await apiFetch('/tables', {
        method: 'POST',
        body: JSON.stringify({ area_id: newArea, table_code: newCode, capacity: parseInt(newCap, 10) }),
      });
      setNewCode('');
      setNotice({ type: 'success', message: 'Meja baru ditambahkan.' });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  if (loading) return <Spinner />;

  return (
    <div className="space-y-4">
      {notice && <NotificationBanner type={notice.type} message={notice.message} onClose={() => setNotice(null)} />}
      <PageToolbar description="Kelola status okupansi meja, pembersihan, reservasi, dan transfer order antar meja." />

      <div className="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 lg:grid-cols-4 gap-3">
        {tables.map((t) => (
          <TableStatusCard key={t.id} table={t} selected={selected?.id === t.id} onClick={setSelected} />
        ))}
      </div>

      {selected && canManage && (
        <Card className="p-4 space-y-3 border-amber-300">
          <div className="flex items-center justify-between gap-2">
            <h3 className="text-sm font-bold text-stone-900">Kelola Meja {selected.table_code}</h3>
            <div className="flex gap-1.5">
              <Button
                size="sm"
                variant="secondary"
                onClick={() => {
                  setEditTable(selected);
                  setEditTableCode(selected.table_code);
                  setEditTableCap(String(selected.capacity));
                  setEditTableArea(selected.area_id);
                }}
              >
                <Pencil className="w-3.5 h-3.5" /> Edit
              </Button>
              <Button size="sm" variant="danger" onClick={() => handleDeleteTable(selected)}>
                <Trash2 className="w-3.5 h-3.5" /> Hapus
              </Button>
            </div>
          </div>
          <div className="flex flex-wrap gap-2">
            {['AVAILABLE', 'RESERVED', 'CLEANING', 'OUT_OF_SERVICE'].map((st) => (
              <Button key={st} size="sm" variant="secondary" onClick={() => updateStatus(st)}>
                Set {st}
              </Button>
            ))}
          </div>
          {selected.active_order_id && (
            <div className="pt-3 border-t border-stone-200 flex flex-col sm:flex-row gap-2 items-end">
              <div className="flex-1">
                <FormField label="Pindahkan Order Aktif ke Meja">
                  <Select value={targetTableId} onChange={(e) => setTargetTableId(e.target.value)}>
                    <option value="">— Pilih meja tujuan —</option>
                    {tables
                      .filter((t) => !t.active_order_id && t.status !== 'OUT_OF_SERVICE' && t.id !== selected.id)
                      .map((t) => (
                        <option key={t.id} value={t.id}>{t.table_code} ({t.area_name})</option>
                      ))}
                  </Select>
                </FormField>
              </div>
              <Button size="sm" onClick={handleTransfer}>
                <ArrowRightLeft className="w-4 h-4" /> Pindahkan
              </Button>
            </div>
          )}
        </Card>
      )}

      {canManage && (
        <div className="space-y-4">
          <Card className="p-4">
            <h3 className="text-sm font-bold text-stone-900 mb-3">Area Meja</h3>
            <form onSubmit={handleAddArea} className="grid grid-cols-1 sm:grid-cols-3 gap-3 items-end">
              <div className="sm:col-span-2">
                <FormField label="Nama Area">
                  <TextInput placeholder="Contoh: Indoor / Outdoor / VIP" value={areaName} onChange={(e) => setAreaName(e.target.value)} required />
                </FormField>
              </div>
              <Button type="submit"><Plus className="w-4 h-4" /> Tambah Area</Button>
            </form>
            {areas.length > 0 && (
              <div className="flex flex-wrap gap-2 mt-3">
                {areas.map((a) => (
                  <div key={a.id} className="inline-flex items-center gap-1.5 rounded-lg border border-stone-200 bg-stone-50 px-2.5 py-1 text-xs">
                    <span className="font-semibold text-stone-800">{a.name}</span>
                    <button
                      type="button"
                      title="Edit area"
                      onClick={() => {
                        setEditArea(a);
                        setEditAreaName(a.name);
                      }}
                      className="text-stone-500 hover:text-amber-700"
                    >
                      <Pencil className="w-3.5 h-3.5" />
                    </button>
                    <button
                      type="button"
                      title="Hapus area"
                      onClick={() => handleDeleteArea(a)}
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
            <h3 className="text-sm font-bold text-stone-900 mb-3">Tambah Meja Baru</h3>
            <form onSubmit={handleAddTable} className="grid grid-cols-1 sm:grid-cols-4 gap-3 items-end">
              <FormField label="Area">
                <Select value={newArea} onChange={(e) => setNewArea(e.target.value)} required disabled={areas.length === 0}>
                  {areas.length === 0 && <option value="">— Buat area dulu —</option>}
                  {areas.map((a) => <option key={a.id} value={a.id}>{a.name}</option>)}
                </Select>
              </FormField>
              <FormField label="Kode Meja">
                <TextInput placeholder="C01" value={newCode} onChange={(e) => setNewCode(e.target.value)} required />
              </FormField>
              <FormField label="Kapasitas">
                <NumberInput value={newCap} onChange={(e) => setNewCap(e.target.value)} min={1} required />
              </FormField>
              <Button type="submit" disabled={areas.length === 0}><Plus className="w-4 h-4" /> Tambah</Button>
            </form>
          </Card>
        </div>
      )}

      {editArea && (
        <div className="fixed inset-0 z-50 bg-black/50 flex items-center justify-center p-4">
          <form onSubmit={handleSaveEditArea} className="bg-white rounded-xl max-w-md w-full p-5 shadow-2xl space-y-4">
            <h3 className="text-base font-bold text-stone-900">Edit Area Meja</h3>
            <FormField label="Nama Area">
              <TextInput value={editAreaName} onChange={(e) => setEditAreaName(e.target.value)} required />
            </FormField>
            <div className="flex justify-end gap-2">
              <Button type="button" variant="secondary" onClick={() => setEditArea(null)}>Batal</Button>
              <Button type="submit">Simpan</Button>
            </div>
          </form>
        </div>
      )}

      {editTable && (
        <div className="fixed inset-0 z-50 bg-black/50 flex items-center justify-center p-4">
          <form onSubmit={handleSaveEditTable} className="bg-white rounded-xl max-w-md w-full p-5 shadow-2xl space-y-4">
            <h3 className="text-base font-bold text-stone-900">Edit Meja</h3>
            <FormField label="Area">
              <Select value={editTableArea} onChange={(e) => setEditTableArea(e.target.value)} required>
                {areas.map((a) => <option key={a.id} value={a.id}>{a.name}</option>)}
              </Select>
            </FormField>
            <div className="grid grid-cols-2 gap-3">
              <FormField label="Kode Meja">
                <TextInput value={editTableCode} onChange={(e) => setEditTableCode(e.target.value)} required />
              </FormField>
              <FormField label="Kapasitas">
                <NumberInput min="1" value={editTableCap} onChange={(e) => setEditTableCap(e.target.value)} required />
              </FormField>
            </div>
            <div className="flex justify-end gap-2">
              <Button type="button" variant="secondary" onClick={() => setEditTable(null)}>Batal</Button>
              <Button type="submit">Simpan</Button>
            </div>
          </form>
        </div>
      )}
    </div>
  );
};
