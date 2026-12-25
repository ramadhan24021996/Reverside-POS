import React, { useEffect, useState, useCallback } from 'react';
import { Badge, Button, Card, Checkbox, NumberInput, Select, Spinner, TextInput, statusTone } from '../atoms';
import { FormField, NotificationBanner } from '../molecules';
import { apiFetch } from '../../lib/api';
import { formatDateTime } from '../../lib/format';
import type { OutletSettings, SmtpSettings } from '../../types';

// ─── Users & Roles ────────────────────────────────────────────
export const UsersRolesPage: React.FC = () => {
  const [users, setUsers] = useState<any[]>([]);
  const [roles, setRoles] = useState<any[]>([]);
  const [loading, setLoading] = useState(true);
  const [username, setUsername] = useState('');
  const [fullName, setFullName] = useState('');
  const [password, setPassword] = useState('');
  const [roleCode, setRoleCode] = useState('CASHIER');
  const [resetTarget, setResetTarget] = useState<any | null>(null);
  const [newPassword, setNewPassword] = useState('');
  const [roleTarget, setRoleTarget] = useState<any | null>(null);
  const [selectedRoles, setSelectedRoles] = useState<string[]>([]);
  const [notice, setNotice] = useState<{ type: 'success' | 'error'; message: string } | null>(null);

  const load = useCallback(async () => {
    try {
      const [u, r] = await Promise.all([apiFetch<any[]>('/users'), apiFetch<any[]>('/roles')]);
      setUsers(u);
      setRoles(r);
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message || 'Gagal memuat daftar user dan role.' });
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => { load(); }, [load]);

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await apiFetch('/users', {
        method: 'POST',
        body: JSON.stringify({ username, full_name: fullName, password, role_codes: [roleCode] }),
      });
      setUsername('');
      setFullName('');
      setPassword('');
      setNotice({ type: 'success', message: 'User baru dibuat.' });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const toggleActive = async (u: any) => {
    try {
      await apiFetch(`/users/${u.id}`, { method: 'PATCH', body: JSON.stringify({ is_active: !u.is_active }) });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleResetPassword = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!resetTarget) return;
    if (newPassword.length < 6) {
      setNotice({ type: 'error', message: 'Password baru minimal 6 karakter.' });
      return;
    }
    try {
      await apiFetch(`/users/${resetTarget.id}/reset-password`, {
        method: 'POST',
        body: JSON.stringify({ new_password: newPassword }),
      });
      setNotice({ type: 'success', message: `Password untuk "${resetTarget.username}" direset dan sesi lamanya dicabut.` });
      setResetTarget(null);
      setNewPassword('');
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message || 'Gagal mereset password.' });
    }
  };

  const toggleRolePick = (code: string) => {
    setSelectedRoles((prev) =>
      prev.includes(code) ? prev.filter((r) => r !== code) : [...prev, code],
    );
  };

  const handleSaveRoles = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!roleTarget) return;
    if (selectedRoles.length === 0) {
      setNotice({ type: 'error', message: 'Pilih minimal 1 role untuk pengguna.' });
      return;
    }
    try {
      await apiFetch(`/users/${roleTarget.id}/roles`, {
        method: 'PUT',
        body: JSON.stringify({ role_codes: selectedRoles }),
      });
      setNotice({ type: 'success', message: `Role untuk "${roleTarget.username}" berhasil diperbarui.` });
      setRoleTarget(null);
      setSelectedRoles([]);
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message || 'Gagal memperbarui role.' });
    }
  };

  if (loading) return <Spinner />;

  return (
    <div className="space-y-4">
      {notice && <NotificationBanner type={notice.type} message={notice.message} onClose={() => setNotice(null)} />}
      <Card className="p-4">
        <h2 className="text-sm font-bold mb-3">Tambah Pengguna Baru</h2>
        <form onSubmit={handleCreate} className="grid grid-cols-1 sm:grid-cols-5 gap-3 items-end">
          <FormField label="Username"><TextInput value={username} onChange={(e) => setUsername(e.target.value)} required /></FormField>
          <FormField label="Nama Lengkap"><TextInput value={fullName} onChange={(e) => setFullName(e.target.value)} required /></FormField>
          <FormField label="Password"><TextInput type="password" value={password} onChange={(e) => setPassword(e.target.value)} required /></FormField>
          <FormField label="Role">
            <Select value={roleCode} onChange={(e) => setRoleCode(e.target.value)}>
              {roles.map((r) => <option key={r.code} value={r.code}>{r.name}</option>)}
            </Select>
          </FormField>
          <Button type="submit">Buat User</Button>
        </form>
      </Card>
      <Card className="overflow-x-auto">
        <table className="w-full text-sm">
          <thead className="bg-stone-50 text-xs text-stone-500 uppercase border-b border-stone-200">
            <tr>
              <th className="px-4 py-3 text-left">Username</th>
              <th className="px-4 py-3 text-left">Nama</th>
              <th className="px-4 py-3 text-left">Role</th>
              <th className="px-4 py-3 text-left">Status</th>
              <th className="px-4 py-3 text-right">Aksi</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-stone-100">
            {users.map((u) => (
              <tr key={u.id}>
                <td className="px-4 py-3 font-mono text-xs">{u.username}</td>
                <td className="px-4 py-3 font-semibold">{u.full_name}</td>
                <td className="px-4 py-3">{u.roles.map((r: string) => <Badge key={r} tone="blue" className="mr-1">{r}</Badge>)}</td>
                <td className="px-4 py-3"><Badge tone={u.is_active ? 'green' : 'red'}>{u.is_active ? 'Aktif' : 'Nonaktif'}</Badge></td>
                <td className="px-4 py-3 text-right space-x-1 whitespace-nowrap">
                  <Button
                    size="sm"
                    variant="secondary"
                    onClick={() => {
                      setRoleTarget(u);
                      setSelectedRoles([...(u.roles || [])]);
                    }}
                  >
                    Ubah Role
                  </Button>
                  <Button
                    size="sm"
                    variant="secondary"
                    onClick={() => {
                      setResetTarget(u);
                      setNewPassword('');
                    }}
                  >
                    Reset Password
                  </Button>
                  <Button size="sm" variant={u.is_active ? 'danger' : 'success'} onClick={() => toggleActive(u)}>
                    {u.is_active ? 'Nonaktifkan' : 'Aktifkan'}
                  </Button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </Card>

      {resetTarget && (
        <div className="fixed inset-0 z-50 bg-black/50 flex items-center justify-center p-4">
          <form onSubmit={handleResetPassword} className="bg-white rounded-xl max-w-md w-full p-5 shadow-2xl space-y-4">
            <div>
              <h3 className="text-base font-bold text-stone-900">Reset Password Pengguna</h3>
              <p className="text-xs text-stone-500">{resetTarget.full_name} ({resetTarget.username})</p>
            </div>
            <FormField label="Password Baru (min. 6 karakter)">
              <TextInput
                type="password"
                minLength={6}
                value={newPassword}
                onChange={(e) => setNewPassword(e.target.value)}
                autoComplete="new-password"
                required
              />
            </FormField>
            <p className="text-xs text-amber-700">
              Semua sesi login aktif milik pengguna ini akan langsung dicabut.
            </p>
            <div className="flex justify-end gap-2">
              <Button type="button" variant="secondary" onClick={() => setResetTarget(null)}>Batal</Button>
              <Button type="submit" variant="primary">Simpan Password</Button>
            </div>
          </form>
        </div>
      )}

      {roleTarget && (
        <div className="fixed inset-0 z-50 bg-black/50 flex items-center justify-center p-4">
          <form onSubmit={handleSaveRoles} className="bg-white rounded-xl max-w-md w-full p-5 shadow-2xl space-y-4">
            <div>
              <h3 className="text-base font-bold text-stone-900">Ubah Role Pengguna</h3>
              <p className="text-xs text-stone-500">{roleTarget.full_name} ({roleTarget.username})</p>
            </div>
            <div className="space-y-2 max-h-64 overflow-y-auto border border-stone-200 rounded-lg p-3">
              {roles.map((r) => (
                <label key={r.code} className="flex items-center gap-2 text-sm cursor-pointer">
                  <Checkbox
                    checked={selectedRoles.includes(r.code)}
                    onChange={() => toggleRolePick(r.code)}
                  />
                  <span className="font-medium text-stone-800">{r.name}</span>
                  <span className="text-xs font-mono text-stone-400">({r.code})</span>
                </label>
              ))}
            </div>
            <div className="flex justify-end gap-2">
              <Button type="button" variant="secondary" onClick={() => setRoleTarget(null)}>Batal</Button>
              <Button type="submit" variant="primary">Simpan Role</Button>
            </div>
          </form>
        </div>
      )}
    </div>
  );
};

// ─── Audit Log ────────────────────────────────────────────────
export const AuditLogPage: React.FC = () => {
  const [logs, setLogs] = useState<any[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    apiFetch<any[]>('/audit-logs')
      .then(setLogs)
      .catch((e: any) => setError(e.message || 'Gagal memuat audit log.'))
      .finally(() => setLoading(false));
  }, []);

  if (loading) return <Spinner />;

  return (
    <div className="space-y-4">
      {error && <NotificationBanner type="error" message={error} onClose={() => setError(null)} />}
      <Card className="overflow-x-auto">
      <table className="w-full text-sm">
        <thead className="bg-stone-50 text-xs text-stone-500 uppercase border-b border-stone-200">
          <tr>
            <th className="px-4 py-3 text-left">Waktu</th>
            <th className="px-4 py-3 text-left">Aktor</th>
            <th className="px-4 py-3 text-left">Aksi</th>
            <th className="px-4 py-3 text-left">Resource</th>
            <th className="px-4 py-3 text-left">Outcome</th>
            <th className="px-4 py-3 text-left">Alasan</th>
          </tr>
        </thead>
        <tbody className="divide-y divide-stone-100">
          {logs.map((l) => (
            <tr key={l.id}>
              <td className="px-4 py-2.5 text-xs text-stone-500 whitespace-nowrap">{formatDateTime(l.created_at)}</td>
              <td className="px-4 py-2.5 font-mono text-xs">{l.actor_username || '-'}</td>
              <td className="px-4 py-2.5 font-semibold text-xs">{l.action}</td>
              <td className="px-4 py-2.5 text-xs text-stone-600">{l.resource_type}</td>
              <td className="px-4 py-2.5"><Badge tone={statusTone(l.outcome)}>{l.outcome}</Badge></td>
              <td className="px-4 py-2.5 text-xs text-stone-600">{l.reason || '-'}</td>
            </tr>
          ))}
        </tbody>
      </table>
      </Card>
    </div>
  );
};

// ─── Settings ─────────────────────────────────────────────────
const SmtpSettingsCard: React.FC = () => {
  const [smtp, setSmtp] = useState<SmtpSettings | null>(null);
  const [password, setPassword] = useState('');
  const [clearPassword, setClearPassword] = useState(false);
  const [testEmail, setTestEmail] = useState('');
  const [saving, setSaving] = useState(false);
  const [testing, setTesting] = useState(false);
  const [notice, setNotice] = useState<{ type: 'success' | 'error'; message: string } | null>(null);

  const loadSmtp = useCallback(async () => {
    try {
      const data = await apiFetch<SmtpSettings>('/settings/smtp');
      setSmtp(data);
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message || 'Gagal memuat konfigurasi SMTP.' });
    }
  }, []);

  useEffect(() => {
    loadSmtp();
  }, [loadSmtp]);

  const handleSaveSmtp = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!smtp) return;
    setSaving(true);
    setNotice(null);
    try {
      const res = await apiFetch<{ ok: boolean; has_password: boolean }>('/settings/smtp', {
        method: 'PUT',
        body: JSON.stringify({
          enabled: smtp.enabled,
          host: smtp.host,
          port: Number.isFinite(Number(smtp.port)) ? Number(smtp.port) : 587,
          tls_mode: smtp.tls_mode,
          username: smtp.username,
          password: password || undefined,
          clear_password: clearPassword,
          from_email: smtp.from_email,
          from_name: smtp.from_name,
        }),
      });
      setPassword('');
      setClearPassword(false);
      await loadSmtp();
      setNotice({
        type: 'success',
        message: `Konfigurasi Email SMTP disimpan (password tersimpan: ${res.has_password ? 'ya' : 'tidak'}).`,
      });
    } catch (err: any) {
      setNotice({ type: 'error', message: err.message || 'Gagal menyimpan konfigurasi SMTP.' });
    } finally {
      setSaving(false);
    }
  };

  const handleTestSmtp = async () => {
    if (!testEmail.trim()) {
      setNotice({ type: 'error', message: 'Masukkan alamat email tujuan tes.' });
      return;
    }
    setTesting(true);
    setNotice(null);
    try {
      const res = await apiFetch<{ ok: boolean; to_email: string; source: string }>('/settings/smtp/test', {
        method: 'POST',
        body: JSON.stringify({ to_email: testEmail.trim() }),
      });
      setNotice({
        type: 'success',
        message: `Email tes berhasil dikirim ke ${res.to_email} (sumber: ${res.source}).`,
      });
    } catch (err: any) {
      setNotice({ type: 'error', message: err.message || 'Tes kirim email gagal.' });
    } finally {
      setTesting(false);
    }
  };

  if (!smtp) {
    return (
      <Card className="p-5">
        {notice ? (
          <NotificationBanner type={notice.type} message={notice.message} onClose={() => setNotice(null)} />
        ) : (
          <Spinner />
        )}
      </Card>
    );
  }

  return (
    <form onSubmit={handleSaveSmtp} className="space-y-4">
      <Card className="p-5 space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h2 className="text-sm font-bold text-stone-900 dark:text-stone-100">Email SMTP (Native Rust / lettre)</h2>
            <p className="text-xs text-stone-500 mt-0.5">
              Untuk mengirim struk digital via email. Jika dinonaktifkan, sistem otomatis memakai fallback <code className="text-[11px]">SMTP_*</code> di <code className="text-[11px]">.env</code> bila tersedia.
            </p>
          </div>
          <Badge tone={smtp.effective_source === 'NONE' ? 'neutral' : 'green'}>
            Aktif: {smtp.effective_source}
          </Badge>
        </div>

        {notice && <NotificationBanner type={notice.type} message={notice.message} onClose={() => setNotice(null)} />}

        <div className="flex flex-wrap items-center gap-4">
          <label className="flex items-center gap-2 text-sm">
            <Checkbox
              checked={smtp.enabled}
              onChange={(e) => setSmtp({ ...smtp, enabled: e.target.checked })}
            />
            <span>Aktifkan SMTP dari Pengaturan Aplikasi</span>
          </label>
          {smtp.env_configured && (
            <Badge tone="blue">Fallback .env terdeteksi</Badge>
          )}
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-3 gap-4">
          <div className="sm:col-span-2">
            <FormField label="Host SMTP (mis. smtp.gmail.com)">
              <TextInput
                placeholder="smtp.gmail.com"
                value={smtp.host}
                onChange={(e) => setSmtp({ ...smtp, host: e.target.value })}
              />
            </FormField>
          </div>
          <FormField label="Port">
            <NumberInput
              min={1}
              max={65535}
              value={smtp.port}
              onChange={(e) => {
                const parsed = parseInt(e.target.value, 10);
                setSmtp({ ...smtp, port: Number.isNaN(parsed) ? 0 : parsed });
              }}
            />
          </FormField>
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
          <FormField label="Mode Enkripsi TLS">
            <Select
              value={smtp.tls_mode}
              onChange={(e) => setSmtp({ ...smtp, tls_mode: e.target.value as SmtpSettings['tls_mode'] })}
            >
              <option value="STARTTLS">STARTTLS (disarankan, port 587)</option>
              <option value="TLS">TLS / SSL Langsung (port 465)</option>
              <option value="NONE">NONE (tanpa TLS, relay internal saja)</option>
            </Select>
          </FormField>
          <FormField label="Nama Pengirim (From Name)">
            <TextInput
              placeholder="Reverside POS"
              value={smtp.from_name}
              onChange={(e) => setSmtp({ ...smtp, from_name: e.target.value })}
            />
          </FormField>
          <FormField label="Email Pengirim (From Email)">
            <TextInput
              type="email"
              placeholder="noreply@tokoanda.com"
              value={smtp.from_email}
              onChange={(e) => setSmtp({ ...smtp, from_email: e.target.value })}
            />
          </FormField>
          <FormField label="Username SMTP (opsional)">
            <TextInput
              placeholder="email@gmail.com"
              value={smtp.username}
              onChange={(e) => setSmtp({ ...smtp, username: e.target.value })}
            />
          </FormField>
        </div>

        <div className="space-y-2">
          <FormField
            label={`Password / App Password SMTP ${smtp.has_password ? '(sudah tersimpan — kosongkan untuk mempertahankan)' : ''}`}
          >
            <TextInput
              type="password"
              autoComplete="new-password"
              placeholder={smtp.has_password ? '••••••••••••' : 'Masukkan App Password'}
              value={password}
              onChange={(e) => {
                setPassword(e.target.value);
                if (e.target.value) setClearPassword(false);
              }}
            />
          </FormField>
          {smtp.has_password && (
            <label className="flex items-center gap-2 text-xs text-stone-600 dark:text-stone-400">
              <Checkbox
                checked={clearPassword}
                onChange={(e) => {
                  setClearPassword(e.target.checked);
                  if (e.target.checked) setPassword('');
                }}
              />
              <span>Hapus password SMTP tersimpan</span>
            </label>
          )}
        </div>

        <div className="flex justify-end">
          <Button type="submit" disabled={saving}>
            {saving ? 'Menyimpan...' : 'Simpan Pengaturan SMTP'}
          </Button>
        </div>

        <div className="pt-4 border-t border-stone-200 dark:border-stone-700 space-y-2">
          <p className="text-xs font-semibold text-stone-700 dark:text-stone-300">Tes Kirim Email</p>
          <div className="flex flex-col sm:flex-row gap-2">
            <div className="flex-1">
              <TextInput
                type="email"
                placeholder="tujuan.tes@email.com"
                value={testEmail}
                onChange={(e) => setTestEmail(e.target.value)}
              />
            </div>
            <Button type="button" variant="secondary" disabled={testing} onClick={handleTestSmtp}>
              {testing ? 'Mengirim...' : 'Kirim Email Tes'}
            </Button>
          </div>
          <p className="text-[11px] text-stone-500">
            Simpan perubahan SMTP terlebih dahulu sebelum menekan tombol tes.
          </p>
        </div>
      </Card>
    </form>
  );
};

export const SettingsPage: React.FC = () => {
  const [form, setForm] = useState<OutletSettings | null>(null);
  const [loading, setLoading] = useState(true);
  const [notice, setNotice] = useState<{ type: 'success' | 'error'; message: string } | null>(null);

  useEffect(() => {
    apiFetch<OutletSettings>('/settings')
      .then(setForm)
      .catch((e: any) => setNotice({ type: 'error', message: e.message || 'Gagal memuat pengaturan outlet.' }))
      .finally(() => setLoading(false));
  }, []);

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!form) return;
    try {
      await apiFetch('/settings', {
        method: 'PUT',
        body: JSON.stringify({
          outlet_name: form.outlet_name,
          outlet_address: form.outlet_address,
          outlet_phone: form.outlet_phone,
          tax_enabled: form.tax_enabled,
          tax_rate: form.tax_rate,
          service_charge_enabled: form.service_charge_enabled,
          service_charge_rate: form.service_charge_rate,
          stock_deduction_trigger: form.stock_deduction_trigger,
          negative_stock_policy: form.negative_stock_policy,
          receipt_footer: form.receipt_footer,
        }),
      });
      window.dispatchEvent(
        new CustomEvent('pos:outlet-updated', {
          detail: {
            outlet_name: form.outlet_name,
            outlet_phone: form.outlet_phone || '',
          },
        })
      );
      setNotice({ type: 'success', message: 'Pengaturan outlet berhasil disimpan.' });
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  if (loading) return <Spinner />;
  if (!form) {
    return (
      <div className="space-y-4">
        {notice && <NotificationBanner type={notice.type} message={notice.message} onClose={() => setNotice(null)} />}
      </div>
    );
  }

  return (
    <div className="max-w-2xl space-y-6">
      <form onSubmit={handleSave} className="space-y-4">
        {notice && <NotificationBanner type={notice.type} message={notice.message} onClose={() => setNotice(null)} />}
        <Card className="p-5 space-y-4">
          <h2 className="text-sm font-bold text-stone-900">Identitas Outlet</h2>
          <FormField label="Nama Outlet"><TextInput value={form.outlet_name} onChange={(e) => setForm({ ...form, outlet_name: e.target.value })} /></FormField>
          <FormField label="Alamat"><TextInput value={form.outlet_address || ''} onChange={(e) => setForm({ ...form, outlet_address: e.target.value })} /></FormField>
          <FormField label="Telepon"><TextInput value={form.outlet_phone || ''} onChange={(e) => setForm({ ...form, outlet_phone: e.target.value })} /></FormField>
          <FormField label="Footer Struk"><TextInput value={form.receipt_footer || ''} onChange={(e) => setForm({ ...form, receipt_footer: e.target.value })} /></FormField>
        </Card>

        <Card className="p-5 space-y-4">
          <h2 className="text-sm font-bold text-stone-900">Pajak, Service Charge &amp; Inventori (Keputusan PRD §19)</h2>
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <div className="space-y-2">
              <label className="flex items-center gap-2 text-sm">
                <Checkbox checked={form.tax_enabled} onChange={(e) => setForm({ ...form, tax_enabled: e.target.checked })} />
                <span>Aktifkan PPN</span>
              </label>
              <FormField label="Tarif PPN (desimal, contoh 0.11 = 11%)">
                <NumberInput step="0.01" value={form.tax_rate} onChange={(e) => setForm({ ...form, tax_rate: e.target.value })} />
              </FormField>
            </div>
            <div className="space-y-2">
              <label className="flex items-center gap-2 text-sm">
                <Checkbox checked={form.service_charge_enabled} onChange={(e) => setForm({ ...form, service_charge_enabled: e.target.checked })} />
                <span>Aktifkan Service Charge</span>
              </label>
              <FormField label="Tarif Service (contoh 0.05 = 5%)">
                <NumberInput step="0.01" value={form.service_charge_rate} onChange={(e) => setForm({ ...form, service_charge_rate: e.target.value })} />
              </FormField>
            </div>
            <FormField label="Trigger Potong Stok Resep">
              <Select value={form.stock_deduction_trigger} onChange={(e) => setForm({ ...form, stock_deduction_trigger: e.target.value as any })}>
                <option value="PAYMENT_SUCCEEDED">PAYMENT_SUCCEEDED (Saat lunas)</option>
                <option value="ORDER_SUBMITTED">ORDER_SUBMITTED (Saat order dikirim)</option>
              </Select>
            </FormField>
            <FormField label="Kebijakan Stok Negatif">
              <Select value={form.negative_stock_policy} onChange={(e) => setForm({ ...form, negative_stock_policy: e.target.value as any })}>
                <option value="WARN">WARN (Peringatan)</option>
                <option value="BLOCK">BLOCK (Blokir transaksi)</option>
                <option value="ALLOW">ALLOW (Izinkan tanpa peringatan)</option>
              </Select>
            </FormField>
          </div>
          <div className="pt-2">
            <Badge tone="amber">Mode Payment Provider: {form.payment_provider_mode} (Non-Live Sandbox)</Badge>
          </div>
          <div className="flex justify-end">
            <Button type="submit">Simpan Pengaturan</Button>
          </div>
        </Card>
      </form>

      <SmtpSettingsCard />
    </div>
  );
};
