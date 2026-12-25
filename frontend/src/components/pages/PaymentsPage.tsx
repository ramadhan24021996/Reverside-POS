import React, { useEffect, useState, useCallback } from 'react';
import { RotateCcw, RefreshCw, Receipt } from 'lucide-react';
import { Badge, Button, Card, CurrencyText, NumberInput, Spinner, TextInput, statusTone } from '../atoms';
import { FormField, NotificationBanner } from '../molecules';
import { ReceiptPreviewModal } from '../organisms';
import { PageToolbar } from '../templates';
import { apiFetch } from '../../lib/api';
import { formatDateTime } from '../../lib/format';
import { useAuth } from '../../hooks/useAuth';
import type { PaymentRecord, ReceiptRecord } from '../../types';

export const PaymentsPage: React.FC<{ refreshSignal: number }> = ({ refreshSignal }) => {
  const { hasPermission } = useAuth();
  const [rows, setRows] = useState<PaymentRecord[]>([]);
  const [loading, setLoading] = useState(true);
  const [refundTarget, setRefundTarget] = useState<PaymentRecord | null>(null);
  const [refundAmt, setRefundAmt] = useState('');
  const [refundReason, setRefundReason] = useState('');
  const [receipt, setReceipt] = useState<ReceiptRecord | null>(null);
  const [notice, setNotice] = useState<{ type: 'success' | 'warning' | 'error'; message: string } | null>(null);

  const load = useCallback(async () => {
    try {
      const data = await apiFetch<PaymentRecord[]>('/payments');
      setRows(data);
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    load();
  }, [load, refreshSignal]);

  const handleRefund = async () => {
    if (!refundTarget) return;
    try {
      await apiFetch(`/payments/${refundTarget.id}/refund`, {
        method: 'POST',
        body: JSON.stringify({ amount: refundAmt, reason: refundReason }),
      });
      setNotice({ type: 'success', message: `Refund untuk ${refundTarget.payment_ref} berhasil dicatat & diaudit.` });
      setRefundTarget(null);
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleSimulate = async (id: string, outcome: 'SUCCEEDED' | 'FAILED') => {
    try {
      await apiFetch(`/payments/${id}/sandbox-simulate`, {
        method: 'POST',
        body: JSON.stringify({ outcome }),
      });
      setNotice({ type: outcome === 'SUCCEEDED' ? 'success' : 'warning', message: `Simulasi webhook: ${outcome}` });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  if (loading) return <Spinner />;

  return (
    <div className="space-y-4">
      {notice && <NotificationBanner type={notice.type} message={notice.message} onClose={() => setNotice(null)} />}
      <PageToolbar
        description="QRIS/Kartu berjalan dalam mode SANDBOX (non-live) dengan verifikasi tanda tangan HMAC-SHA256."
        actions={
          <Button size="sm" variant="secondary" onClick={load}><RefreshCw className="w-4 h-4" /> Refresh</Button>
        }
      />

      <Card className="overflow-x-auto">
        <table className="w-full text-sm">
          <thead className="bg-stone-50 text-xs text-stone-500 uppercase border-b border-stone-200">
            <tr>
              <th className="px-4 py-3 text-left">Referensi</th>
              <th className="px-4 py-3 text-left">Order</th>
              <th className="px-4 py-3 text-left">Metode</th>
              <th className="px-4 py-3 text-left">Status</th>
              <th className="px-4 py-3 text-right">Nominal</th>
              <th className="px-4 py-3 text-right">Refund</th>
              <th className="px-4 py-3 text-left">Waktu</th>
              <th className="px-4 py-3 text-right">Aksi</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-stone-100">
            {rows.map((p) => (
              <tr key={p.id} className="hover:bg-stone-50">
                <td className="px-4 py-3">
                  <div className="font-mono text-xs font-semibold text-stone-900">{p.payment_ref}</div>
                  {p.provider_mode === 'SANDBOX' && <Badge tone="amber">SANDBOX</Badge>}
                </td>
                <td className="px-4 py-3 text-stone-700">{p.order_number}</td>
                <td className="px-4 py-3 text-stone-700">{p.method}</td>
                <td className="px-4 py-3"><Badge tone={statusTone(p.status)} dot>{p.status}</Badge></td>
                <td className="px-4 py-3 text-right font-semibold"><CurrencyText value={p.amount} /></td>
                <td className="px-4 py-3 text-right text-red-600">
                  {parseFloat(p.refunded_amount) > 0 ? <CurrencyText value={p.refunded_amount} /> : '-'}
                </td>
                <td className="px-4 py-3 text-xs text-stone-500">{formatDateTime(p.created_at)}</td>
                <td className="px-4 py-3 text-right space-x-1">
                  {p.status === 'PENDING' && p.provider_mode === 'SANDBOX' && hasPermission('payment.create') && (
                    <>
                      <Button size="sm" variant="success" onClick={() => handleSimulate(p.id, 'SUCCEEDED')}>Verify</Button>
                      <Button size="sm" variant="danger" onClick={() => handleSimulate(p.id, 'FAILED')}>Fail</Button>
                    </>
                  )}
                  {p.receipt_id && (
                    <Button
                      size="sm"
                      variant="secondary"
                      onClick={async () => {
                        try {
                          setReceipt(await apiFetch<ReceiptRecord>(`/receipts/${p.receipt_id}`));
                        } catch (e: any) {
                          setNotice({ type: 'error', message: e.message || 'Gagal memuat struk.' });
                        }
                      }}
                    >
                      <Receipt className="w-3.5 h-3.5" />
                    </Button>
                  )}
                  {hasPermission('payment.refund') &&
                    (p.status === 'SUCCEEDED' || p.status === 'PARTIALLY_REFUNDED') && (
                      <Button
                        size="sm"
                        variant="danger"
                        onClick={() => {
                          setRefundTarget(p);
                          setRefundAmt((parseFloat(p.amount) - parseFloat(p.refunded_amount)).toString());
                          setRefundReason('');
                        }}
                      >
                        <RotateCcw className="w-3.5 h-3.5" /> Refund
                      </Button>
                    )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </Card>

      {refundTarget && (
        <div className="fixed inset-0 z-50 bg-black/50 flex items-center justify-center p-4">
          <div className="bg-white rounded-xl max-w-md w-full p-5 space-y-3 shadow-xl">
            <h3 className="text-base font-bold text-stone-900">Refund Pembayaran</h3>
            <p className="text-xs text-stone-500">{refundTarget.payment_ref} · {refundTarget.order_number}</p>
            <FormField label="Nominal Refund (IDR)">
              <NumberInput value={refundAmt} onChange={(e) => setRefundAmt(e.target.value)} />
            </FormField>
            <FormField label="Alasan Refund (Wajib)">
              <TextInput value={refundReason} onChange={(e) => setRefundReason(e.target.value)} placeholder="Contoh: Pesanan dibatalkan / salah saji" />
            </FormField>
            <div className="flex justify-end gap-2 pt-2">
              <Button variant="secondary" onClick={() => setRefundTarget(null)}>Batal</Button>
              <Button variant="danger" onClick={handleRefund}>Proses Refund</Button>
            </div>
          </div>
        </div>
      )}

      <ReceiptPreviewModal receipt={receipt} onClose={() => setReceipt(null)} />
    </div>
  );
};
