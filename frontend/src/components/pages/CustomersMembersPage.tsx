import React, { useEffect, useState, useCallback } from 'react';
import { Badge, Button, Card, Checkbox, Spinner, TextInput } from '../atoms';
import { FormField, NotificationBanner } from '../molecules';
import { apiFetch } from '../../lib/api';
import { formatDateTime } from '../../lib/format';
import { useAuth } from '../../hooks/useAuth';
import type { CustomerRecord } from '../../types';

export const CustomersPage: React.FC = () => {
  const { hasPermission } = useAuth();
  const [rows, setRows] = useState<CustomerRecord[]>([]);
  const [loading, setLoading] = useState(true);
  const [name, setName] = useState('');
  const [phone, setPhone] = useState('');
  const [asMember, setAsMember] = useState(true);
  const [notice, setNotice] = useState<{ type: 'success' | 'error'; message: string } | null>(null);

  const load = useCallback(async () => {
    try {
      setRows(await apiFetch<CustomerRecord[]>('/customers'));
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message || 'Gagal memuat daftar pelanggan.' });
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => { load(); }, [load]);

  const handleAdd = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await apiFetch('/customers', {
        method: 'POST',
        body: JSON.stringify({ display_name: name, phone, register_as_member: asMember }),
      });
      setName('');
      setPhone('');
      setNotice({ type: 'success', message: 'Pelanggan berhasil ditambahkan.' });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  if (loading) return <Spinner />;

  return (
    <div className="space-y-4">
      {notice && <NotificationBanner type={notice.type} message={notice.message} onClose={() => setNotice(null)} />}
      {hasPermission('customer.manage') && (
        <Card className="p-4">
          <h2 className="text-sm font-bold mb-3">Tambah Pelanggan</h2>
          <form onSubmit={handleAdd} className="grid grid-cols-1 sm:grid-cols-4 gap-3 items-end">
            <FormField label="Nama"><TextInput value={name} onChange={(e) => setName(e.target.value)} required /></FormField>
            <FormField label="Telepon"><TextInput value={phone} onChange={(e) => setPhone(e.target.value)} /></FormField>
            <label className="flex items-center gap-2 text-sm pb-2">
              <Checkbox checked={asMember} onChange={(e) => setAsMember(e.target.checked)} />
              <span>Daftarkan sebagai Member</span>
            </label>
            <Button type="submit">Simpan</Button>
          </form>
        </Card>
      )}
      <Card className="overflow-x-auto">
        <table className="w-full text-sm">
          <thead className="bg-stone-50 text-xs text-stone-500 uppercase border-b border-stone-200">
            <tr>
              <th className="px-4 py-3 text-left">Nama</th>
              <th className="px-4 py-3 text-left">Telepon</th>
              <th className="px-4 py-3 text-left">Member</th>
              <th className="px-4 py-3 text-right">Saldo Poin</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-stone-100">
            {rows.map((c) => (
              <tr key={c.id}>
                <td className="px-4 py-3 font-semibold">{c.display_name}</td>
                <td className="px-4 py-3 text-stone-600">{c.phone || '-'}</td>
                <td className="px-4 py-3">{c.member_code ? <Badge tone="amber">{c.member_code} · {c.tier}</Badge> : '-'}</td>
                <td className="px-4 py-3 text-right font-bold">{c.points_balance}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </Card>
    </div>
  );
};

export const MembersPage: React.FC = () => {
  const [members, setMembers] = useState<any[]>([]);
  const [ledger, setLedger] = useState<any[]>([]);
  const [selected, setSelected] = useState<any | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    apiFetch<any[]>('/members')
      .then(setMembers)
      .catch((e: any) => setError(e.message || 'Gagal memuat daftar member.'))
      .finally(() => setLoading(false));
  }, []);

  const openLedger = async (m: any) => {
    setSelected(m);
    setError(null);
    try {
      setLedger(await apiFetch<any[]>(`/members/${m.id}/ledger`));
    } catch (e: any) {
      setError(e.message || 'Gagal memuat buku besar poin.');
      setLedger([]);
    }
  };

  if (loading) return <Spinner />;

  return (
    <div className="space-y-4">
      {error && <NotificationBanner type="error" message={error} onClose={() => setError(null)} />}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
      <Card className="overflow-x-auto">
        <div className="px-4 py-3 border-b border-stone-200 font-bold text-sm">Daftar Member</div>
        <table className="w-full text-sm">
          <tbody className="divide-y divide-stone-100">
            {members.map((m) => (
              <tr key={m.id} className="hover:bg-stone-50">
                <td className="px-4 py-3">
                  <p className="font-semibold">{m.display_name}</p>
                  <p className="text-xs text-stone-500 font-mono">{m.member_code} · {m.tier}</p>
                </td>
                <td className="px-4 py-3 text-right font-bold text-amber-700">{m.points_balance} pts</td>
                <td className="px-4 py-3 text-right">
                  <Button size="sm" variant="secondary" onClick={() => openLedger(m)}>Buku Besar Poin</Button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </Card>

      <Card className="p-4">
        <h3 className="text-sm font-bold mb-3">
          {selected ? `Points Ledger — ${selected.display_name} (${selected.member_code})` : 'Pilih member untuk melihat mutasi poin'}
        </h3>
        {selected && (
          <div className="divide-y divide-stone-100 text-sm">
            {ledger.map((l) => (
              <div key={l.id} className="py-2 flex justify-between items-center">
                <div>
                  <Badge tone={l.points_delta >= 0 ? 'green' : 'red'}>{l.entry_type}</Badge>
                  <span className="ml-2 text-xs text-stone-600">{l.reason}</span>
                  <div className="text-[10px] text-stone-400">{formatDateTime(l.created_at)}</div>
                </div>
                <span className={`font-bold font-mono ${l.points_delta >= 0 ? 'text-emerald-700' : 'text-red-600'}`}>
                  {l.points_delta > 0 ? '+' : ''}{l.points_delta}
                </span>
              </div>
            ))}
          </div>
        )}
      </Card>
      </div>
    </div>
  );
};
