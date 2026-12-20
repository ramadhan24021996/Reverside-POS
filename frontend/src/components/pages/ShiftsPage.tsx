import React, { useEffect, useState, useCallback } from 'react';
import { Badge, Button, Card, CurrencyText, NumberInput, Select, Spinner, TextInput, statusTone } from '../atoms';
import { FormField, NotificationBanner } from '../molecules';
import { apiFetch } from '../../lib/api';
import { formatDateTime } from '../../lib/format';
import { useAuth } from '../../hooks/useAuth';
import type { ShiftRecord } from '../../types';

export const ShiftsPage: React.FC = () => {
  const { hasPermission } = useAuth();
  const [current, setCurrent] = useState<any | null>(null);
  const [history, setHistory] = useState<ShiftRecord[]>([]);
  const [loading, setLoading] = useState(true);
  const [openingFloat, setOpeningFloat] = useState('500000');
  const [movType, setMovType] = useState<'CASH_IN' | 'CASH_OUT'>('CASH_IN');
  const [movAmt, setMovAmt] = useState('');
  const [movReason, setMovReason] = useState('');
  const [countedCash, setCountedCash] = useState('');
  const [varReason, setVarReason] = useState('');
  const [notice, setNotice] = useState<{ type: 'success' | 'warning' | 'error'; message: string } | null>(null);

  const load = useCallback(async () => {
    try {
      const [cur, list] = await Promise.all([
        apiFetch('/shifts/current'),
        apiFetch<ShiftRecord[]>('/shifts'),
      ]);
      setCurrent(cur);
      setHistory(list);
      if (cur) setCountedCash(cur.expected_cash);
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    load();
  }, [load]);

  const handleOpen = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await apiFetch('/shifts/open', { method: 'POST', body: JSON.stringify({ opening_float: openingFloat }) });
      setNotice({ type: 'success', message: 'Shift kasir dibuka.' });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleMovement = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!current) return;
    try {
      await apiFetch(`/shifts/${current.id}/cash-movement`, {
        method: 'POST',
        body: JSON.stringify({ movement_type: movType, amount: movAmt, reason: movReason }),
      });
      setMovAmt('');
      setMovReason('');
      setNotice({ type: 'success', message: 'Mutasi kas laci dicatat.' });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleClose = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!current) return;
    try {
      const res = await apiFetch(`/shifts/${current.id}/close`, {
        method: 'POST',
        body: JSON.stringify({ counted_cash: countedCash, variance_reason: varReason || null }),
      });
      setNotice({
        type: res.status === 'PENDING_APPROVAL' ? 'warning' : 'success',
        message: `Shift ditutup (${res.status}). Selisih: Rp ${parseFloat(res.variance).toLocaleString('id-ID')}`,
      });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleApprove = async (id: string) => {
    try {
      await apiFetch(`/shifts/${id}/approve`, { method: 'POST' });
      setNotice({ type: 'success', message: 'Selisih shift disetujui.' });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  if (loading) return <Spinner />;

  return (
    <div className="space-y-4">
      {notice && <NotificationBanner type={notice.type} message={notice.message} onClose={() => setNotice(null)} />}

      {!current && hasPermission('shift.manage') && (
        <Card className="p-4">
          <h2 className="text-sm font-bold text-stone-900 mb-3">Buka Shift Kasir Baru</h2>
          <form onSubmit={handleOpen} className="flex flex-col sm:flex-row gap-3 items-end">
            <div className="flex-1 max-w-xs">
              <FormField label="Modal Awal Kas (IDR)">
                <NumberInput value={openingFloat} onChange={(e) => setOpeningFloat(e.target.value)} required />
              </FormField>
            </div>
            <Button type="submit">Buka Shift</Button>
          </form>
        </Card>
      )}

      {current && (
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          <Card className="p-4 space-y-3">
            <div className="flex items-center justify-between">
              <div>
                <h2 className="text-sm font-bold text-stone-900">Shift Aktif: {current.shift_number}</h2>
                <p className="text-xs text-stone-500">Dibuka: {formatDateTime(current.opened_at)}</p>
              </div>
              <Badge tone="blue" dot>OPEN</Badge>
            </div>
            <div className="grid grid-cols-2 gap-2 text-sm bg-stone-50 p-3 rounded-lg">
              <span className="text-stone-500">Modal Awal</span><CurrencyText value={current.opening_float} className="text-right font-semibold" />
              <span className="text-stone-500">Penjualan Tunai</span><CurrencyText value={current.cash_sales} className="text-right font-semibold text-emerald-700" />
              <span className="text-stone-500">Kas Masuk</span><CurrencyText value={current.cash_in} className="text-right font-semibold" />
              <span className="text-stone-500">Kas Keluar</span><CurrencyText value={current.cash_out} className="text-right font-semibold text-red-600" />
              <span className="text-stone-500">Refund Tunai</span><CurrencyText value={current.cash_refunds} className="text-right font-semibold text-red-600" />
              <span className="font-bold border-t border-stone-200 pt-2">Kas Diharapkan</span>
              <CurrencyText value={current.expected_cash} className="text-right font-bold border-t border-stone-200 pt-2 text-amber-700" />
            </div>

            <form onSubmit={handleMovement} className="space-y-2 pt-2 border-t border-stone-200">
              <p className="text-xs font-bold text-stone-700">Catat Kas Masuk / Keluar</p>
              <div className="grid grid-cols-2 gap-2">
                <Select value={movType} onChange={(e) => setMovType(e.target.value as any)}>
                  <option value="CASH_IN">CASH_IN</option>
                  <option value="CASH_OUT">CASH_OUT</option>
                </Select>
                <NumberInput placeholder="Nominal" value={movAmt} onChange={(e) => setMovAmt(e.target.value)} required />
              </div>
              <TextInput placeholder="Alasan wajib diisi" value={movReason} onChange={(e) => setMovReason(e.target.value)} required />
              <Button size="sm" variant="secondary" type="submit">Simpan Mutasi</Button>
            </form>
          </Card>

          <Card className="p-4 space-y-3">
            <h2 className="text-sm font-bold text-stone-900">Tutup Shift &amp; Rekonsiliasi Kas</h2>
            <form onSubmit={handleClose} className="space-y-3">
              <FormField label="Kas Fisik Dihitung (IDR)">
                <NumberInput value={countedCash} onChange={(e) => setCountedCash(e.target.value)} required />
              </FormField>
              <p className="text-xs text-stone-600">
                Estimasi Selisih:{' '}
                <strong>
                  <CurrencyText value={(parseFloat(countedCash) || 0) - parseFloat(current.expected_cash)} />
                </strong>
              </p>
              <FormField label="Alasan Selisih (Wajib jika tidak Rp 0)">
                <TextInput value={varReason} onChange={(e) => setVarReason(e.target.value)} />
              </FormField>
              <Button type="submit" variant="danger" className="w-full">Tutup &amp; Kunci Shift</Button>
            </form>
          </Card>
        </div>
      )}

      <Card className="overflow-x-auto">
        <div className="px-4 py-3 border-b border-stone-200">
          <h3 className="text-sm font-bold text-stone-900">Riwayat Shift Kasir</h3>
        </div>
        <table className="w-full text-sm">
          <thead className="bg-stone-50 text-xs text-stone-500 uppercase border-b border-stone-200">
            <tr>
              <th className="px-4 py-3 text-left">Shift</th>
              <th className="px-4 py-3 text-left">Kasir</th>
              <th className="px-4 py-3 text-left">Status</th>
              <th className="px-4 py-3 text-right">Expected</th>
              <th className="px-4 py-3 text-right">Counted</th>
              <th className="px-4 py-3 text-right">Selisih</th>
              <th className="px-4 py-3 text-right">Aksi</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-stone-100">
            {history.map((s) => (
              <tr key={s.id}>
                <td className="px-4 py-3 font-mono text-xs">{s.shift_number}<div className="text-stone-400">{formatDateTime(s.opened_at)}</div></td>
                <td className="px-4 py-3">{s.cashier_name}</td>
                <td className="px-4 py-3"><Badge tone={statusTone(s.status)}>{s.status}</Badge></td>
                <td className="px-4 py-3 text-right"><CurrencyText value={s.expected_cash} /></td>
                <td className="px-4 py-3 text-right"><CurrencyText value={s.counted_cash} /></td>
                <td className="px-4 py-3 text-right font-semibold"><CurrencyText value={s.variance} /></td>
                <td className="px-4 py-3 text-right">
                  {s.status === 'PENDING_APPROVAL' && hasPermission('shift.approve') && (
                    <Button size="sm" variant="success" onClick={() => handleApprove(s.id)}>Setujui</Button>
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
