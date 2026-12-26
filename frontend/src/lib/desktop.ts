export interface LocalServerStatus {
  available: boolean;
  mode: 'local' | 'remote';
  state:
    | 'idle'
    | 'initializing_db'
    | 'starting_db'
    | 'starting_backend'
    | 'ready'
    | 'remote'
    | 'error';
  message: string;
  api_url: string;
  allow_lan: boolean;
  backend_port: number;
  pg_port: number;
  data_dir: string;
}

type TauriInvoke = <T = unknown>(cmd: string, args?: Record<string, unknown>) => Promise<T>;

function getTauriInvoke(): TauriInvoke | null {
  if (typeof window === 'undefined') return null;
  const w = window as any;
  if (typeof w.__TAURI_INTERNALS__?.invoke === 'function') {
    return w.__TAURI_INTERNALS__.invoke as TauriInvoke;
  }
  return null;
}

export function isTauriDesktop(): boolean {
  return getTauriInvoke() !== null;
}

export async function getLocalServerStatus(): Promise<LocalServerStatus | null> {
  const invoke = getTauriInvoke();
  if (!invoke) return null;
  try {
    return await invoke<LocalServerStatus>('get_local_server_status');
  } catch {
    return null;
  }
}

export async function saveDesktopServerMode(
  mode: 'local' | 'remote',
  remoteUrl: string,
  allowLan: boolean
): Promise<LocalServerStatus> {
  const invoke = getTauriInvoke();
  if (!invoke) {
    throw new Error('Pengaturan server lokal hanya tersedia pada aplikasi desktop.');
  }
  return invoke<LocalServerStatus>('save_desktop_server_mode', {
    mode,
    remoteUrl,
    allowLan,
  });
}

export const CLIENT_APP_VERSION = '1.0.0';

/** Returns true when `current` semver (e.g. "1.0.0") is strictly below `minimum` (e.g. "1.1.0"). */
export function isVersionBelow(current: string, minimum: string): boolean {
  const parse = (v: string) =>
    v
      .trim()
      .replace(/^v/i, '')
      .split('.')
      .map((n) => parseInt(n, 10) || 0);
  const a = parse(current);
  const b = parse(minimum);
  const len = Math.max(a.length, b.length);
  for (let i = 0; i < len; i++) {
    const av = a[i] ?? 0;
    const bv = b[i] ?? 0;
    if (av < bv) return true;
    if (av > bv) return false;
  }
  return false;
}

export async function restartLocalServer(): Promise<LocalServerStatus> {
  const invoke = getTauriInvoke();
  if (!invoke) {
    throw new Error('Restart server lokal hanya tersedia pada aplikasi desktop.');
  }
  return invoke<LocalServerStatus>('restart_local_server');
}
