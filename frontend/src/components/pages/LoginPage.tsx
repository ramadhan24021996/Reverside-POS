import React, { useCallback, useEffect, useState } from 'react';
import { Server } from 'lucide-react';
import { AuthenticationTemplate } from '../templates';
import { Button, Spinner, TextInput } from '../atoms';
import { FormField, NotificationBanner } from '../molecules';
import { useAuth } from '../../hooks/useAuth';
import { apiFetch, getApiBaseUrl, setApiBaseUrl } from '../../lib/api';

const DEMO_ACCOUNTS = [
  { label: 'Admin', username: 'admin' },
  { label: 'Manager', username: 'manager' },
  { label: 'Kasir', username: 'kasir' },
  { label: 'Pelayan', username: 'waiter' },
  { label: 'Dapur', username: 'kitchen' },
  { label: 'Bar', username: 'bar' },
  { label: 'Inventori', username: 'inventory' },
];

export const LoginPage: React.FC = () => {
  const { login, completeSetup } = useAuth();
  const showDemo = import.meta.env.VITE_SHOW_DEMO_ACCOUNTS === 'true' || import.meta.env.DEV;
  const [checkingSetup, setCheckingSetup] = useState(true);
  const [needsSetup, setNeedsSetup] = useState(false);

  // Login state
  const [username, setUsername] = useState(showDemo ? 'admin' : '');
  const [password, setPassword] = useState(showDemo ? 'demo1234' : '');

  // First-run setup state
  const [outletName, setOutletName] = useState('');
  const [outletAddress, setOutletAddress] = useState('');
  const [outletPhone, setOutletPhone] = useState('');
  const [setupUsername, setSetupUsername] = useState('');
  const [setupFullName, setSetupFullName] = useState('');
  const [setupEmail, setSetupEmail] = useState('');
  const [setupPassword, setSetupPassword] = useState('');
  const [setupPasswordConfirm, setSetupPasswordConfirm] = useState('');

  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  // Server URL configuration (useful for Desktop .exe/.msi connecting to VPS/LAN)
  const [showServerConfig, setShowServerConfig] = useState(false);
  const [serverUrlInput, setServerUrlInput] = useState(() => getApiBaseUrl());
  const [serverStatus, setServerStatus] = useState<{ type: 'success' | 'error'; message: string } | null>(null);
  const [testingServer, setTestingServer] = useState(false);

  const checkSetupStatus = useCallback(async () => {
    setCheckingSetup(true);
    try {
      const res = await apiFetch<{ needs_setup: boolean }>('/auth/setup-status');
      setNeedsSetup(Boolean(res?.needs_setup));
    } catch {
      // Fallback smoothly to normal login if backend is unreachable or older version
      setNeedsSetup(false);
    } finally {
      setCheckingSetup(false);
    }
  }, []);

  useEffect(() => {
    checkSetupStatus();
  }, [checkSetupStatus]);

  const normalizeServerUrl = (raw: string): string => {
    const trimmed = raw.trim().replace(/\/+$/, '');
    if (!trimmed) return '';
    if (!/^https?:\/\//i.test(trimmed)) {
      throw new Error('Alamat server harus diawali https:// atau http://');
    }
    return trimmed;
  };

  const handleTestServer = async () => {
    setServerStatus(null);
    let target = '';
    try {
      target = normalizeServerUrl(serverUrlInput);
    } catch (err: any) {
      setServerStatus({ type: 'error', message: err.message });
      return;
    }
    setTestingServer(true);
    const controller = new AbortController();
    const timer = window.setTimeout(() => controller.abort(), 8000);
    try {
      const res = await fetch(`${target}/health`, { signal: controller.signal });
      if (!res.ok) {
        throw new Error(`Server merespons HTTP ${res.status}`);
      }
      setServerStatus({
        type: 'success',
        message: target ? `Terhubung ke ${target}` : 'Terhubung ke server saat ini (default).',
      });
    } catch (err: any) {
      setServerStatus({
        type: 'error',
        message:
          err?.name === 'AbortError'
            ? 'Koneksi timeout (8 detik). Periksa alamat server atau jaringan.'
            : `Tidak dapat terhubung: ${err?.message || 'periksa alamat server'}`,
      });
    } finally {
      window.clearTimeout(timer);
      setTestingServer(false);
    }
  };

  const handleSaveServer = async () => {
    setServerStatus(null);
    let normalized = '';
    try {
      normalized = normalizeServerUrl(serverUrlInput);
    } catch (err: any) {
      setServerStatus({ type: 'error', message: err.message });
      return;
    }
    setApiBaseUrl(normalized || null);
    setServerUrlInput(normalized);
    setShowServerConfig(false);
    setError(null);
    await checkSetupStatus();
  };

  const renderServerConfigSection = () => {
    const activeBase = getApiBaseUrl();
    return (
      <div className="mt-5 pt-4 border-t border-stone-200">
        <button
          type="button"
          onClick={() => {
            setServerUrlInput(getApiBaseUrl());
            setServerStatus(null);
            setShowServerConfig((v) => !v);
          }}
          className="w-full flex items-center justify-center gap-1.5 text-xs text-stone-500 hover:text-amber-700 transition-colors"
        >
          <Server className="w-3.5 h-3.5" />
          <span>{activeBase ? `Server: ${activeBase}` : 'Pengaturan Server (Opsional)'}</span>
        </button>

        {showServerConfig && (
          <div className="mt-3 p-3 rounded-lg bg-stone-50 border border-stone-200 space-y-2.5">
            <FormField label="Alamat Server API">
              <TextInput
                value={serverUrlInput}
                onChange={(e) => setServerUrlInput(e.target.value)}
                placeholder="https://pos.namatoko.com"
                autoComplete="off"
              />
            </FormField>
            <p className="text-[11px] text-stone-500 dark:text-stone-400">
              Kosongkan untuk memakai alamat default bawaan. Untuk online gunakan{' '}
              <code className="bg-stone-200 dark:bg-stone-700 text-stone-800 dark:text-stone-100 px-1 rounded">
                https://
              </code>
              .
            </p>
            {serverStatus && (
              <NotificationBanner
                type={serverStatus.type}
                message={serverStatus.message}
                onClose={() => setServerStatus(null)}
              />
            )}
            <div className="flex flex-wrap gap-2">
              <Button type="button" size="sm" variant="secondary" loading={testingServer} onClick={handleTestServer}>
                Tes Koneksi
              </Button>
              <Button type="button" size="sm" onClick={handleSaveServer}>
                Simpan
              </Button>
              {activeBase && (
                <Button
                  type="button"
                  size="sm"
                  variant="ghost"
                  onClick={async () => {
                    setApiBaseUrl(null);
                    setServerUrlInput('');
                    setShowServerConfig(false);
                    await checkSetupStatus();
                  }}
                >
                  Reset Default
                </Button>
              )}
            </div>
          </div>
        )}
      </div>
    );
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setLoading(true);
    try {
      await login(username, password);
    } catch (err: any) {
      setError(err.message || 'Gagal masuk');
    } finally {
      setLoading(false);
    }
  };

  const handleSetupSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);

    if (setupPassword.length < 8) {
      setError('Password minimal 8 karakter');
      return;
    }
    if (setupPassword !== setupPasswordConfirm) {
      setError('Konfirmasi password tidak cocok dengan password');
      return;
    }

    setLoading(true);
    try {
      await completeSetup({
        outlet_name: outletName,
        outlet_address: outletAddress || undefined,
        outlet_phone: outletPhone || undefined,
        username: setupUsername,
        full_name: setupFullName,
        email: setupEmail || undefined,
        password: setupPassword,
        password_confirm: setupPasswordConfirm,
      });
    } catch (err: any) {
      setError(err.message || 'Gagal menyelesaikan setup awal');
    } finally {
      setLoading(false);
    }
  };

  if (checkingSetup) {
    return (
      <AuthenticationTemplate>
        <div className="py-8 flex justify-center">
          <Spinner />
        </div>
      </AuthenticationTemplate>
    );
  }

  if (needsSetup) {
    return (
      <AuthenticationTemplate>
        <div className="mb-4 text-center">
          <h2 className="text-base font-bold text-stone-900">Setup Awal Reverside POS</h2>
          <p className="text-xs text-stone-500 mt-1">
            Buat profil outlet dan akun Super Admin pertama. Setelah selesai, halaman ini otomatis terkunci.
          </p>
        </div>
        <form onSubmit={handleSetupSubmit} className="space-y-3">
          {error && <NotificationBanner type="error" message={error} onClose={() => setError(null)} />}
          <div className="pt-1 pb-1 border-b border-stone-200">
            <p className="text-[11px] font-semibold uppercase tracking-wide text-stone-500">
              Identitas Toko / Outlet
            </p>
          </div>
          <FormField label="Nama Toko / Outlet">
            <TextInput
              value={outletName}
              onChange={(e) => setOutletName(e.target.value)}
              placeholder="Contoh: Kedai Kopi Nusantara"
              required
            />
          </FormField>
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <FormField label="No. Telepon (opsional)">
              <TextInput
                value={outletPhone}
                onChange={(e) => setOutletPhone(e.target.value)}
                placeholder="0812xxxxxxxx"
              />
            </FormField>
            <FormField label="Alamat (opsional)">
              <TextInput
                value={outletAddress}
                onChange={(e) => setOutletAddress(e.target.value)}
                placeholder="Jl. Merdeka No. 1"
              />
            </FormField>
          </div>
          <div className="pt-2 pb-1 border-b border-stone-200">
            <p className="text-[11px] font-semibold uppercase tracking-wide text-stone-500">
              Akun Owner / Super Admin Pertama
            </p>
          </div>
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <FormField label="Username">
              <TextInput
                value={setupUsername}
                onChange={(e) => setSetupUsername(e.target.value)}
                placeholder="admin"
                autoComplete="username"
                required
              />
            </FormField>
            <FormField label="Nama Lengkap">
              <TextInput
                value={setupFullName}
                onChange={(e) => setSetupFullName(e.target.value)}
                placeholder="Nama Pemilik"
                required
              />
            </FormField>
          </div>
          <FormField label="Email (opsional)">
            <TextInput
              type="email"
              value={setupEmail}
              onChange={(e) => setSetupEmail(e.target.value)}
              placeholder="owner@tokoanda.com"
              autoComplete="email"
            />
          </FormField>
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <FormField label="Password (min. 8)">
              <TextInput
                type="password"
                value={setupPassword}
                onChange={(e) => setSetupPassword(e.target.value)}
                autoComplete="new-password"
                minLength={8}
                required
              />
            </FormField>
            <FormField label="Konfirmasi Password">
              <TextInput
                type="password"
                value={setupPasswordConfirm}
                onChange={(e) => setSetupPasswordConfirm(e.target.value)}
                autoComplete="new-password"
                minLength={8}
                required
              />
            </FormField>
          </div>
          <Button type="submit" loading={loading} className="w-full" size="lg">
            Simpan &amp; Masuk ke Sistem
          </Button>
        </form>
        {renderServerConfigSection()}
      </AuthenticationTemplate>
    );
  }

  return (
    <AuthenticationTemplate>
      <form onSubmit={handleSubmit} className="space-y-4">
        {error && <NotificationBanner type="error" message={error} onClose={() => setError(null)} />}
        <FormField label="Username">
          <TextInput
            value={username}
            onChange={(e) => setUsername(e.target.value)}
            autoComplete="username"
            required
          />
        </FormField>
        <FormField label="Password">
          <TextInput
            type="password"
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            autoComplete="current-password"
            required
          />
        </FormField>
        <Button type="submit" loading={loading} className="w-full" size="lg">
          Masuk ke Sistem
        </Button>
      </form>
      {showDemo && (
        <div className="mt-6 pt-5 border-t border-stone-200">
          <p className="text-[11px] font-medium text-stone-500 text-center mb-2">
            Akun demo development (password: <code className="bg-stone-100 px-1 rounded">demo1234</code>)
          </p>
          <div className="flex flex-wrap justify-center gap-1.5">
            {DEMO_ACCOUNTS.map((acc) => (
              <button
                key={acc.username}
                type="button"
                onClick={() => {
                  setUsername(acc.username);
                  setPassword('demo1234');
                }}
                className="text-[11px] px-2.5 py-1 rounded-full bg-stone-100 hover:bg-amber-100 text-stone-700 hover:text-amber-900 transition-colors"
              >
                {acc.label}
              </button>
            ))}
          </div>
        </div>
      )}
      {renderServerConfigSection()}
    </AuthenticationTemplate>
  );
};
