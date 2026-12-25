import React, { useEffect, useState, useCallback } from 'react';
import { Printer } from 'lucide-react';
import { Badge, Button, Card, CurrencyText, Spinner } from '../atoms';
import { NotificationBanner } from '../molecules';
import { ReceiptPreviewModal } from '../organisms';
import { apiFetch } from '../../lib/api';
import { formatDateTime } from '../../lib/format';
import { useAuth } from '../../hooks/useAuth';
import type { ReceiptRecord } from '../../types';

export const ReceiptsPage: React.FC = () => {
  const { hasPermission } = useAuth();
  const [rows, setRows] = useState<ReceiptRecord[]>([]);
  const [selected, setSelected] = useState<ReceiptRecord | null>(null);
  const [loading, setLoading] = useState(true);
  const [notice, setNotice] = useState<{ type: 'success' | 'error'; message: string } | null>(null);

  const load = useCallback(async () => {
    try {
      setRows(await apiFetch<ReceiptRecord[]>('/receipts'));
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    load();
  }, [load]);

  const handleReprint = async (id: string) => {
    try {
      const res = await apiFetch(`/receipts/${id}/reprint`, { method: 'POST' });
      setNotice({ type: 'success', message: `Cetak ulang ${res.receipt_number} dicatat ke audit log.` });
      await load();
      const fresh = await apiFetch<ReceiptRecord>(`/receipts/${id}`);
      setSelected(fresh);
      setTimeout(() => window.print(), 200);
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleEmail = async (id: string, toEmail: string) => {
    try {
      const res = await apiFetch<{ ok: boolean; receipt_number: string; to_email: string }>(
        `/receipts/${id}/email`,
        {
          method: 'POST',
          body: JSON.stringify({ to_email: toEmail }),
        }
      );
      setNotice({
        type: 'success',
        message: `Struk ${res.receipt_number} berhasil dikirim ke ${res.to_email}.`,
      });
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message || 'Gagal mengirim struk via email.' });
    }
  };

  if (loading) return <Spinner />;

  return (
    <div className="space-y-4">
      {notice && <NotificationBanner type={notice.type} message={notice.message} onClose={() => setNotice(null)} />}
      <Card className="overflow-x-auto">
        <table className="w-full text-sm">
          <thead className="bg-stone-50 text-xs text-stone-500 uppercase border-b border-stone-200">
            <tr>
              <th className="px-4 py-3 text-left">No. Struk</th>
              <th className="px-4 py-3 text-left">Order</th>
              <th className="px-4 py-3 text-left">Metode</th>
              <th className="px-4 py-3 text-right">Total</th>
              <th className="px-4 py-3 text-center">Reprint</th>
              <th className="px-4 py-3 text-left">Waktu</th>
              <th className="px-4 py-3 text-right">Aksi</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-stone-100">
            {rows.map((r) => (
              <tr key={r.id}>
                <td className="px-4 py-3 font-mono text-xs font-semibold">{r.receipt_number}</td>
                <td className="px-4 py-3">{r.snapshot.order_number}</td>
                <td className="px-4 py-3">{r.snapshot.payment_method}</td>
                <td className="px-4 py-3 text-right font-semibold"><CurrencyText value={r.snapshot.total_amount} /></td>
                <td className="px-4 py-3 text-center"><Badge tone={r.reprint_count > 0 ? 'amber' : 'neutral'}>{r.reprint_count}×</Badge></td>
                <td className="px-4 py-3 text-xs text-stone-500">{formatDateTime(r.issued_at)}</td>
                <td className="px-4 py-3 text-right">
                  <Button size="sm" variant="secondary" onClick={() => setSelected(r)}>
                    <Printer className="w-3.5 h-3.5" /> Buka
                  </Button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </Card>
      <ReceiptPreviewModal
        receipt={selected}
        onClose={() => setSelected(null)}
        onReprint={hasPermission('receipt.reprint') ? handleReprint : undefined}
        onEmail={hasPermission('receipt.view') ? handleEmail : undefined}
      />
    </div>
  );
};
