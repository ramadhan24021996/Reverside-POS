import React, { useCallback, useEffect, useState } from 'react';
import { Server } from 'lucide-react';
import { AuthenticationTemplate } from '../templates';
import { Button, Spinner, TextInput } from '../atoms';
import { FormField, NotificationBanner } from '../molecules';
import { useAuth } from '../../hooks/useAuth';
import { apiFetch, getApiBaseUrl, getLanFallbackUrl, setApiBaseUrl, setLanFallbackUrl } from '../../lib/api';
import {
  getLocalServerStatus,
  restartLocalServer,
  saveDesktopServerMode,
  type LocalServerStatus,
} from '../../lib/desktop';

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

  // Server URL / local bundled server configuration (Desktop .exe/.msi)
  const [localServer, setLocalServer] = useState<LocalServerStatus | null>(null);
  const [desktopMode, setDesktopMode] = useState<'local' | 'remote'>('local');
  const [allowLan, setAllowLan] = useState(false);
  const [showServerConfig, setShowServerConfig] = useState(false);
  const [serverUrlInput, setServerUrlInput] = useState(() => getApiBaseUrl());
  const [lanFallbackInput, setLanFallbackInput] = useState(() => getLanFallbackUrl());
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
    let active = true;
    let pollTimer: number | undefined;

    const bootstrap = async () => {
      const st = await getLocalServerStatus();
      if (!active) return;

      if (!st || !st.available) {
        if (st) setLocalServer(st);
        await checkSetupStatus();
        return;
      }

      setLocalServer(st);
      setDesktopMode(st.mode);
      setAllowLan(st.allow_lan);

      if (st.mode === 'remote') {
        if (st.api_url) setApiBaseUrl(st.api_url);
        await checkSetupStatus();
        return;
      }

      if (st.state === 'ready') {
        setApiBaseUrl(st.api_url || `http://127.0.0.1:${st.backend_port}`);
        await checkSetupStatus();
        return;
      }

      if (st.state === 'error') {
        setCheckingSetup(false);
        return;
      }

      // Still initializing/starting bundled PostgreSQL + pos-backend
      pollTimer = window.setTimeout(bootstrap, 600);
    };

    bootstrap();
    return () => {
      active = false;
      if (pollTimer) window.clearTimeout(pollTimer);
    };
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

  const waitForLocalReady = useCallback(async () => {
    for (let i = 0; i < 60; i++) {
      const st = await getLocalServerStatus();
      if (!st) break;
      setLocalServer(st);
      if (st.state === 'ready') {
        setApiBaseUrl(st.api_url || `http://127.0.0.1:${st.backend_port}`);
        await checkSetupStatus();
        return;
      }
      if (st.state === 'error' || st.state === 'remote') {
        return;
      }
      await new Promise((r) => window.setTimeout(r, 600));
    }
    setLocalServer((prev) =>
      prev
        ? {
            ...prev,
            state: 'error',
            message: 'Server lokal belum siap dalam 36 detik. Periksa log di folder data aplikasi lalu coba lagi.',
          }
        : prev
    );
  }, [checkSetupStatus]);

  const handleSaveServer = async () => {
    setServerStatus(null);
    const needsRemoteUrl = !localServer?.available || desktopMode === 'remote';
    let normalized = '';
    if (needsRemoteUrl) {
      try {
        normalized = normalizeServerUrl(serverUrlInput);
      } catch (err: any) {
        setServerStatus({ type: 'error', message: err.message });
        return;
      }
    }

    if (localServer?.available) {
      try {
        if (desktopMode === 'remote' && !normalized) {
          setServerStatus({ type: 'error', message: 'Alamat server API wajib diisi untuk mode Klien.' });
          return;
        }
        const next = await saveDesktopServerMode(desktopMode, normalized, allowLan);
        setLocalServer(next);
        setShowServerConfig(false);
        setError(null);
        if (desktopMode === 'remote') {
          setApiBaseUrl(normalized);
          setServerUrlInput(normalized);
          await checkSetupStatus();
        } else {
          setCheckingSetup(true);
          await waitForLocalReady();
          setCheckingSetup(false);
        }
      } catch (err: any) {
        setServerStatus({ type: 'error', message: err?.message || 'Gagal menyimpan mode server.' });
      }
      return;
    }

    const normalizedLan = lanFallbackInput.trim().replace(/\/+$/, '');
    if (normalizedLan && !/^https?:\/\/.+/.test(normalizedLan)) {
      setServerStatus({ type: 'error', message: 'URL cadangan LAN harus diawali http:// atau https://' });
      return;
    }
    setLanFallbackUrl(normalizedLan || null);
    setLanFallbackInput(normalizedLan);

    setApiBaseUrl(normalized || null);
    setServerUrlInput(normalized);
    setShowServerConfig(false);
    setError(null);
    await checkSetupStatus();
  };

  const renderServerConfigSection = () => {
    const activeBase = getApiBaseUrl();
    const isBundled = Boolean(localServer?.available);
    return (
      <div className="mt-5 pt-4 border-t border-stone-200 dark:border-stone-700">
        <button
          type="button"
          onClick={() => {
            if (localServer?.available) {
              setServerUrlInput(localServer.mode === 'remote' ? localServer.api_url || '' : '');
              setDesktopMode(localServer.mode);
              setAllowLan(localServer.allow_lan);
            } else {
              setServerUrlInput(getApiBaseUrl());
            }
            setServerStatus(null);
            setShowServerConfig((v) => !v);
          }}
          className="w-full flex items-center justify-center gap-1.5 text-xs text-stone-500 hover:text-amber-700 transition-colors"
        >
          <Server className="w-3.5 h-3.5" />
          <span>
            {isBundled && localServer?.mode === 'local'
              ? `Server Lokal${localServer.allow_lan ? ' (LAN/NetBird Aktif)' : ''} · Port ${localServer.backend_port}`
              : activeBase
                ? `Server: ${activeBase}`
                : 'Pengaturan Server (Opsional)'}
          </span>
        </button>

        {showServerConfig && (
          <div className="mt-3 p-3 rounded-lg bg-stone-50 dark:bg-stone-800/60 border border-stone-200 dark:border-stone-700 space-y-2.5">
            {isBundled && (
              <div className="space-y-2 pb-2 border-b border-stone-200 dark:border-stone-700">
                <p className="text-xs font-semibold text-stone-700 dark:text-stone-200">Mode Operasi</p>
                <div className="grid grid-cols-2 gap-2">
                  <button
                    type="button"
                    onClick={() => setDesktopMode('local')}
                    className={`px-2.5 py-2 rounded-lg text-xs font-medium border transition-colors ${
                      desktopMode === 'local'
                        ? 'bg-amber-600 text-white border-amber-600'
                        : 'bg-white dark:bg-stone-900 text-stone-700 dark:text-stone-300 border-stone-300 dark:border-stone-600'
                    }`}
                  >
                    Server Lokal (PC Ini)
                  </button>
                  <button
                    type="button"
                    onClick={() => setDesktopMode('remote')}
                    className={`px-2.5 py-2 rounded-lg text-xs font-medium border transition-colors ${
                      desktopMode === 'remote'
                        ? 'bg-amber-600 text-white border-amber-600'
                        : 'bg-white dark:bg-stone-900 text-stone-700 dark:text-stone-300 border-stone-300 dark:border-stone-600'
                    }`}
                  >
                    Klien (Server Lain)
                  </button>
                </div>
                {desktopMode === 'local' && (
                  <label className="flex items-start gap-2 text-[11px] text-stone-600 dark:text-stone-300 pt-1">
                    <input
                      type="checkbox"
                      checked={allowLan}
                      onChange={(e) => setAllowLan(e.target.checked)}
                      className="mt-0.5 rounded border-stone-300 text-amber-600 focus:ring-amber-500"
                    />
                    <span>
                      Izinkan akses dari PC kasir lain (LAN / NetBird). Pastikan port{' '}
                      {localServer?.backend_port || 8080} diizinkan di Windows Firewall.
                    </span>
                  </label>
                )}
              </div>
            )}

            {(!isBundled || desktopMode === 'remote') && (
              <>
                <FormField label="Alamat Server API">
                  <TextInput
                    value={serverUrlInput}
                    onChange={(e) => setServerUrlInput(e.target.value)}
                    placeholder="https://pos.namatoko.com"
                    autoComplete="off"
                  />
                </FormField>
                <FormField label="URL Cadangan LAN (otomatis jika domain/internet putus)">
                  <TextInput
                    value={lanFallbackInput}
                    onChange={(e) => setLanFallbackInput(e.target.value)}
                    placeholder="http://100.100.10.95:8080"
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
              </>
            )}

            {serverStatus && (
              <NotificationBanner
                type={serverStatus.type}
                message={serverStatus.message}
                onClose={() => setServerStatus(null)}
              />
            )}
            <div className="flex flex-wrap gap-2">
              {(!isBundled || desktopMode === 'remote') && (
                <Button type="button" size="sm" variant="secondary" loading={testingServer} onClick={handleTestServer}>
                  Tes Koneksi
                </Button>
              )}
              <Button type="button" size="sm" onClick={handleSaveServer}>
                Simpan
              </Button>
              {!isBundled && activeBase && (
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

  if (
    localServer?.available &&
    localServer.mode === 'local' &&
    localServer.state === 'error'
  ) {
    return (
      <AuthenticationTemplate>
        <div className="space-y-4">
          <NotificationBanner type="error" message={localServer.message} />
          <div className="flex justify-center">
            <Button
              type="button"
              onClick={async () => {
                try {
                  const st = await restartLocalServer();
                  setLocalServer(st);
                  setCheckingSetup(true);
                  await waitForLocalReady();
                } catch (err: any) {
                  setLocalServer((prev) =>
                    prev ? { ...prev, message: err?.message || 'Gagal memulai ulang server lokal.' } : prev
                  );
                } finally {
                  setCheckingSetup(false);
                }
              }}
            >
              Coba Lagi
            </Button>
          </div>
          {renderServerConfigSection()}
        </div>
      </AuthenticationTemplate>
    );
  }

  if (checkingSetup) {
    const isStartingLocal =
      localServer?.available &&
      localServer.mode === 'local' &&
      ['idle', 'initializing_db', 'starting_db', 'starting_backend'].includes(localServer.state);
    return (
      <AuthenticationTemplate>
        <div className="py-8 flex flex-col items-center justify-center gap-3 text-center">
          <Spinner />
          {isStartingLocal && (
            <div className="space-y-1">
              <p className="text-sm font-semibold text-stone-800 dark:text-stone-100">
                {localServer?.message || 'Menyiapkan server lokal...'}
              </p>
              <p className="text-xs text-stone-500 dark:text-stone-400">
                Hanya membutuhkan beberapa detik pada pembukaan pertama.
              </p>
            </div>
          )}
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
