import React, { useEffect, useState } from 'react';
import { DownloadCloud, RefreshCw, X } from 'lucide-react';

interface UpdateMetadata {
  rid: number;
  currentVersion: string;
  version: string;
  date?: string;
  body?: string;
}

interface TauriInternals {
  invoke: <T = any>(cmd: string, args?: Record<string, any>) => Promise<T>;
}

function getTauriInternals(): TauriInternals | null {
  if (typeof window === 'undefined') return null;
  const internals = (window as any).__TAURI_INTERNALS__ as TauriInternals | undefined;
  return internals && typeof internals.invoke === 'function' ? internals : null;
}

export const UpdateBanner: React.FC = () => {
  const [update, setUpdate] = useState<UpdateMetadata | null>(null);
  const [installing, setInstalling] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [dismissed, setDismissed] = useState(false);

  useEffect(() => {
    const tauri = getTauriInternals();
    if (!tauri) return;

    let cancelled = false;
    const check = async () => {
      try {
        const res = await tauri.invoke<UpdateMetadata | null>('plugin:updater|check');
        if (!cancelled && res && res.version) {
          setUpdate(res);
          setDismissed(false);
        }
      } catch {
        // Ignore silently when offline or update server/pubkey is not configured yet
      }
    };

    check();
    const timer = window.setInterval(check, 60 * 60 * 1000); // check hourly
    return () => {
      cancelled = true;
      window.clearInterval(timer);
    };
  }, []);

  if (!update || dismissed) return null;

  const handleInstall = async () => {
    const tauri = getTauriInternals();
    if (!tauri) return;
    setInstalling(true);
    setError(null);
    try {
      await tauri.invoke('plugin:updater|download_and_install', { rid: update.rid });
      await tauri.invoke('plugin:process|restart');
    } catch (e: any) {
      setError(e?.message || 'Gagal mengunduh update. Coba lagi nanti.');
      setInstalling(false);
    }
  };

  return (
    <div
      role="status"
      className="fixed bottom-4 right-4 z-50 w-full max-w-sm rounded-xl border border-amber-300 bg-white p-4 shadow-2xl dark:border-amber-700 dark:bg-stone-900"
    >
      <div className="flex items-start gap-3">
        <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg bg-amber-100 text-amber-700 dark:bg-amber-900/40 dark:text-amber-300">
          <DownloadCloud className="h-5 w-5" />
        </div>
        <div className="min-w-0 flex-1">
          <p className="text-sm font-bold text-stone-900 dark:text-stone-100">
            Update Tersedia (v{update.version})
          </p>
          <p className="mt-0.5 text-xs text-stone-600 dark:text-stone-300">
            Versi terpasang: v{update.currentVersion}
            {update.body ? ` · ${update.body}` : ''}
          </p>
          {error && <p className="mt-1.5 text-xs font-medium text-red-600">{error}</p>}
          <div className="mt-3 flex items-center gap-2">
            <button
              type="button"
              disabled={installing}
              onClick={handleInstall}
              className="inline-flex items-center gap-1.5 rounded-lg bg-amber-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-amber-700 disabled:opacity-60"
            >
              {installing && <RefreshCw className="h-3.5 w-3.5 animate-spin" />}
              {installing ? 'Mengunduh & Memasang...' : 'Perbarui & Restart'}
            </button>
            {!installing && (
              <button
                type="button"
                onClick={() => setDismissed(true)}
                className="rounded-lg px-2.5 py-1.5 text-xs font-medium text-stone-600 hover:bg-stone-100 dark:text-stone-300 dark:hover:bg-stone-800"
              >
                Nanti
              </button>
            )}
          </div>
        </div>
        {!installing && (
          <button
            type="button"
            aria-label="Tutup notifikasi update"
            onClick={() => setDismissed(true)}
            className="text-stone-400 hover:text-stone-700 dark:hover:text-stone-200"
          >
            <X className="h-4 w-4" />
          </button>
        )}
      </div>
    </div>
  );
};
