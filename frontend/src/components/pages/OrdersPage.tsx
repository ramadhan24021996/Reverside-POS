import React, { useEffect, useState, useCallback } from 'react';
import { Eye, CheckCircle, XCircle, Banknote, QrCode, RefreshCw, Plus, Send, Award } from 'lucide-react';
import { QRCodeSVG } from 'qrcode.react';
import { Badge, Button, Card, CurrencyText, NumberInput, Select, Spinner, TextInput, statusTone } from '../atoms';
import { FormField, NotificationBanner, PriceBreakdown } from '../molecules';
import { ReceiptPreviewModal } from '../organisms';
import { ActionFeedbackOverlay, type ActionFeedbackState } from '../molecules/ActionFeedbackOverlay';
import { PageToolbar } from '../templates';
import { apiFetch } from '../../lib/api';
import { formatDateTime, newIdempotencyKey } from '../../lib/format';
import { useAuth } from '../../hooks/useAuth';
import type { OrderDetail, OrderSummary, Product, ReceiptRecord } from '../../types';

export const OrdersPage: React.FC<{ refreshSignal: number }> = ({ refreshSignal }) => {
  const { hasPermission } = useAuth();
  const [orders, setOrders] = useState<OrderSummary[]>([]);
  const [filterStatus, setFilterStatus] = useState('');
  const [loading, setLoading] = useState(true);
  const [detail, setDetail] = useState<OrderDetail | null>(null);
  const [notice, setNotice] = useState<{ type: 'success' | 'warning' | 'error' | 'info'; message: string } | null>(null);
  const [feedback, setFeedback] = useState<ActionFeedbackState | null>(null);

  const [payMethod, setPayMethod] = useState<'CASH' | 'QRIS' | 'DEBIT_CARD' | 'CREDIT_CARD'>('CASH');
  const [tendered, setTendered] = useState('');
  const [pendingEpay, setPendingEpay] = useState<any | null>(null);
  const [epayCountdown, setEpayCountdown] = useState<number | null>(null);
  const [payBusy, setPayBusy] = useState(false);
  const [discountVal, setDiscountVal] = useState('');
  const [discountReason, setDiscountReason] = useState('');
  const [cancelReason, setCancelReason] = useState('');
  const [itemCancelReason, setItemCancelReason] = useState('');
  const [products, setProducts] = useState<Product[]>([]);
  const [addProdId, setAddProdId] = useState('');
  const [addQty, setAddQty] = useState('1');
  const [addNotes, setAddNotes] = useState('');
  const [members, setMembers] = useState<any[]>([]);
  const [redeemMemberId, setRedeemMemberId] = useState('');
  const [redeemPts, setRedeemPts] = useState('');
  const [receipt, setReceipt] = useState<ReceiptRecord | null>(null);

  const load = useCallback(async () => {
    try {
      const q = filterStatus ? `?status=${filterStatus}` : '';
      const rows = await apiFetch<OrderSummary[]>(`/orders${q}`);
      setOrders(rows);
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setLoading(false);
    }
  }, [filterStatus]);

  useEffect(() => {
    load();
  }, [load, refreshSignal]);

  const openDetail = async (id: string) => {
    try {
      const d = await apiFetch<OrderDetail>(`/orders/${id}`);
      setDetail(d);
      setTendered(Math.ceil(parseFloat(d.total_amount)).toString());
      setPendingEpay(null);
      setDiscountVal('');
      setDiscountReason('');
      setCancelReason('');
      setItemCancelReason('');
      setAddQty('1');
      setAddNotes('');
      setRedeemPts('');
      setRedeemMemberId(d.member_id || '');
      if (hasPermission('order.create') && hasPermission('catalog.view') && products.length === 0) {
        apiFetch<Product[]>('/products')
          .then((list) => {
            const avail = list.filter((p) => p.is_available);
            setProducts(avail);
            if (avail[0]) setAddProdId((prev) => prev || avail[0].id);
          })
          .catch(() => {});
      }
      if (hasPermission('customer.manage') && hasPermission('customer.view') && members.length === 0) {
        apiFetch<any[]>('/members')
          .then((mList) => {
            setMembers(mList);
            if (!d.member_id && mList[0]) setRedeemMemberId((prev) => prev || mList[0].id);
          })
          .catch(() => {});
      }
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handlePayCash = async () => {
    if (!detail) return;
    try {
      const res = await apiFetch('/payments/cash', {
        method: 'POST',
        idempotencyKey: newIdempotencyKey('pay'),
        body: JSON.stringify({ order_id: detail.id, tendered_amount: tendered }),
      });
      const rec = await apiFetch<ReceiptRecord>(`/receipts/${res.receipt_id}`);
      setReceipt(rec);
      setNotice({ type: 'success', message: `Order ${detail.order_number} lunas! Struk ${res.receipt_number}` });
      setDetail(null);
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleInitiateEpay = async () => {
    if (!detail) return;
    setPayBusy(true);
    try {
      const res = await apiFetch('/payments/initiate', {
        method: 'POST',
        idempotencyKey: newIdempotencyKey('epay'),
        body: JSON.stringify({ order_id: detail.id, method: payMethod }),
      });
      setPendingEpay(res);
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setPayBusy(false);
    }
  };

  useEffect(() => {
    if (!pendingEpay?.expires_at || pendingEpay?.status !== 'PENDING') {
      setEpayCountdown(null);
      return;
    }
    const updateTick = () => {
      const diff = Math.max(0, Math.floor((new Date(pendingEpay.expires_at).getTime() - Date.now()) / 1000));
      setEpayCountdown(diff);
    };
    updateTick();
    const timer = window.setInterval(updateTick, 1000);
    return () => window.clearInterval(timer);
  }, [pendingEpay?.expires_at, pendingEpay?.status]);

  const handleCheckEpayStatus = async () => {
    if (!pendingEpay || !detail) return;
    setPayBusy(true);
    try {
      const res = await apiFetch(`/payments/${pendingEpay.payment_id}/check`, { method: 'POST' });
      if (res.status === 'SUCCEEDED' && res.receipt_id) {
        const rec = await apiFetch<ReceiptRecord>(`/receipts/${res.receipt_id}`);
        setReceipt(rec);
        setNotice({ type: 'success', message: `Pembayaran QRIS terverifikasi: ${res.receipt_number}` });
        setFeedback({
          type: 'success',
          title: 'QRIS Terverifikasi!',
          subtitle: `Struk ${res.receipt_number}`,
        });
        setDetail(null);
        setPendingEpay(null);
        load();
      } else {
        setPendingEpay((prev: any) => ({ ...prev, ...res }));
        if (res.status === 'EXPIRED' || res.status === 'FAILED' || res.status === 'CANCELLED') {
          setNotice({ type: 'warning', message: `Status pembayaran: ${res.status}. Silakan buat tagihan baru jika diperlukan.` });
        }
      }
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setPayBusy(false);
    }
  };

  const handleExpireEpay = async () => {
    if (!pendingEpay) return;
    setPayBusy(true);
    try {
      await apiFetch(`/payments/${pendingEpay.payment_id}/expire`, { method: 'POST' });
      setNotice({ type: 'info', message: 'Tagihan QRIS dibatalkan / kedaluwarsa.' });
      setFeedback({
        type: 'cancel',
        title: 'QRIS Dibatalkan',
        subtitle: 'Tagihan QRIS dibatalkan / kedaluwarsa',
      });
      setPendingEpay(null);
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setPayBusy(false);
    }
  };

  const handleSimulate = async (outcome: 'SUCCEEDED' | 'FAILED') => {
    if (!pendingEpay || !detail) return;
    setPayBusy(true);
    try {
      const res = await apiFetch(`/payments/${pendingEpay.payment_id}/sandbox-simulate`, {
        method: 'POST',
        body: JSON.stringify({ outcome }),
      });
      if (outcome === 'SUCCEEDED') {
        const rec = await apiFetch<ReceiptRecord>(`/receipts/${res.receipt_id}`);
        setReceipt(rec);
        setNotice({ type: 'success', message: `Pembayaran sandbox terverifikasi: ${res.receipt_number}` });
        setFeedback({
          type: 'success',
          title: 'Pembayaran Berhasil!',
          subtitle: `Struk ${res.receipt_number} (SANDBOX)`,
        });
        setDetail(null);
        setPendingEpay(null);
        load();
      } else {
        setNotice({ type: 'warning', message: 'Simulasi gagal — order tetap UNPAID.' });
        setFeedback({
          type: 'cancel',
          title: 'Pembayaran Gagal',
          subtitle: 'Order tetap UNPAID',
        });
        setPendingEpay(null);
        openDetail(detail.id);
      }
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setPayBusy(false);
    }
  };

  const handleApplyDiscount = async () => {
    if (!detail) return;
    try {
      await apiFetch(`/orders/${detail.id}/discount`, {
        method: 'PATCH',
        body: JSON.stringify({ discount_amount: discountVal, reason: discountReason }),
      });
      setNotice({ type: 'success', message: 'Diskon diterapkan & dicatat audit.' });
      openDetail(detail.id);
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleCancelOrder = async () => {
    if (!detail) return;
    try {
      await apiFetch(`/orders/${detail.id}/cancel`, {
        method: 'POST',
        body: JSON.stringify({ reason: cancelReason }),
      });
      setNotice({ type: 'warning', message: `Order ${detail.order_number} dibatalkan.` });
      setFeedback({
        type: 'cancel',
        title: 'Pesanan Dibatalkan',
        subtitle: `Order ${detail.order_number}`,
      });
      setDetail(null);
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleServe = async () => {
    if (!detail) return;
    try {
      await apiFetch(`/orders/${detail.id}/serve`, { method: 'POST' });
      setNotice({ type: 'success', message: 'Order ditandai sudah disajikan.' });
      openDetail(detail.id);
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleAddOrderItem = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!detail || !addProdId) return;
    try {
      await apiFetch(`/orders/${detail.id}/items`, {
        method: 'POST',
        body: JSON.stringify({
          product_id: addProdId,
          quantity: parseInt(addQty, 10) || 1,
          notes: addNotes.trim() || null,
        }),
      });
      setAddQty('1');
      setAddNotes('');
      setNotice({ type: 'success', message: 'Item ditambahkan (status PENDING). Klik Kirim Item Baru untuk meneruskan ke dapur/bar.' });
      openDetail(detail.id);
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleSubmitPendingItems = async () => {
    if (!detail) return;
    try {
      await apiFetch(`/orders/${detail.id}/submit`, { method: 'POST' });
      setNotice({ type: 'success', message: 'Item baru dikirim ke dapur/bar.' });
      openDetail(detail.id);
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleCancelItem = async (itemId: string) => {
    if (!detail) return;
    const reason = itemCancelReason.trim();
    if (!reason) {
      setNotice({ type: 'error', message: 'Isi alasan pembatalan item terlebih dahulu.' });
      return;
    }
    try {
      await apiFetch(`/orders/${detail.id}/items/${itemId}/cancel`, {
        method: 'POST',
        body: JSON.stringify({ reason }),
      });
      setItemCancelReason('');
      setNotice({ type: 'warning', message: 'Item order dibatalkan.' });
      openDetail(detail.id);
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleRedeemPoints = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!detail) return;
    const mid = redeemMemberId || detail.member_id || '';
    const pts = parseInt(redeemPts, 10) || 0;
    if (!mid || pts <= 0) {
      setNotice({ type: 'error', message: 'Pilih member dan masukkan jumlah poin lebih dari 0.' });
      return;
    }
    try {
      const res = await apiFetch<{ loyalty_discount: string }>(`/orders/${detail.id}/redeem-points`, {
        method: 'POST',
        body: JSON.stringify({ member_id: mid, points: pts }),
      });
      setRedeemPts('');
      setNotice({
        type: 'success',
        message: `${pts} poin ditukar menjadi diskon Rp ${parseFloat(res.loyalty_discount).toLocaleString('id-ID')}.`,
      });
      openDetail(detail.id);
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  if (loading) return <Spinner />;

  return (
    <div className="space-y-4">
      <ActionFeedbackOverlay feedback={feedback} onClose={() => setFeedback(null)} />
      {notice && <NotificationBanner type={notice.type} message={notice.message} onClose={() => setNotice(null)} />}
      <PageToolbar
        description="Status persiapan (KDS/BDS) dan status pembayaran dikelola secara independen."
        actions={
          <>
            <Select value={filterStatus} onChange={(e) => setFilterStatus(e.target.value)} className="w-44">
              <option value="">Semua Status</option>
              {['DRAFT', 'SUBMITTED', 'IN_PREPARATION', 'READY', 'SERVED', 'COMPLETED', 'CANCELLED'].map((s) => (
                <option key={s} value={s}>{s}</option>
              ))}
            </Select>
            <Button variant="secondary" size="sm" onClick={load}>
              <RefreshCw className="w-4 h-4" /> Refresh
            </Button>
          </>
        }
      />

      <Card className="overflow-x-auto">
        <table className="w-full text-sm">
          <thead className="bg-stone-50 text-xs text-stone-500 uppercase border-b border-stone-200">
            <tr>
              <th className="px-4 py-3 text-left">Order</th>
              <th className="px-4 py-3 text-left">Tipe / Meja</th>
              <th className="px-4 py-3 text-left">Status Order</th>
              <th className="px-4 py-3 text-left">Pembayaran</th>
              <th className="px-4 py-3 text-right">Total</th>
              <th className="px-4 py-3 text-left">Waktu</th>
              <th className="px-4 py-3 text-right">Aksi</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-stone-100">
            {orders.map((o) => (
              <tr key={o.id} className="hover:bg-stone-50">
                <td className="px-4 py-3 font-semibold text-stone-900">
                  {o.order_number}
                  <div className="text-[11px] font-normal text-stone-500">{o.item_count} item · {o.waiter_name}</div>
                </td>
                <td className="px-4 py-3 text-stone-700">
                  {o.order_type} {o.table_code && <Badge tone="neutral">{o.table_code}</Badge>}
                  {o.order_channel && <Badge tone="blue" className="ml-1">{o.order_channel}</Badge>}
                  {o.external_order_ref && (
                    <div className="text-[11px] text-stone-500">Ref: {o.external_order_ref}</div>
                  )}
                </td>
                <td className="px-4 py-3"><Badge tone={statusTone(o.status)} dot>{o.status}</Badge></td>
                <td className="px-4 py-3"><Badge tone={statusTone(o.payment_status)} dot>{o.payment_status}</Badge></td>
                <td className="px-4 py-3 text-right font-semibold"><CurrencyText value={o.total_amount} /></td>
                <td className="px-4 py-3 text-xs text-stone-500">{formatDateTime(o.created_at)}</td>
                <td className="px-4 py-3 text-right">
                  <Button size="sm" variant="secondary" onClick={() => openDetail(o.id)}>
                    <Eye className="w-3.5 h-3.5" /> Detail
                  </Button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </Card>

      {detail && (
        <div className="fixed inset-0 z-50 bg-black/50 flex items-center justify-center p-4">
          <div className="bg-white rounded-xl max-w-2xl w-full max-h-[90vh] overflow-y-auto p-5 shadow-2xl space-y-4">
            <div className="flex items-start justify-between gap-2 border-b border-stone-200 pb-3">
              <div>
                <h3 className="text-lg font-bold text-stone-900">{detail.order_number}</h3>
                <p className="text-xs text-stone-500">
                  {detail.order_type} {detail.table_code ? `· Meja ${detail.table_code}` : ''} · {detail.waiter_name}
                </p>
              </div>
              <div className="flex gap-1.5">
                <Badge tone={statusTone(detail.status)}>{detail.status}</Badge>
                <Badge tone={statusTone(detail.payment_status)}>{detail.payment_status}</Badge>
              </div>
            </div>

            <div className="divide-y divide-stone-100 border border-stone-200 rounded-lg">
              {detail.items.map((it) => (
                <div key={it.id} className="p-3 flex items-start justify-between gap-2 text-sm">
                  <div>
                    <div className="flex flex-wrap items-center gap-2">
                      <span className="font-semibold">{it.quantity}× {it.product_name}</span>
                      <Badge tone={it.station_code === 'BAR' ? 'amber' : 'blue'}>{it.station_code}</Badge>
                      <Badge tone={statusTone(it.status)}>{it.status}</Badge>
                    </div>
                    {it.modifiers.length > 0 && (
                      <p className="text-xs text-stone-500">{it.modifiers.map((m) => m.option).join(', ')}</p>
                    )}
                    {it.notes && <p className="text-xs italic text-amber-700">{it.notes}</p>}
                  </div>
                  <div className="flex items-center gap-2">
                    <CurrencyText value={it.line_total} className="font-semibold" />
                    {hasPermission('order.cancel') &&
                      it.status !== 'CANCELLED' &&
                      detail.status !== 'CANCELLED' &&
                      detail.payment_status !== 'PAID' && (
                        <Button
                          size="sm"
                          variant="ghost"
                          title="Batalkan item ini (isi alasan di bawah)"
                          onClick={() => handleCancelItem(it.id)}
                        >
                          <XCircle className="w-4 h-4 text-red-500" />
                        </Button>
                      )}
                  </div>
                </div>
              ))}
            </div>

            {detail.payment_status !== 'PAID' &&
              detail.status !== 'CANCELLED' &&
              detail.status !== 'COMPLETED' &&
              hasPermission('order.cancel') && (
                <TextInput
                  placeholder="Alasan batal item satuan (isi sebelum klik ikon × pada item)"
                  value={itemCancelReason}
                  onChange={(e) => setItemCancelReason(e.target.value)}
                />
              )}

            {detail.items.some((it) => it.status === 'PENDING') &&
              detail.status !== 'CANCELLED' &&
              hasPermission('order.create') && (
                <Button size="sm" variant="primary" onClick={handleSubmitPendingItems}>
                  <Send className="w-4 h-4" /> Kirim Item Baru ke Dapur/Bar
                </Button>
              )}

            {detail.payment_status !== 'PAID' &&
              detail.status !== 'CANCELLED' &&
              detail.status !== 'COMPLETED' &&
              hasPermission('order.create') &&
              products.length > 0 && (
                <Card className="p-3 bg-stone-50">
                  <p className="text-xs font-bold text-stone-700 mb-2">Tambah Item ke Order</p>
                  <form onSubmit={handleAddOrderItem} className="grid grid-cols-1 sm:grid-cols-12 gap-2 items-end">
                    <div className="sm:col-span-5">
                      <Select value={addProdId} onChange={(e) => setAddProdId(e.target.value)}>
                        {products.map((p) => (
                          <option key={p.id} value={p.id}>
                            {p.name} (Rp {parseFloat(p.price).toLocaleString('id-ID')})
                          </option>
                        ))}
                      </Select>
                    </div>
                    <div className="sm:col-span-2">
                      <NumberInput min="1" max="999" value={addQty} onChange={(e) => setAddQty(e.target.value)} required />
                    </div>
                    <div className="sm:col-span-3">
                      <TextInput placeholder="Catatan" value={addNotes} onChange={(e) => setAddNotes(e.target.value)} />
                    </div>
                    <Button type="submit" size="sm" className="sm:col-span-2">
                      <Plus className="w-4 h-4" /> Add
                    </Button>
                  </form>
                </Card>
              )}

            <PriceBreakdown
              subtotal={parseFloat(detail.subtotal)}
              discount={parseFloat(detail.discount_amount)}
              loyaltyDiscount={parseFloat(detail.loyalty_discount_amount)}
              serviceCharge={parseFloat(detail.service_charge_amount)}
              tax={parseFloat(detail.tax_amount)}
              total={parseFloat(detail.total_amount)}
            />

            {detail.status === 'READY' && (
              <Button size="sm" variant="primary" onClick={handleServe}>
                <CheckCircle className="w-4 h-4" /> Tandai Sudah Disajikan
              </Button>
            )}

            {/* Payment Section */}
            {detail.payment_status !== 'PAID' && detail.status !== 'CANCELLED' && hasPermission('payment.create') && (
              <Card className="p-4 bg-stone-50 space-y-3">
                <h4 className="text-sm font-bold text-stone-900">Proses Pembayaran</h4>
                {!pendingEpay ? (
                  <>
                    <div className="flex flex-wrap gap-2">
                      {(['CASH', 'QRIS', 'DEBIT_CARD', 'CREDIT_CARD'] as const).map((m) => (
                        <Button
                          key={m}
                          size="sm"
                          variant={payMethod === m ? 'primary' : 'secondary'}
                          onClick={() => setPayMethod(m)}
                        >
                          {m === 'CASH' ? <Banknote className="w-4 h-4" /> : <QrCode className="w-4 h-4" />}
                          {m.replace('_', ' ')}
                        </Button>
                      ))}
                    </div>
                    {payMethod === 'CASH' ? (
                      <div className="flex flex-col sm:flex-row gap-2 items-end">
                        <div className="flex-1">
                          <FormField label="Tunai Diterima (IDR)">
                            <NumberInput value={tendered} onChange={(e) => setTendered(e.target.value)} />
                          </FormField>
                        </div>
                        <Button variant="success" onClick={handlePayCash}>Bayar Tunai</Button>
                      </div>
                    ) : (
                      <Button loading={payBusy} onClick={handleInitiateEpay}>Buat Tagihan {payMethod}</Button>
                    )}
                  </>
                ) : (
                  <div className="space-y-3">
                    <div className="bg-white border border-stone-200 rounded-lg p-3 text-xs space-y-2">
                      <div className="flex items-center justify-between">
                        <Badge tone={pendingEpay.status === 'EXPIRED' || pendingEpay.status === 'FAILED' ? 'red' : 'amber'}>
                          {(pendingEpay.provider || 'SANDBOX').toUpperCase()} · {pendingEpay.status}
                        </Badge>
                        {epayCountdown !== null && pendingEpay.status === 'PENDING' && (
                          <span className="font-mono font-semibold text-stone-700">
                            {String(Math.floor(epayCountdown / 60)).padStart(2, '0')}:
                            {String(epayCountdown % 60).padStart(2, '0')}
                          </span>
                        )}
                      </div>
                      <p className="font-mono text-stone-600">Ref: {pendingEpay.provider_order_id || pendingEpay.provider_ref}</p>
                      {(pendingEpay.qr_string || pendingEpay.qr_code_url) && pendingEpay.status === 'PENDING' && (
                        <div className="flex flex-col items-center py-2">
                          {pendingEpay.qr_string ? (
                            <div className="p-2 bg-white rounded-lg border border-stone-200 shadow-sm">
                              <QRCodeSVG value={pendingEpay.qr_string} size={180} />
                            </div>
                          ) : (
                            <img
                              src={pendingEpay.qr_code_url}
                              alt="QRIS Dynamic"
                              className="w-44 h-44 rounded-lg border border-stone-200 bg-white p-1"
                            />
                          )}
                        </div>
                      )}
                      {pendingEpay.notice && <p className="text-stone-600">{pendingEpay.notice}</p>}
                    </div>

                    <div className="flex gap-2">
                      <Button variant="secondary" size="sm" className="flex-1" loading={payBusy} onClick={handleCheckEpayStatus}>
                        <RefreshCw className="w-4 h-4" /> Cek Status
                      </Button>
                      {pendingEpay.status === 'PENDING' ? (
                        <Button variant="danger" size="sm" className="flex-1" loading={payBusy} onClick={handleExpireEpay}>
                          <XCircle className="w-4 h-4" /> Batalkan QR
                        </Button>
                      ) : (
                        <Button variant="primary" size="sm" className="flex-1" onClick={() => setPendingEpay(null)}>
                          Buat Ulang
                        </Button>
                      )}
                    </div>

                    {pendingEpay.provider !== 'midtrans' && pendingEpay.status === 'PENDING' && (
                      <div className="flex gap-2 pt-1 border-t border-stone-200">
                        <Button variant="danger" size="sm" className="flex-1" loading={payBusy} onClick={() => handleSimulate('FAILED')}>
                          Simulasi Gagal
                        </Button>
                        <Button variant="success" size="sm" className="flex-1" loading={payBusy} onClick={() => handleSimulate('SUCCEEDED')}>
                          Simulasi Webhook Sukses
                        </Button>
                      </div>
                    )}
                  </div>
                )}
              </Card>
            )}

            {/* Discount, Redeem Points & Cancel */}
            {detail.payment_status !== 'PAID' && detail.status !== 'CANCELLED' && (
              <div className="space-y-3 pt-2 border-t border-stone-200">
                {hasPermission('customer.manage') && (members.length > 0 || detail.member_id) && (
                  <form onSubmit={handleRedeemPoints} className="p-3 rounded-lg bg-amber-50 border border-amber-200 space-y-2">
                    <p className="text-xs font-bold text-amber-900 flex items-center gap-1.5">
                      <Award className="w-3.5 h-3.5" /> Tukar Poin Member (Redeem)
                    </p>
                    <div className="grid grid-cols-1 sm:grid-cols-3 gap-2">
                      <Select value={redeemMemberId} onChange={(e) => setRedeemMemberId(e.target.value)} required>
                        <option value="">— Pilih member —</option>
                        {members.map((m) => (
                          <option key={m.id} value={m.id}>
                            {m.display_name} ({m.points_balance} pts)
                          </option>
                        ))}
                      </Select>
                      <NumberInput min="1" placeholder="Jumlah poin" value={redeemPts} onChange={(e) => setRedeemPts(e.target.value)} required />
                      <Button type="submit" size="sm" variant="primary">Tukar Poin</Button>
                    </div>
                  </form>
                )}

                <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                  {hasPermission('order.discount') && (
                    <div className="space-y-2">
                      <p className="text-xs font-bold text-stone-700">Diskon Order</p>
                      <NumberInput placeholder="Nominal diskon (IDR)" value={discountVal} onChange={(e) => setDiscountVal(e.target.value)} />
                      <TextInput placeholder="Alasan diskon" value={discountReason} onChange={(e) => setDiscountReason(e.target.value)} />
                      <Button size="sm" variant="secondary" onClick={handleApplyDiscount}>Terapkan Diskon</Button>
                    </div>
                  )}
                  {hasPermission('order.cancel') && (
                    <div className="space-y-2">
                      <p className="text-xs font-bold text-red-700">Batalkan Order</p>
                      <TextInput placeholder="Alasan pembatalan (wajib)" value={cancelReason} onChange={(e) => setCancelReason(e.target.value)} />
                      <Button size="sm" variant="danger" onClick={handleCancelOrder}>
                        <XCircle className="w-4 h-4" /> Batalkan Order
                      </Button>
                    </div>
                  )}
                </div>
              </div>
            )}

            <div className="flex justify-end gap-2 pt-2 border-t border-stone-200">
              {detail.receipt_id && (
                <Button
                  size="sm"
                  variant="secondary"
                  onClick={async () => {
                    try {
                      const r = await apiFetch<ReceiptRecord>(`/receipts/${detail.receipt_id}`);
                      setReceipt(r);
                    } catch (e: any) {
                      setNotice({ type: 'error', message: e.message || 'Gagal memuat struk.' });
                    }
                  }}
                >
                  Lihat Struk
                </Button>
              )}
              <Button size="sm" variant="ghost" onClick={() => setDetail(null)}>Tutup</Button>
            </div>
          </div>
        </div>
      )}

      <ReceiptPreviewModal receipt={receipt} onClose={() => setReceipt(null)} />
    </div>
  );
};
