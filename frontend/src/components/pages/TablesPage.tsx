import React, { useEffect, useState, useCallback } from 'react';
import { ArrowRightLeft, Plus } from 'lucide-react';
import { Button, Card, NumberInput, Select, Spinner, TextInput } from '../atoms';
import { FormField, NotificationBanner, TableStatusCard } from '../molecules';
import { PageToolbar } from '../templates';
import { apiFetch } from '../../lib/api';
import { useAuth } from '../../hooks/useAuth';
import type { DiningArea, DiningTable } from '../../types';

export const TablesPage: React.FC<{ refreshSignal: number }> = ({ refreshSignal }) => {
  const { hasPermission } = useAuth();
  const [areas, setAreas] = useState<DiningArea[]>([]);
  const [tables, setTables] = useState<DiningTable[]>([]);
  const [loading, setLoading] = useState(true);
  const [selected, setSelected] = useState<DiningTable | null>(null);
  const [targetTableId, setTargetTableId] = useState('');
  const [newCode, setNewCode] = useState('');
  const [newCap, setNewCap] = useState('4');
  const [newArea, setNewArea] = useState('');
  const [areaName, setAreaName] = useState('');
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

      {selected && hasPermission('table.manage') && (
        <Card className="p-4 space-y-3 border-amber-300">
          <h3 className="text-sm font-bold text-stone-900">Kelola Meja {selected.table_code}</h3>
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

      {hasPermission('table.manage') && (
        <div className="space-y-4">
          <Card className="p-4">
            <h3 className="text-sm font-bold text-stone-900 mb-3">Tambah Area Meja</h3>
            <form onSubmit={handleAddArea} className="grid grid-cols-1 sm:grid-cols-3 gap-3 items-end">
              <div className="sm:col-span-2">
                <FormField label="Nama Area">
                  <TextInput placeholder="Contoh: Indoor / Outdoor / VIP" value={areaName} onChange={(e) => setAreaName(e.target.value)} required />
                </FormField>
              </div>
              <Button type="submit"><Plus className="w-4 h-4" /> Tambah Area</Button>
            </form>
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
    </div>
  );
};
