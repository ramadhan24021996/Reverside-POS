import React, { useEffect, useState, useCallback } from 'react';
import { RefreshCw, Send, RotateCcw, ShieldAlert, CheckCircle2, XCircle, X, QrCode } from 'lucide-react';
import { Badge, Button, Card, Checkbox, Spinner, TextInput, statusTone } from '../atoms';
import { FormField, MetricCard, NotificationBanner } from '../molecules';
import { apiFetch } from '../../lib/api';
import { formatDateTime } from '../../lib/format';
import { useAuth } from '../../hooks/useAuth';

const EVENT_TYPES = [
  { key: 'ORDER_CREATED', label: 'Order Dibuat (ORDER_CREATED)' },
  { key: 'PAYMENT_SUCCESS', label: 'Pembayaran Berhasil (PAYMENT_SUCCESS)' },
  { key: 'ORDER_READY', label: 'Pesanan Siap (ORDER_READY)' },
  { key: 'RECEIPT_ISSUED', label: 'Struk Diterbitkan (RECEIPT_ISSUED)' },
  { key: 'LOW_STOCK', label: 'Stok Menipis (LOW_STOCK)' },
] as const;

export const WhatsAppIntegrationPage: React.FC = () => {
  const { hasPermission } = useAuth();
  const canManage = hasPermission('integration.manage');

  const [status, setStatus] = useState<any | null>(null);
  const [config, setConfig] = useState<any | null>(null);
  const [notifications, setNotifications] = useState<any[]>([]);
  const [recipientsText, setRecipientsText] = useState('');
  const [testPhone, setTestPhone] = useState('');
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [qrData, setQrData] = useState<{ device_id: string; qr_data_url: string; expires_at: number } | null>(null);
  const [qrSecsLeft, setQrSecsLeft] = useState(0);
  const [qrLoading, setQrLoading] = useState(false);
  const [notice, setNotice] = useState<{ type: 'success' | 'warning' | 'error' | 'info'; message: string } | null>(null);

  const load = useCallback(async () => {
    try {
      const [st, cfg, list] = await Promise.all([
        apiFetch('/integrations/whatsapp/status'),
        apiFetch('/integrations/whatsapp/config'),
        apiFetch<any[]>('/integrations/whatsapp/notifications?limit=100'),
      ]);
      setStatus(st);
      setConfig(cfg);
      setRecipientsText((cfg.allowed_test_recipients || []).join(', '));
      setNotifications(list);
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    load();
  }, [load]);

  useEffect(() => {
    if (!notice) return;
    const timer = setTimeout(() => setNotice(null), 4000);
    return () => clearTimeout(timer);
  }, [notice]);

  useEffect(() => {
    if (!qrData) {
      setQrSecsLeft(0);
      return;
    }
    const tick = () => {
      const left = Math.max(0, Math.ceil((qrData.expires_at - Date.now()) / 1000));
      setQrSecsLeft(left);
    };
    tick();
    const id = setInterval(tick, 1000);
    return () => clearInterval(id);
  }, [qrData]);

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!config || !canManage) return;
    setSaving(true);
    try {
      const allowed = recipientsText
        .split(',')
        .map((s) => s.trim())
        .filter(Boolean);
      await apiFetch('/integrations/whatsapp/config', {
        method: 'PUT',
        body: JSON.stringify({
          device_id: config.device_id,
          device_jid: config.device_jid || null,
          enabled: config.enabled,
          allowed_test_recipients: allowed,
          low_stock_recipient: config.low_stock_recipient || null,
          events_enabled: config.events_enabled,
        }),
      });
      setNotice({ type: 'success', message: 'Konfigurasi WhatsApp sandbox disimpan.' });
      await load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setSaving(false);
    }
  };

  const handleTest = async () => {
    try {
      const res = await apiFetch('/integrations/whatsapp/test', {
        method: 'POST',
        body: JSON.stringify({ recipient: testPhone.trim() || null }),
      });
      setNotice({
        type: res.gowa_reachable ? 'success' : 'warning',
        message: `GOWA reachable: ${res.gowa_reachable ? 'YA' : 'TIDAK'}${res.test_enqueued ? ' · Pesan uji masuk antrian outbox.' : ''}`,
      });
      await load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleRetry = async (id: string) => {
    try {
      await apiFetch(`/integrations/whatsapp/notifications/${id}/retry`, { method: 'POST' });
      setNotice({ type: 'success', message: 'Notifikasi dijadwalkan ulang ke antrian PENDING.' });
      await load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleRequestQr = async () => {
    if (!canManage) return;
    setQrLoading(true);
    try {
      const res = await apiFetch<{ device_id: string; qr_data_url: string; qr_duration_secs: number }>(
        '/integrations/whatsapp/pairing-qr',
        { method: 'POST' },
      );
      setQrData({
        device_id: res.device_id,
        qr_data_url: res.qr_data_url,
        expires_at: Date.now() + (res.qr_duration_secs || 30) * 1000,
      });
      setNotice({ type: 'info', message: `QR pairing ${res.device_id} siap. Scan lewat WhatsApp → Perangkat Tertaut.` });
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setQrLoading(false);
    }
  };

  if (loading || !status || !config) return <Spinner label="Memuat status WhatsApp Gateway..." />;

  const stats = status.outbox_stats || {};

  return (
    <div className="space-y-4">
      {notice && (
        <div
          role="status"
          className={`fixed bottom-5 right-5 z-50 max-w-sm rounded-xl px-4 py-3 shadow-2xl border flex items-start gap-2.5 text-sm font-medium transition-all ${
            notice.type === 'success'
              ? 'bg-emerald-600 text-white border-emerald-400'
              : notice.type === 'warning'
              ? 'bg-amber-600 text-white border-amber-400'
              : notice.type === 'error'
              ? 'bg-red-600 text-white border-red-400'
              : 'bg-stone-800 text-white border-stone-600'
          }`}
        >
          {notice.type === 'success' ? (
            <CheckCircle2 className="w-5 h-5 shrink-0 mt-0.5" />
          ) : (
            <XCircle className="w-5 h-5 shrink-0 mt-0.5" />
          )}
          <span className="flex-1 leading-snug">{notice.message}</span>
          <button
            type="button"
            onClick={() => setNotice(null)}
            aria-label="Tutup notifikasi"
            className="opacity-80 hover:opacity-100 shrink-0"
          >
            <X className="w-4 h-4" />
          </button>
        </div>
      )}
      <NotificationBanner
        type="warning"
        message="Mode SANDBOX aktif — pengiriman dibatasi hanya untuk nomor whitelist uji. Tidak ada secret/credential ditampilkan di UI. Status SENT berarti GOWA menerima request; DELIVERED hanya setelah webhook message.ack terverifikasi."
      />
      {notice && <NotificationBanner type={notice.type} message={notice.message} onClose={() => setNotice(null)} />}

      <div className="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-4">
        <MetricCard
          label="Koneksi GOWA"
          value={status.gowa_reachable ? 'Terhubung' : 'Offline'}
          sublabel={status.error || `Device: ${status.device_id}`}
          icon={status.gowa_reachable ? <CheckCircle2 className="w-5 h-5" /> : <XCircle className="w-5 h-5" />}
          tone={status.gowa_reachable ? 'green' : 'red'}
        />
        <MetricCard
          label="Antrian Pending / Failed"
          value={(stats.PENDING || 0) + (stats.FAILED || 0)}
          sublabel={`Processing: ${stats.PROCESSING || 0} · Dead-letter: ${stats.DEAD_LETTER || 0}`}
          tone="amber"
        />
        <MetricCard
          label="Terkirim (SENT)"
          value={stats.SENT || 0}
          sublabel="Menunggu konfirmasi ack GOWA"
        />
        <MetricCard
          label="Diterima (DELIVERED)"
          value={stats.DELIVERED || 0}
          sublabel="Terverifikasi webhook message.ack"
          tone="green"
        />
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-4">
        <Card className="p-4 lg:col-span-2">
          <div className="flex items-center justify-between mb-3">
            <div>
              <h2 className="text-sm font-bold text-stone-900">Konfigurasi Gateway Outlet (Sandbox)</h2>
              <p className="text-xs text-stone-500">Ref Credential: <code className="bg-stone-100 px-1 rounded">{config.config_ref}</code> (tanpa plaintext secret)</p>
            </div>
            <Badge tone="amber">SANDBOX</Badge>
          </div>

          <form onSubmit={handleSave} className="space-y-3">
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <FormField label="Device ID GOWA">
                <TextInput
                  value={config.device_id}
                  disabled={!canManage}
                  onChange={(e) => setConfig({ ...config, device_id: e.target.value })}
                />
              </FormField>
              <FormField label="Device JID GOWA (pemetaan ACK)">
                <TextInput
                  placeholder="628xxx@s.whatsapp.net"
                  value={config.device_jid || ''}
                  disabled={!canManage}
                  onChange={(e) => setConfig({ ...config, device_jid: e.target.value })}
                />
              </FormField>
            </div>
            <FormField label="Nomor Penerima Alert Stok Rendah">
              <TextInput
                placeholder="62812xxxx"
                value={config.low_stock_recipient || ''}
                disabled={!canManage}
                onChange={(e) => setConfig({ ...config, low_stock_recipient: e.target.value })}
              />
            </FormField>

            <FormField label="Whitelist Nomor Uji Sandbox (pisahkan dengan koma)">
              <TextInput
                placeholder="6281200000001, 6281200000002"
                value={recipientsText}
                disabled={!canManage}
                onChange={(e) => setRecipientsText(e.target.value)}
              />
            </FormField>

            <label className="flex items-center gap-2 text-sm pt-1">
              <Checkbox
                checked={config.enabled}
                disabled={!canManage}
                onChange={(e) => setConfig({ ...config, enabled: e.target.checked })}
              />
              <span>Aktifkan Antrian Notifikasi WhatsApp Outlet Ini</span>
            </label>

            <div className="border-t border-stone-200 pt-3">
              <p className="text-xs font-bold text-stone-700 mb-2">Jenis Notifikasi Aktif</p>
              <div className="grid grid-cols-1 sm:grid-cols-2 gap-2">
                {EVENT_TYPES.map((ev) => (
                  <label key={ev.key} className="flex items-center gap-2 text-xs text-stone-700">
                    <Checkbox
                      checked={Boolean(config.events_enabled?.[ev.key])}
                      disabled={!canManage}
                      onChange={(e) =>
                        setConfig({
                          ...config,
                          events_enabled: { ...config.events_enabled, [ev.key]: e.target.checked },
                        })
                      }
                    />
                    <span>{ev.label}</span>
                  </label>
                ))}
              </div>
            </div>

            {canManage ? (
              <div className="flex justify-end pt-2">
                <Button type="submit" loading={saving}>Simpan Konfigurasi</Button>
              </div>
            ) : (
              <p className="text-xs text-stone-500 flex items-center gap-1 pt-2">
                <ShieldAlert className="w-3.5 h-3.5" /> Mode baca saja — hanya Owner/Super Admin yang dapat mengubah konfigurasi.
              </p>
            )}
          </form>
        </Card>

        <Card className="p-4 space-y-3">
          <h2 className="text-sm font-bold text-stone-900">Uji Koneksi GOWA</h2>
          <p className="text-xs text-stone-500">
            Cek endpoint <code>/health</code> GOWA atau kirim pesan uji ke nomor whitelist sandbox.
          </p>
          <FormField label="Nomor Uji (opsional)">
            <TextInput
              placeholder="62812xxxx"
              value={testPhone}
              disabled={!canManage}
              onChange={(e) => setTestPhone(e.target.value)}
            />
          </FormField>
          <div className="flex flex-col gap-2">
            <Button variant="primary" disabled={!canManage} onClick={handleTest}>
              <Send className="w-4 h-4" /> Test Connection
            </Button>
            <Button variant="secondary" onClick={load}>
              <RefreshCw className="w-4 h-4" /> Refresh Status
            </Button>
          </div>

          {canManage && (
            <div className="border-t border-stone-200 pt-3 space-y-2.5">
              <div className="flex items-center justify-between gap-2">
                <h3 className="text-xs font-bold text-stone-900">Pairing WhatsApp (Scan QR)</h3>
                <Badge tone={status.device_status?.results?.is_logged_in ? 'green' : 'amber'}>
                  {status.device_status?.results?.is_logged_in ? 'Sudah Login' : 'Belum Login'}
                </Badge>
              </div>
              <Button
                variant="secondary"
                className="w-full"
                loading={qrLoading}
                onClick={handleRequestQr}
              >
                <QrCode className="w-4 h-4" /> {qrData ? 'Refresh QR Pairing' : 'Tampilkan QR Pairing'}
              </Button>
              {qrData && (
                <div className="rounded-xl border border-stone-200 p-3 text-center space-y-2 bg-stone-50">
                  <img
                    src={qrData.qr_data_url}
                    alt={`QR Pairing ${qrData.device_id}`}
                    className={`w-44 h-44 mx-auto bg-white p-2 rounded-lg border border-stone-200 ${qrSecsLeft === 0 ? 'opacity-35 grayscale' : ''}`}
                  />
                  <p className="text-[11px] text-stone-600">
                    {qrSecsLeft > 0
                      ? `Scan via WhatsApp → Perangkat Tertaut (${qrSecsLeft} dtk)`
                      : 'QR kedaluwarsa — klik Refresh QR Pairing.'}
                  </p>
                </div>
              )}
            </div>
          )}
        </Card>
      </div>

      <Card className="overflow-x-auto">
        <div className="px-4 py-3 border-b border-stone-200 flex items-center justify-between">
          <h3 className="text-sm font-bold text-stone-900">Riwayat &amp; Status Pengiriman Notifikasi (Outlet Ini)</h3>
          <Button size="sm" variant="ghost" onClick={load}><RefreshCw className="w-3.5 h-3.5" /> Refresh</Button>
        </div>
        <table className="w-full text-sm">
          <thead className="bg-stone-50 text-xs text-stone-500 uppercase border-b border-stone-200">
            <tr>
              <th className="px-4 py-3 text-left">Event</th>
              <th className="px-4 py-3 text-left">Penerima</th>
              <th className="px-4 py-3 text-left">Status</th>
              <th className="px-4 py-3 text-center">Attempt</th>
              <th className="px-4 py-3 text-left">Error / Msg ID</th>
              <th className="px-4 py-3 text-left">Waktu</th>
              <th className="px-4 py-3 text-right">Aksi</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-stone-100">
            {notifications.length === 0 ? (
              <tr>
                <td colSpan={7} className="px-4 py-8 text-center text-xs text-stone-400">
                  Belum ada riwayat notifikasi pada outlet ini.
                </td>
              </tr>
            ) : (
              notifications.map((n) => (
                <tr key={n.id}>
                  <td className="px-4 py-2.5">
                    <div className="font-semibold text-xs">{n.event_type}</div>
                    <div className="font-mono text-[10px] text-stone-400">{n.event_id}</div>
                  </td>
                  <td className="px-4 py-2.5 font-mono text-xs">{n.recipient}</td>
                  <td className="px-4 py-2.5">
                    <Badge tone={n.status === 'DELIVERED' ? 'green' : n.status === 'SENT' ? 'blue' : statusTone(n.status)}>
                      {n.status}
                    </Badge>
                  </td>
                  <td className="px-4 py-2.5 text-center text-xs">{n.attempts}/{n.max_attempts}</td>
                  <td className="px-4 py-2.5 text-xs text-stone-600 max-w-xs truncate">
                    {n.provider_message_id ? <span className="font-mono">{n.provider_message_id}</span> : (n.last_error || '-')}
                  </td>
                  <td className="px-4 py-2.5 text-xs text-stone-500 whitespace-nowrap">{formatDateTime(n.created_at)}</td>
                  <td className="px-4 py-2.5 text-right">
                    {canManage && (n.status === 'FAILED' || n.status === 'DEAD_LETTER') && (
                      <Button size="sm" variant="secondary" onClick={() => handleRetry(n.id)}>
                        <RotateCcw className="w-3.5 h-3.5" /> Retry
                      </Button>
                    )}
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </Card>
    </div>
  );
};
