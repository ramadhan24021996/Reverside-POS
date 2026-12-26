import React, { useCallback, useEffect, useState } from 'react';
import { Printer, Plus, Trash2, Play, RefreshCw, Pencil, FileText, Download } from 'lucide-react';
import { Badge, Button, Card, NumberInput, Select, Spinner, TextInput } from '../atoms';
import { FormField, NotificationBanner } from '../molecules';
import { apiFetch } from '../../lib/api';
import { formatDateTime } from '../../lib/format';
import { useAuth } from '../../hooks/useAuth';

interface PrinterRecord {
  id: string;
  name: string;
  role: 'MASTER' | 'SLAVE';
  station_code: 'CASHIER' | 'KITCHEN' | 'BAR' | 'CHECKER';
  connection_type: 'LAN' | 'USB' | 'BLUETOOTH' | 'BROWSER';
  host?: string | null;
  port: number;
  paper_width: number;
  auto_cut: boolean;
  cash_drawer: boolean;
  fallback_to_master: boolean;
  is_active: boolean;
}

interface PrintJobRecord {
  id: string;
  printer_name?: string | null;
  target_role: string;
  station_code: string;
  job_type: string;
  status: string;
  last_error?: string | null;
  created_at: string;
}

export const PrintersPage: React.FC = () => {
  const { hasPermission } = useAuth();
  const canManage = hasPermission('settings.manage');

  const [printers, setPrinters] = useState<PrinterRecord[]>([]);
  const [jobs, setJobs] = useState<PrintJobRecord[]>([]);
  const [loading, setLoading] = useState(true);
  const [notice, setNotice] = useState<{ type: 'success' | 'warning' | 'error' | 'info'; message: string } | null>(null);
  const [busyId, setBusyId] = useState<string | null>(null);

  const [name, setName] = useState('');
  const [role, setRole] = useState<'MASTER' | 'SLAVE'>('SLAVE');
  const [station, setStation] = useState<'CASHIER' | 'KITCHEN' | 'BAR' | 'CHECKER'>('KITCHEN');
  const [conn, setConn] = useState<'LAN' | 'USB' | 'BLUETOOTH' | 'BROWSER'>('LAN');
  const [host, setHost] = useState('192.168.1.50');
  const [port, setPort] = useState('9100');
  const [paperWidth, setPaperWidth] = useState('80');
  const [fallback, setFallback] = useState(true);
  const [autoCut, setAutoCut] = useState(true);
  const [cashDrawer, setCashDrawer] = useState(false);
  const [detectedPrinters, setDetectedPrinters] = useState<string[]>([]);
  const [scanning, setScanning] = useState(false);
  const [editTarget, setEditTarget] = useState<PrinterRecord | null>(null);
  const [editForm, setEditForm] = useState({
    name: '',
    role: 'SLAVE' as 'MASTER' | 'SLAVE',
    station_code: 'KITCHEN' as 'CASHIER' | 'KITCHEN' | 'BAR' | 'CHECKER',
    connection_type: 'LAN' as 'LAN' | 'USB' | 'BLUETOOTH' | 'BROWSER',
    host: '',
    port: '9100',
    paper_width: '80',
    auto_cut: true,
    cash_drawer: false,
    fallback_to_master: true,
    is_active: true,
  });
  const [savingEdit, setSavingEdit] = useState(false);
  const [dconfModal, setDconfModal] = useState<{ path: string; content: string } | null>(null);
  const [syncingDconf, setSyncingDconf] = useState(false);
  const isTauri = typeof window !== 'undefined' && Boolean((window as any).__TAURI_INTERNALS__?.invoke);

  const handleScanSystemPrinters = async () => {
    const tauri = (window as any).__TAURI_INTERNALS__;
    if (!tauri || typeof tauri.invoke !== 'function') {
      setNotice({
        type: 'info',
        message: 'Deteksi otomatis printer USB/OS hanya tersedia di aplikasi desktop Reverside POS (Tauri). Di browser, isi nama/IP printer secara manual.',
      });
      return;
    }
    setScanning(true);
    try {
      const list = (await tauri.invoke('list_system_printers')) as string[];
      setDetectedPrinters(list || []);
      if (list && list.length > 0) {
        setNotice({ type: 'success', message: `Ditemukan ${list.length} printer terpasang pada PC Kasir.` });
      } else {
        setNotice({ type: 'warning', message: 'Tidak ada printer USB/OS terdeteksi di PC Kasir.' });
      }
    } catch (e: any) {
      setNotice({ type: 'error', message: `Gagal memindai printer: ${e?.message || e}` });
    } finally {
      setScanning(false);
    }
  };

  const load = useCallback(async () => {
    try {
      const [pRes, jRes] = await Promise.all([
        apiFetch<{ data: PrinterRecord[] }>('/printers'),
        apiFetch<{ data: PrintJobRecord[] }>('/printers/jobs'),
      ]);
      setPrinters(pRes.data || []);
      setJobs(jRes.data || []);
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    load();
  }, [load]);

  const handleAdd = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await apiFetch('/printers', {
        method: 'POST',
        body: JSON.stringify({
          name,
          role,
          station_code: station,
          connection_type: conn,
          host: conn === 'LAN' ? host : null,
          port: parseInt(port, 10) || 9100,
          paper_width: parseInt(paperWidth, 10) || 80,
          auto_cut: autoCut,
          cash_drawer: cashDrawer,
          fallback_to_master: fallback,
          is_active: true,
        }),
      });
      setName('');
      setNotice({ type: 'success', message: 'Printer berhasil ditambahkan.' });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleTest = async (p: PrinterRecord) => {
    setBusyId(p.id);
    try {
      const res = await apiFetch('/printers/' + p.id + '/test', { method: 'POST' });
      if (res.status === 'SENT') {
        setNotice({ type: 'success', message: `Test Print ke "${p.name}" berhasil terhubung (${res.status}).` });
      } else if (res.status === 'FALLBACK_MASTER') {
        setNotice({
          type: 'warning',
          message: `Printer "${p.name}" gagal dijangkau — tiket dialihkan ke MASTER "${res.fallback_master_name}".`,
        });
      } else if (res.status === 'QUEUED') {
        setNotice({ type: 'info', message: `Test Print "${p.name}" masuk antrian lokal (${p.connection_type}).` });
      } else {
        setNotice({ type: 'error', message: `Test Print gagal: ${res.last_error || res.status}` });
      }
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setBusyId(null);
    }
  };

  const openEdit = (p: PrinterRecord) => {
    setEditTarget(p);
    setEditForm({
      name: p.name,
      role: p.role,
      station_code: p.station_code,
      connection_type: p.connection_type,
      host: p.host || '',
      port: String(p.port || 9100),
      paper_width: String(p.paper_width || 80),
      auto_cut: p.auto_cut,
      cash_drawer: p.cash_drawer,
      fallback_to_master: p.fallback_to_master,
      is_active: p.is_active,
    });
  };

  const handleSaveEdit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!editTarget) return;
    setSavingEdit(true);
    try {
      await apiFetch('/printers/' + editTarget.id, {
        method: 'PUT',
        body: JSON.stringify({
          name: editForm.name,
          role: editForm.role,
          station_code: editForm.station_code,
          connection_type: editForm.connection_type,
          host: editForm.connection_type === 'LAN' ? editForm.host : null,
          port: parseInt(editForm.port, 10) || 9100,
          paper_width: parseInt(editForm.paper_width, 10) || 80,
          auto_cut: editForm.auto_cut,
          cash_drawer: editForm.cash_drawer,
          fallback_to_master: editForm.fallback_to_master,
          is_active: editForm.is_active,
        }),
      });
      setEditTarget(null);
      setNotice({ type: 'success', message: `Printer "${editForm.name}" berhasil diperbarui.` });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setSavingEdit(false);
    }
  };

  const handleDelete = async (p: PrinterRecord) => {
    try {
      await apiFetch('/printers/' + p.id, { method: 'DELETE' });
      setNotice({ type: 'info', message: `Printer "${p.name}" dihapus.` });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleOpenDconf = async () => {
    try {
      const res = await apiFetch<{ path: string; content: string }>('/printers/dconf');
      setDconfModal(res);
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleSyncDconf = async () => {
    setSyncingDconf(true);
    try {
      const res = await apiFetch<{ synced: number; path: string }>('/printers/sync-dconf', { method: 'POST' });
      setNotice({
        type: res.synced > 0 ? 'success' : 'info',
        message: res.synced > 0
          ? `${res.synced} printer berhasil disinkronkan dari ${res.path}.`
          : `File ${res.path} belum ada atau kosong di server.`,
      });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setSyncingDconf(false);
    }
  };

  if (loading) return <Spinner label="Memuat konfigurasi printer..." />;

  return (
    <div className="space-y-4">
      {notice && <NotificationBanner type={notice.type} message={notice.message} onClose={() => setNotice(null)} />}

      <Card className="p-4">
        <div className="flex flex-wrap items-center justify-between gap-2 mb-3">
          <div className="flex items-center gap-2">
            <Printer className="w-5 h-5 text-amber-600" />
            <div>
              <h2 className="text-sm font-bold text-stone-900">Master–Slave Printer Hub</h2>
              <p className="text-xs text-stone-500">
                Atur 1 printer <strong>MASTER</strong> (kasir &amp; failover) dan printer <strong>SLAVE</strong> (Dapur / Bar / Checker). Tersinkron otomatis dengan file <code>d.conf</code> di server.
              </p>
            </div>
          </div>
          <div className="flex flex-wrap gap-2">
            {canManage && (
              <>
                <Button variant="secondary" size="sm" loading={syncingDconf} onClick={handleSyncDconf}>
                  <RefreshCw className="w-4 h-4" /> Sync d.conf
                </Button>
                <Button variant="secondary" size="sm" onClick={handleOpenDconf}>
                  <FileText className="w-4 h-4" /> Lihat d.conf
                </Button>
              </>
            )}
            <Button variant="secondary" size="sm" onClick={load}>
              <RefreshCw className="w-4 h-4" /> Refresh
            </Button>
          </div>
        </div>

        {dconfModal && (
          <div className="mb-4 rounded-xl border border-stone-200 bg-stone-50 p-3 space-y-2">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <p className="text-xs font-bold text-stone-800">
                Konfigurasi Server: <code>{dconfModal.path}</code>
              </p>
              <div className="flex gap-2">
                <Button
                  size="sm"
                  variant="secondary"
                  onClick={() => {
                    const blob = new Blob([dconfModal.content], { type: 'text/plain;charset=utf-8' });
                    const url = URL.createObjectURL(blob);
                    const a = document.createElement('a');
                    a.href = url;
                    a.download = 'd.conf';
                    a.click();
                    URL.revokeObjectURL(url);
                  }}
                >
                  <Download className="w-3.5 h-3.5" /> Unduh d.conf
                </Button>
                <Button size="sm" variant="ghost" onClick={() => setDconfModal(null)}>Tutup</Button>
              </div>
            </div>
            <pre className="text-xs bg-stone-900 text-stone-100 rounded-lg p-3 overflow-x-auto max-h-60">{dconfModal.content}</pre>
          </div>
        )}

        <div className="overflow-x-auto">
          <table className="w-full text-sm">
            <thead className="bg-stone-50 text-xs text-stone-500 uppercase border-b border-stone-200">
              <tr>
                <th className="px-3 py-2 text-left">Nama</th>
                <th className="px-3 py-2 text-left">Role</th>
                <th className="px-3 py-2 text-left">Station</th>
                <th className="px-3 py-2 text-left">Koneksi</th>
                <th className="px-3 py-2 text-left">Kertas / Opsi</th>
                <th className="px-3 py-2 text-right">Aksi</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-stone-100">
              {printers.length === 0 ? (
                <tr>
                  <td colSpan={6} className="px-3 py-6 text-center text-xs text-stone-500">
                    Belum ada printer terdaftar. Tambahkan 1 MASTER (Kasir) dan SLAVE (Dapur/Bar) di bawah.
                  </td>
                </tr>
              ) : (
                printers.map((p) => (
                  <tr key={p.id} className="hover:bg-stone-50">
                    <td className="px-3 py-2.5 font-semibold text-stone-900">{p.name}</td>
                    <td className="px-3 py-2.5">
                      <Badge tone={p.role === 'MASTER' ? 'amber' : 'blue'}>{p.role}</Badge>
                    </td>
                    <td className="px-3 py-2.5 text-stone-700">{p.station_code}</td>
                    <td className="px-3 py-2.5 text-xs text-stone-600">
                      {p.connection_type === 'LAN' ? `LAN ${p.host}:${p.port}` : p.connection_type}
                    </td>
                    <td className="px-3 py-2.5 text-xs text-stone-600">
                      {p.paper_width}mm
                      {p.fallback_to_master && p.role === 'SLAVE' && ' · Fallback Master'}
                      {p.cash_drawer && ' · Drawer'}
                    </td>
                    <td className="px-3 py-2.5 text-right space-x-1.5">
                      {canManage && (
                        <>
                          <Button size="sm" variant="secondary" loading={busyId === p.id} onClick={() => handleTest(p)}>
                            <Play className="w-3.5 h-3.5" /> Test Print
                          </Button>
                          <Button size="sm" variant="secondary" onClick={() => openEdit(p)} aria-label={`Edit ${p.name}`}>
                            <Pencil className="w-3.5 h-3.5" />
                          </Button>
                          <Button size="sm" variant="danger" onClick={() => handleDelete(p)} aria-label={`Hapus ${p.name}`}>
                            <Trash2 className="w-3.5 h-3.5" />
                          </Button>
                        </>
                      )}
                    </td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>
      </Card>

      {canManage && (
        <Card className="p-4">
          <div className="flex flex-wrap items-center justify-between gap-2 mb-3">
            <h3 className="text-sm font-bold text-stone-900 flex items-center gap-1.5">
              <Plus className="w-4 h-4 text-amber-600" /> Tambah Printer
            </h3>
            <Button type="button" size="sm" variant="secondary" loading={scanning} onClick={handleScanSystemPrinters}>
              <RefreshCw className="w-3.5 h-3.5" /> Scan Printer USB / OS
            </Button>
          </div>
          {!isTauri && (
            <p className="mb-3 text-[11px] text-stone-500">
              Info: Deteksi otomatis printer USB/Windows Print Spooler aktif saat dibuka melalui aplikasi desktop <strong>Reverside POS (Tauri)</strong>.
            </p>
          )}
          {detectedPrinters.length > 0 && (
            <div className="mb-3">
              <FormField label="Pilih Printer Terdeteksi (PC Kasir Master)">
                <Select
                  value=""
                  onChange={(e) => {
                    if (e.target.value) {
                      setName(e.target.value);
                      setConn('USB');
                    }
                  }}
                >
                  <option value="">— Pilih dari {detectedPrinters.length} printer terdeteksi —</option>
                  {detectedPrinters.map((pn) => (
                    <option key={pn} value={pn}>
                      {pn}
                    </option>
                  ))}
                </Select>
              </FormField>
            </div>
          )}
          <form onSubmit={handleAdd} className="grid grid-cols-1 md:grid-cols-4 gap-3">
            <FormField label="Nama Printer">
              <TextInput value={name} onChange={(e) => setName(e.target.value)} placeholder="Contoh: Dapur Panas" required />
            </FormField>
            <FormField label="Role">
              <Select
                value={role}
                onChange={(e) => {
                  const next = e.target.value as 'MASTER' | 'SLAVE';
                  setRole(next);
                  if (next === 'MASTER') {
                    setStation('CASHIER');
                    setCashDrawer(true);
                    setFallback(false);
                  } else {
                    setStation('KITCHEN');
                    setCashDrawer(false);
                    setFallback(true);
                  }
                }}
              >
                <option value="MASTER">MASTER (Kasir / Hub)</option>
                <option value="SLAVE">SLAVE (Station)</option>
              </Select>
            </FormField>
            <FormField label="Station">
              <Select value={station} onChange={(e) => setStation(e.target.value as any)}>
                <option value="CASHIER">CASHIER</option>
                <option value="KITCHEN">KITCHEN</option>
                <option value="BAR">BAR</option>
                <option value="CHECKER">CHECKER</option>
              </Select>
            </FormField>
            <FormField label="Koneksi">
              <Select value={conn} onChange={(e) => setConn(e.target.value as any)}>
                <option value="LAN">LAN / IP (ESC/POS)</option>
                <option value="USB">USB (Tauri Desktop)</option>
                <option value="BLUETOOTH">Bluetooth</option>
                <option value="BROWSER">Browser Print</option>
              </Select>
            </FormField>
            {conn === 'LAN' && (
              <>
                <FormField label="IP Address Printer">
                  <TextInput value={host} onChange={(e) => setHost(e.target.value)} placeholder="192.168.1.50" required />
                </FormField>
                <FormField label="Port">
                  <NumberInput value={port} onChange={(e) => setPort(e.target.value)} />
                </FormField>
              </>
            )}
            <FormField label="Lebar Kertas">
              <Select value={paperWidth} onChange={(e) => setPaperWidth(e.target.value)}>
                <option value="80">80 mm</option>
                <option value="58">58 mm</option>
              </Select>
            </FormField>
            <div className="flex flex-wrap items-center gap-4 pt-5 text-xs text-stone-700">
              <label className="inline-flex items-center gap-1.5">
                <input type="checkbox" checked={autoCut} onChange={(e) => setAutoCut(e.target.checked)} /> Auto-Cut
              </label>
              <label className="inline-flex items-center gap-1.5">
                <input type="checkbox" checked={cashDrawer} onChange={(e) => setCashDrawer(e.target.checked)} /> Cash Drawer
              </label>
              {role === 'SLAVE' && (
                <label className="inline-flex items-center gap-1.5">
                  <input type="checkbox" checked={fallback} onChange={(e) => setFallback(e.target.checked)} /> Fallback ke Master
                </label>
              )}
            </div>
            <div className="md:col-span-4">
              <Button type="submit" size="sm">
                <Plus className="w-4 h-4" /> Simpan Printer
              </Button>
            </div>
          </form>
        </Card>
      )}

      <Card className="p-4">
        <h3 className="text-sm font-bold text-stone-900 mb-3">Riwayat Print Job (50 Terakhir)</h3>
        <div className="overflow-x-auto">
          <table className="w-full text-xs">
            <thead className="bg-stone-50 text-stone-500 uppercase border-b border-stone-200">
              <tr>
                <th className="px-3 py-2 text-left">Waktu</th>
                <th className="px-3 py-2 text-left">Printer</th>
                <th className="px-3 py-2 text-left">Role / Station</th>
                <th className="px-3 py-2 text-left">Tipe</th>
                <th className="px-3 py-2 text-left">Status</th>
                <th className="px-3 py-2 text-left">Catatan</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-stone-100">
              {jobs.length === 0 ? (
                <tr>
                  <td colSpan={6} className="px-3 py-4 text-center text-stone-500">
                    Belum ada riwayat print job.
                  </td>
                </tr>
              ) : (
                jobs.map((j) => (
                  <tr key={j.id}>
                    <td className="px-3 py-2 text-stone-500">{formatDateTime(j.created_at)}</td>
                    <td className="px-3 py-2 font-medium text-stone-900">{j.printer_name || '—'}</td>
                    <td className="px-3 py-2">{j.target_role} / {j.station_code}</td>
                    <td className="px-3 py-2">{j.job_type}</td>
                    <td className="px-3 py-2">
                      <Badge
                        tone={
                          j.status === 'SENT'
                            ? 'green'
                            : j.status === 'FALLBACK_MASTER'
                            ? 'amber'
                            : j.status === 'FAILED'
                            ? 'red'
                            : 'blue'
                        }
                      >
                        {j.status}
                      </Badge>
                    </td>
                    <td className="px-3 py-2 text-stone-500">{j.last_error || 'OK'}</td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>
      </Card>

      {editTarget && (
        <div className="fixed inset-0 z-50 bg-black/40 flex items-center justify-center p-4">
          <Card className="w-full max-w-lg p-5">
            <h3 className="text-sm font-bold text-stone-900 mb-3">Edit Printer: {editTarget.name}</h3>
            <form onSubmit={handleSaveEdit} className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <FormField label="Nama Printer">
                <TextInput
                  value={editForm.name}
                  onChange={(e) => setEditForm({ ...editForm, name: e.target.value })}
                  required
                />
              </FormField>
              <FormField label="Role">
                <Select
                  value={editForm.role}
                  onChange={(e) => setEditForm({ ...editForm, role: e.target.value as 'MASTER' | 'SLAVE' })}
                >
                  <option value="MASTER">MASTER</option>
                  <option value="SLAVE">SLAVE</option>
                </Select>
              </FormField>
              <FormField label="Station">
                <Select
                  value={editForm.station_code}
                  onChange={(e) => setEditForm({ ...editForm, station_code: e.target.value as any })}
                >
                  <option value="CASHIER">CASHIER</option>
                  <option value="KITCHEN">KITCHEN</option>
                  <option value="BAR">BAR</option>
                  <option value="CHECKER">CHECKER</option>
                </Select>
              </FormField>
              <FormField label="Koneksi">
                <Select
                  value={editForm.connection_type}
                  onChange={(e) => setEditForm({ ...editForm, connection_type: e.target.value as any })}
                >
                  <option value="LAN">LAN / IP (ESC/POS)</option>
                  <option value="USB">USB (Tauri Desktop)</option>
                  <option value="BLUETOOTH">Bluetooth</option>
                  <option value="BROWSER">Browser Print</option>
                </Select>
              </FormField>
              {editForm.connection_type === 'LAN' && (
                <>
                  <FormField label="IP Address Printer">
                    <TextInput
                      value={editForm.host}
                      onChange={(e) => setEditForm({ ...editForm, host: e.target.value })}
                      placeholder="192.168.1.50"
                      required
                    />
                  </FormField>
                  <FormField label="Port">
                    <NumberInput
                      value={editForm.port}
                      onChange={(e) => setEditForm({ ...editForm, port: e.target.value })}
                    />
                  </FormField>
                </>
              )}
              <FormField label="Lebar Kertas">
                <Select
                  value={editForm.paper_width}
                  onChange={(e) => setEditForm({ ...editForm, paper_width: e.target.value })}
                >
                  <option value="80">80 mm</option>
                  <option value="58">58 mm</option>
                </Select>
              </FormField>
              <div className="flex flex-wrap items-center gap-3 pt-5 text-xs text-stone-700">
                <label className="inline-flex items-center gap-1.5">
                  <input
                    type="checkbox"
                    checked={editForm.auto_cut}
                    onChange={(e) => setEditForm({ ...editForm, auto_cut: e.target.checked })}
                  />{' '}
                  Auto-Cut
                </label>
                <label className="inline-flex items-center gap-1.5">
                  <input
                    type="checkbox"
                    checked={editForm.cash_drawer}
                    onChange={(e) => setEditForm({ ...editForm, cash_drawer: e.target.checked })}
                  />{' '}
                  Cash Drawer
                </label>
                {editForm.role === 'SLAVE' && (
                  <label className="inline-flex items-center gap-1.5">
                    <input
                      type="checkbox"
                      checked={editForm.fallback_to_master}
                      onChange={(e) => setEditForm({ ...editForm, fallback_to_master: e.target.checked })}
                    />{' '}
                    Fallback Master
                  </label>
                )}
                <label className="inline-flex items-center gap-1.5">
                  <input
                    type="checkbox"
                    checked={editForm.is_active}
                    onChange={(e) => setEditForm({ ...editForm, is_active: e.target.checked })}
                  />{' '}
                  Aktif
                </label>
              </div>
              <div className="sm:col-span-2 flex justify-end gap-2 pt-2">
                <Button type="button" variant="secondary" size="sm" onClick={() => setEditTarget(null)}>
                  Batal
                </Button>
                <Button type="submit" size="sm" loading={savingEdit}>
                  Simpan Perubahan
                </Button>
              </div>
            </form>
          </Card>
        </div>
      )}
    </div>
  );
};
