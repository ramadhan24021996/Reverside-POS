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

export async function restartLocalServer(): Promise<LocalServerStatus> {
  const invoke = getTauriInvoke();
  if (!invoke) {
    throw new Error('Restart server lokal hanya tersedia pada aplikasi desktop.');
  }
  return invoke<LocalServerStatus>('restart_local_server');
}
