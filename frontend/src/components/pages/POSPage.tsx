import React, { useEffect, useState, useCallback, useMemo, useRef } from 'react';
import { Send, CreditCard, Trash2, CheckCircle2, Banknote, QrCode, RefreshCw, XCircle } from 'lucide-react';
import { QRCodeSVG } from 'qrcode.react';
import {
  Badge,
  Button,
  Card,
  CurrencyText,
  NumberInput,
  Select,
  Spinner,
  TextInput,
} from '../atoms';
import {
  FormField,
  NotificationBanner,
  OrderLineItem,
  PriceBreakdown,
  ProductTile,
  SearchField,
} from '../molecules';
import { ReceiptPreviewModal } from '../organisms';
import { ActionFeedbackOverlay, type ActionFeedbackState } from '../molecules/ActionFeedbackOverlay';
import { apiFetch } from '../../lib/api';
import { newIdempotencyKey } from '../../lib/format';
import { useAuth } from '../../hooks/useAuth';
import type {
  CartItem,
  Category,
  CustomerRecord,
  DiningTable,
  ModifierOption,
  OutletSettings,
  Product,
  ReceiptRecord,
} from '../../types';

export const POSPage: React.FC<{ refreshSignal?: number }> = ({ refreshSignal = 0 }) => {
  const { hasPermission } = useAuth();
  const [products, setProducts] = useState<Product[]>([]);
  const [categories, setCategories] = useState<Category[]>([]);
  const [tables, setTables] = useState<DiningTable[]>([]);
  const [customers, setCustomers] = useState<CustomerRecord[]>([]);
  const [settings, setSettings] = useState<OutletSettings | null>(null);
  const [loading, setLoading] = useState(true);

  const [selectedCat, setSelectedCat] = useState<string>('ALL');
  const [search, setSearch] = useState('');
  const [orderType, setOrderType] = useState<'DINE_IN' | 'TAKEAWAY' | 'ONLINE'>('DINE_IN');
  const [orderChannel, setOrderChannel] = useState<string>('ONLINE_WEB');
  const [externalOrderRef, setExternalOrderRef] = useState<string>('');
  const [tableId, setTableId] = useState<string>('');
  const [customerId, setCustomerId] = useState<string>('');
  const [cart, setCart] = useState<CartItem[]>([]);
  const [orderNotes, setOrderNotes] = useState('');

  // Modifier picker modal
  const [modProduct, setModProduct] = useState<Product | null>(null);
  const [pickedMods, setPickedMods] = useState<ModifierOption[]>([]);
  const [itemNote, setItemNote] = useState('');

  // Active order & Checkout state
  const [activeOrder, setActiveOrder] = useState<{ id: string; order_number: string; total_amount: string } | null>(null);
  const [payMethod, setPayMethod] = useState<'CASH' | 'QRIS' | 'DEBIT_CARD' | 'CREDIT_CARD'>('CASH');
  const [tendered, setTendered] = useState<string>('');
  // Reuse idempotency key across retries of the exact same cart/order until success or payload change
  const orderIdemRef = useRef<{ sig: string; key: string } | null>(null);
  const payIdemRef = useRef<{ sig: string; key: string } | null>(null);
  const [pendingEpay, setPendingEpay] = useState<any | null>(null);
  const [epayCountdown, setEpayCountdown] = useState<number | null>(null);
  const [receipt, setReceipt] = useState<ReceiptRecord | null>(null);

  const [submitting, setSubmitting] = useState(false);
  const [notice, setNotice] = useState<{ type: 'success' | 'warning' | 'error' | 'info'; message: string } | null>(null);
  const [feedback, setFeedback] = useState<ActionFeedbackState | null>(null);

  const loadData = useCallback(async () => {
    try {
      const [prods, cats, tbls, stg] = await Promise.all([
        apiFetch<Product[]>('/products'),
        apiFetch<Category[]>('/categories'),
        apiFetch<DiningTable[]>('/tables'),
        apiFetch<OutletSettings>('/settings'),
      ]);
      setProducts(prods);
      setCategories(cats);
      setTables(tbls);
      setSettings(stg);
      if (hasPermission('customer.view')) {
        const custs = await apiFetch<CustomerRecord[]>('/customers');
        setCustomers(custs);
      }
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setLoading(false);
    }
  }, [hasPermission]);

  useEffect(() => {
    loadData();
  }, [loadData, refreshSignal]);

  const filteredProducts = useMemo(() => {
    return products.filter((p) => {
      if (selectedCat !== 'ALL' && p.category_id !== selectedCat) return false;
      if (search.trim()) {
        const q = search.toLowerCase();
        return p.name.toLowerCase().includes(q) || p.sku.toLowerCase().includes(q);
      }
      return true;
    });
  }, [products, selectedCat, search]);

  const availableTables = useMemo(
    () => tables.filter((t) => !t.active_order_id && t.status !== 'OUT_OF_SERVICE'),
    [tables]
  );

  // Preview calculation only — backend remains authoritative!
  const preview = useMemo(() => {
    const subtotal = cart.reduce((sum, it) => {
      const modSum = it.selectedModifiers.reduce((m, o) => m + parseFloat(o.price_delta), 0);
      return sum + (parseFloat(it.product.price) + modSum) * it.quantity;
    }, 0);
    const svcRate = settings?.service_charge_enabled ? parseFloat(settings.service_charge_rate) : 0;
    const taxRate = settings?.tax_enabled ? parseFloat(settings.tax_rate) : 0;
    const svc = Math.round(subtotal * svcRate);
    const tax = Math.round((subtotal + svc) * taxRate);
    return { subtotal, svc, tax, total: subtotal + svc + tax };
  }, [cart, settings]);

  const handleProductClick = (p: Product) => {
    if (p.modifier_groups && p.modifier_groups.length > 0) {
      setModProduct(p);
      setPickedMods([]);
      setItemNote('');
    } else {
      addToCart(p, [], '');
    }
  };

  const addToCart = (product: Product, selectedModifiers: ModifierOption[], notes: string) => {
    const modKey = selectedModifiers.map((m) => m.id).sort().join(',');
    setCart((prev) => {
      const idx = prev.findIndex(
        (it) =>
          it.product.id === product.id &&
          it.notes === notes &&
          it.selectedModifiers.map((m) => m.id).sort().join(',') === modKey
      );
      if (idx >= 0) {
        const copy = [...prev];
        copy[idx] = { ...copy[idx], quantity: copy[idx].quantity + 1 };
        return copy;
      }
      return [
        ...prev,
        {
          localId: `${product.id}-${Date.now()}-${Math.random()}`,
          product,
          quantity: 1,
          selectedModifiers,
          notes,
        },
      ];
    });
  };

  const toggleModOption = (opt: ModifierOption, maxSelect: number, groupOpts: ModifierOption[]) => {
    setPickedMods((prev) => {
      const exists = prev.some((m) => m.id === opt.id);
      if (exists) return prev.filter((m) => m.id !== opt.id);
      if (maxSelect === 1) {
        const groupIds = new Set(groupOpts.map((g) => g.id));
        return [...prev.filter((m) => !groupIds.has(m.id)), opt];
      }
      return [...prev, opt];
    });
  };

  const handleSubmitOrder = async (andPay: boolean) => {
    if (cart.length === 0) {
      setNotice({ type: 'warning', message: 'Keranjang masih kosong.' });
      return;
    }
    if (orderType === 'DINE_IN' && !tableId) {
      setNotice({ type: 'warning', message: 'Pilih meja terlebih dahulu untuk order Dine-In.' });
      return;
    }
    setSubmitting(true);
    setNotice(null);
    try {
      const selectedCust = customers.find((c) => c.id === customerId);
      const orderBody = {
        order_type: orderType,
        order_channel: orderType === 'ONLINE' ? orderChannel : null,
        external_order_ref: orderType === 'ONLINE' && externalOrderRef.trim() ? externalOrderRef.trim() : null,
        table_id: orderType === 'DINE_IN' ? tableId : null,
        customer_id: customerId || null,
        member_id: selectedCust?.member_id || null,
        notes: orderNotes || null,
        submit_immediately: true,
        items: cart.map((c) => ({
          product_id: c.product.id,
          quantity: c.quantity,
          modifier_option_ids: c.selectedModifiers.map((m) => m.id),
          notes: c.notes || null,
        })),
      };
      const orderSig = JSON.stringify(orderBody);
      if (!orderIdemRef.current || orderIdemRef.current.sig !== orderSig) {
        orderIdemRef.current = { sig: orderSig, key: newIdempotencyKey('ord') };
      }
      const res = await apiFetch('/orders', {
        method: 'POST',
        idempotencyKey: orderIdemRef.current.key,
        body: orderSig,
      });
      orderIdemRef.current = null;
      const warnText = res.inventory_warnings?.length
        ? ` | Peringatan: ${res.inventory_warnings.join('; ')}`
        : '';
      const ticketsText = res.tickets?.map((t: any) => `${t.station}: ${t.ticket_number}`).join(', ') || '';

      setNotice({
        type: res.inventory_warnings?.length ? 'warning' : 'success',
        message: `Order ${res.order_number} dikirim ke POS Hub (${ticketsText})${warnText}`,
      });
      setFeedback({
        type: 'success',
        title: 'Pesanan Berhasil!',
        subtitle: `Order ${res.order_number} dikirim ke dapur/bar`,
      });

      setCart([]);
      setOrderNotes('');
      setTableId('');
      setExternalOrderRef('');
      loadData();

      if (andPay && hasPermission('payment.create')) {
        setActiveOrder({ id: res.id, order_number: res.order_number, total_amount: res.total_amount });
        setTendered(Math.ceil(parseFloat(res.total_amount)).toString());
        setPendingEpay(null);
      }
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setSubmitting(false);
    }
  };

  const handlePayCash = async () => {
    if (!activeOrder) return;
    setSubmitting(true);
    try {
      const paySig = `CASH:${activeOrder.id}:${tendered}`;
      if (!payIdemRef.current || payIdemRef.current.sig !== paySig) {
        payIdemRef.current = { sig: paySig, key: newIdempotencyKey('pay') };
      }
      const res = await apiFetch('/payments/cash', {
        method: 'POST',
        idempotencyKey: payIdemRef.current.key,
        body: JSON.stringify({
          order_id: activeOrder.id,
          tendered_amount: tendered,
        }),
      });
      payIdemRef.current = null;
      const rec = await apiFetch<ReceiptRecord>(`/receipts/${res.receipt_id}`);
      setReceipt(rec);
      const warn = res.inventory_warnings?.length ? ` · ${res.inventory_warnings.join('; ')}` : '';
      const pts = res.points_earned > 0 ? ` · +${res.points_earned} poin loyalty` : '';
      setNotice({
        type: res.inventory_warnings?.length ? 'warning' : 'success',
        message: `Pembayaran tunai berhasil! Kembalian Rp ${parseFloat(res.change_amount).toLocaleString('id-ID')}${pts}${warn}`,
      });
      setFeedback({
        type: 'success',
        title: 'Pembayaran Berhasil!',
        subtitle: `Tunai lunas · Kembalian Rp ${parseFloat(res.change_amount).toLocaleString('id-ID')}`,
      });
      setActiveOrder(null);
      loadData();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setSubmitting(false);
    }
  };

  const handleInitiateEpay = async () => {
    if (!activeOrder) return;
    setSubmitting(true);
    try {
      const res = await apiFetch('/payments/initiate', {
        method: 'POST',
        idempotencyKey: newIdempotencyKey('epay'),
        body: JSON.stringify({ order_id: activeOrder.id, method: payMethod }),
      });
      setPendingEpay(res);
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setSubmitting(false);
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
    if (!pendingEpay) return;
    setSubmitting(true);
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
        setActiveOrder(null);
        setPendingEpay(null);
        loadData();
      } else {
        setPendingEpay((prev: any) => ({ ...prev, ...res }));
        if (res.status === 'EXPIRED' || res.status === 'FAILED' || res.status === 'CANCELLED') {
          setNotice({ type: 'warning', message: `Status pembayaran: ${res.status}. Silakan buat tagihan baru jika diperlukan.` });
        }
      }
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setSubmitting(false);
    }
  };

  const handleExpireEpay = async () => {
    if (!pendingEpay) return;
    setSubmitting(true);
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
      setSubmitting(false);
    }
  };

  const handleSimulateWebhook = async (outcome: 'SUCCEEDED' | 'FAILED') => {
    if (!pendingEpay) return;
    setSubmitting(true);
    try {
      const res = await apiFetch(`/payments/${pendingEpay.payment_id}/sandbox-simulate`, {
        method: 'POST',
        body: JSON.stringify({ outcome }),
      });
      if (outcome === 'SUCCEEDED') {
        const rec = await apiFetch<ReceiptRecord>(`/receipts/${res.receipt_id}`);
        setReceipt(rec);
        setNotice({ type: 'success', message: `Webhook SANDBOX terverifikasi: ${res.receipt_number}` });
        setFeedback({
          type: 'success',
          title: 'Pembayaran Berhasil!',
          subtitle: `Struk ${res.receipt_number} (SANDBOX)`,
        });
        setActiveOrder(null);
        setPendingEpay(null);
        loadData();
      } else {
        setNotice({ type: 'warning', message: 'Simulasi pembayaran gagal. Order tetap UNPAID.' });
        setFeedback({
          type: 'cancel',
          title: 'Pembayaran Gagal',
          subtitle: 'Order tetap UNPAID',
        });
        setPendingEpay(null);
      }
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setSubmitting(false);
    }
  };

  if (loading) return <Spinner label="Memuat katalog POS..." />;

  return (
    <div className="space-y-4">
      <ActionFeedbackOverlay feedback={feedback} onClose={() => setFeedback(null)} />
      {notice && <NotificationBanner type={notice.type} message={notice.message} onClose={() => setNotice(null)} />}

      <div className="grid grid-cols-1 xl:grid-cols-12 gap-4 items-start">
        {/* Product Catalog */}
        <div className="xl:col-span-8 space-y-3">
          <Card className="p-3 space-y-3">
            <div className="flex flex-col sm:flex-row gap-2">
              <div className="flex-1">
                <SearchField value={search} onChange={setSearch} placeholder="Cari menu atau SKU..." />
              </div>
              <div className="flex gap-1.5 overflow-x-auto pb-1">
                <Button
                  size="sm"
                  variant={selectedCat === 'ALL' ? 'primary' : 'secondary'}
                  onClick={() => setSelectedCat('ALL')}
                >
                  Semua
                </Button>
                {categories.map((c) => (
                  <Button
                    key={c.id}
                    size="sm"
                    variant={selectedCat === c.id ? 'primary' : 'secondary'}
                    onClick={() => setSelectedCat(c.id)}
                    className="whitespace-nowrap"
                  >
                    {c.name}
                  </Button>
                ))}
              </div>
            </div>
          </Card>

          <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 gap-3">
            {filteredProducts.map((p) => (
              <ProductTile key={p.id} product={p} onSelect={handleProductClick} />
            ))}
          </div>
        </div>

        {/* Cart & Order Panel */}
        <div className="xl:col-span-4 space-y-3 xl:sticky xl:top-0">
          <Card className="p-4 space-y-3">
            <div className="flex items-center justify-between">
              <h2 className="text-sm font-bold text-stone-900">Keranjang Order</h2>
              {cart.length > 0 && (
                <button
                  type="button"
                  onClick={() => setCart([])}
                  className="text-xs text-red-600 hover:underline flex items-center gap-1"
                >
                  <Trash2 className="w-3.5 h-3.5" /> Kosongkan
                </button>
              )}
            </div>

            <div className="grid grid-cols-3 gap-2">
              <Button
                size="sm"
                variant={orderType === 'DINE_IN' ? 'primary' : 'secondary'}
                onClick={() => setOrderType('DINE_IN')}
              >
                Dine-In
              </Button>
              <Button
                size="sm"
                variant={orderType === 'TAKEAWAY' ? 'primary' : 'secondary'}
                onClick={() => setOrderType('TAKEAWAY')}
              >
                Takeaway
              </Button>
              <Button
                size="sm"
                variant={orderType === 'ONLINE' ? 'primary' : 'secondary'}
                onClick={() => setOrderType('ONLINE')}
              >
                Online
              </Button>
            </div>

            {orderType === 'ONLINE' && (
              <div className="grid grid-cols-1 gap-2 rounded-lg border border-amber-200 bg-amber-50/50 p-2.5 dark:border-amber-900/50 dark:bg-amber-950/20">
                <FormField label="Channel Online">
                  <Select value={orderChannel} onChange={(e) => setOrderChannel(e.target.value)}>
                    <option value="ONLINE_WEB">Web / App</option>
                    <option value="GOFOOD">GoFood</option>
                    <option value="GRABFOOD">GrabFood</option>
                    <option value="SHOPEEFOOD">ShopeeFood</option>
                    <option value="WHATSAPP">WhatsApp Order</option>
                    <option value="OTHER">Lainnya</option>
                  </Select>
                </FormField>
                <FormField label="No. Referensi (Opsional)">
                  <TextInput
                    placeholder="Contoh: GF-12345"
                    value={externalOrderRef}
                    onChange={(e) => setExternalOrderRef(e.target.value)}
                  />
                </FormField>
              </div>
            )}

            {orderType === 'DINE_IN' && (
              <FormField label="Pilih Meja">
                <Select value={tableId} onChange={(e) => setTableId(e.target.value)}>
                  <option value="">— Pilih meja tersedia —</option>
                  {availableTables.map((t) => (
                    <option key={t.id} value={t.id}>
                      {t.table_code} ({t.area_name}, {t.capacity} kursi)
                    </option>
                  ))}
                </Select>
              </FormField>
            )}

            {customers.length > 0 && (
              <FormField label="Pelanggan / Member (Opsional)">
                <Select value={customerId} onChange={(e) => setCustomerId(e.target.value)}>
                  <option value="">Walk-in (Anonim)</option>
                  {customers.map((c) => (
                    <option key={c.id} value={c.id}>
                      {c.display_name} {c.member_code ? `[${c.member_code} · ${c.points_balance} pts]` : ''}
                    </option>
                  ))}
                </Select>
              </FormField>
            )}

            <div className="max-h-64 overflow-y-auto divide-y divide-stone-100 border-y border-stone-200">
              {cart.length === 0 ? (
                <p className="text-xs text-stone-400 text-center py-8">
                  Klik menu di samping untuk menambahkan item.
                </p>
              ) : (
                cart.map((it) => (
                  <OrderLineItem
                    key={it.localId}
                    item={it}
                    onQtyChange={(q) =>
                      setCart((prev) => prev.map((x) => (x.localId === it.localId ? { ...x, quantity: q } : x)))
                    }
                    onRemove={() => setCart((prev) => prev.filter((x) => x.localId !== it.localId))}
                  />
                ))
              )}
            </div>

            <TextInput
              placeholder="Catatan order (opsional)..."
              value={orderNotes}
              onChange={(e) => setOrderNotes(e.target.value)}
            />

            <PriceBreakdown
              subtotal={preview.subtotal}
              serviceCharge={preview.svc}
              tax={preview.tax}
              total={preview.total}
              note="Pratinjau lokal — total final dihitung otoritatif oleh backend."
            />

            <div className="grid grid-cols-1 gap-2 pt-1">
              <Button
                loading={submitting}
                disabled={cart.length === 0}
                onClick={() => handleSubmitOrder(false)}
              >
                <Send className="w-4 h-4" /> Kirim ke Dapur &amp; Bar
              </Button>
              {hasPermission('payment.create') && (
                <Button
                  variant="success"
                  loading={submitting}
                  disabled={cart.length === 0}
                  onClick={() => handleSubmitOrder(true)}
                >
                  <CreditCard className="w-4 h-4" /> Kirim &amp; Bayar Sekarang
                </Button>
              )}
            </div>
          </Card>
        </div>
      </div>

      {/* Modifier Modal */}
      {modProduct && (
        <div className="fixed inset-0 z-50 bg-black/40 flex items-center justify-center p-4">
          <div className="bg-white rounded-xl max-w-md w-full p-5 shadow-xl space-y-4">
            <div>
              <h3 className="text-base font-bold text-stone-900">{modProduct.name}</h3>
              <CurrencyText value={modProduct.price} className="text-sm font-semibold text-amber-700" />
            </div>
            <div className="space-y-3 max-h-72 overflow-y-auto">
              {modProduct.modifier_groups.map((grp) => (
                <div key={grp.id}>
                  <p className="text-xs font-bold text-stone-700 mb-1.5">
                    {grp.name} <span className="font-normal text-stone-400">(maks {grp.max_select})</span>
                  </p>
                  <div className="flex flex-wrap gap-1.5">
                    {grp.options.map((opt) => {
                      const active = pickedMods.some((m) => m.id === opt.id);
                      return (
                        <button
                          key={opt.id}
                          type="button"
                          onClick={() => toggleModOption(opt, grp.max_select, grp.options)}
                          className={`px-3 py-1.5 rounded-lg border text-xs font-medium transition-colors ${
                            active
                              ? 'bg-amber-600 border-amber-600 text-white'
                              : 'bg-white border-stone-300 text-stone-700 hover:border-amber-400'
                          }`}
                        >
                          {opt.name}
                          {parseFloat(opt.price_delta) > 0 && ` (+Rp ${parseFloat(opt.price_delta).toLocaleString('id-ID')})`}
                        </button>
                      );
                    })}
                  </div>
                </div>
              ))}
              <FormField label="Catatan Item">
                <TextInput value={itemNote} onChange={(e) => setItemNote(e.target.value)} placeholder="Contoh: jangan terlalu manis" />
              </FormField>
            </div>
            <div className="flex justify-end gap-2">
              <Button variant="secondary" onClick={() => setModProduct(null)}>
                Batal
              </Button>
              <Button
                onClick={() => {
                  addToCart(modProduct, pickedMods, itemNote.trim());
                  setModProduct(null);
                }}
              >
                Tambah ke Keranjang
              </Button>
            </div>
          </div>
        </div>
      )}

      {/* Checkout Modal */}
      {activeOrder && (
        <div className="fixed inset-0 z-50 bg-black/50 flex items-center justify-center p-4">
          <div className="bg-white rounded-xl max-w-md w-full p-5 shadow-2xl space-y-4">
            <div className="flex items-center justify-between">
              <div>
                <h3 className="text-base font-bold text-stone-900">Pembayaran</h3>
                <p className="text-xs text-stone-500">{activeOrder.order_number}</p>
              </div>
              <CurrencyText value={activeOrder.total_amount} className="text-xl font-bold text-amber-700" />
            </div>

            {!pendingEpay ? (
              <>
                <div className="grid grid-cols-2 gap-2">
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
                  <div className="space-y-2">
                    <FormField label="Nominal Tunai Diterima (IDR)">
                      <NumberInput value={tendered} onChange={(e) => setTendered(e.target.value)} />
                    </FormField>
                    <p className="text-xs text-stone-600">
                      Kembalian:{' '}
                      <strong className="text-emerald-700">
                        <CurrencyText value={Math.max(0, (parseFloat(tendered) || 0) - parseFloat(activeOrder.total_amount))} />
                      </strong>
                    </p>
                    <div className="flex justify-end gap-2 pt-2">
                      <Button variant="secondary" onClick={() => setActiveOrder(null)}>Bayar Nanti</Button>
                      <Button variant="success" loading={submitting} onClick={handlePayCash}>
                        <CheckCircle2 className="w-4 h-4" /> Konfirmasi Tunai
                      </Button>
                    </div>
                  </div>
                ) : (
                  <div className="space-y-3">
                    <NotificationBanner
                      type="warning"
                      message="Mode SANDBOX (non-live). Transaksi elektronik menunggu verifikasi webhook."
                    />
                    <div className="flex justify-end gap-2">
                      <Button variant="secondary" onClick={() => setActiveOrder(null)}>Bayar Nanti</Button>
                      <Button loading={submitting} onClick={handleInitiateEpay}>Buat Tagihan {payMethod}</Button>
                    </div>
                  </div>
                )}
              </>
            ) : (
              <div className="space-y-3">
                <div className="bg-stone-50 border border-stone-200 rounded-lg p-3 text-xs space-y-2">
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
                    <div className="flex flex-col items-center py-2 transition-all duration-300">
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
                      <p className="text-[11px] text-stone-500 mt-2 text-center">
                        Pindai QRIS dengan aplikasi pembayaran Anda. Status akan diperbarui setelah konfirmasi backend.
                      </p>
                    </div>
                  )}
                  {pendingEpay.notice && <p className="text-stone-600">{pendingEpay.notice}</p>}
                </div>

                <div className="flex gap-2">
                  <Button variant="secondary" className="flex-1" loading={submitting} onClick={handleCheckEpayStatus}>
                    <RefreshCw className="w-4 h-4" /> Cek Status
                  </Button>
                  {pendingEpay.status === 'PENDING' ? (
                    <Button variant="danger" className="flex-1" loading={submitting} onClick={handleExpireEpay}>
                      <XCircle className="w-4 h-4" /> Batalkan QR
                    </Button>
                  ) : (
                    <Button variant="primary" className="flex-1" onClick={() => setPendingEpay(null)}>
                      Buat Ulang
                    </Button>
                  )}
                </div>

                {pendingEpay.provider !== 'midtrans' && pendingEpay.status === 'PENDING' && (
                  <div className="flex gap-2 pt-1 border-t border-stone-200">
                    <Button variant="danger" size="sm" className="flex-1" loading={submitting} onClick={() => handleSimulateWebhook('FAILED')}>
                      Simulasi Gagal
                    </Button>
                    <Button variant="success" size="sm" className="flex-1" loading={submitting} onClick={() => handleSimulateWebhook('SUCCEEDED')}>
                      Simulasi Webhook Sukses
                    </Button>
                  </div>
                )}
              </div>
            )}
          </div>
        </div>
      )}

      <ReceiptPreviewModal receipt={receipt} onClose={() => setReceipt(null)} />
    </div>
  );
};
