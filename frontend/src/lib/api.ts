const TOKEN_KEY = 'pos_auth_token';
const API_BASE_KEY = 'pos_api_base_url';
const LAN_FALLBACK_KEY = 'pos_lan_fallback_url';
const ACTIVE_FALLBACK_KEY = 'pos_active_lan_fallback';
const DEFAULT_TIMEOUT_MS = 15000;

export function getLanFallbackUrl(): string {
  try {
    const saved = localStorage.getItem(LAN_FALLBACK_KEY)?.trim();
    if (saved) return saved.replace(/\/+$/, '');
  } catch {
    // ignore storage errors
  }
  const envLan = (import.meta.env?.VITE_LAN_API_BASE_URL as string | undefined)?.trim();
  return envLan ? envLan.replace(/\/+$/, '') : '';
}

export function setLanFallbackUrl(url: string | null) {
  try {
    sessionStorage.removeItem(ACTIVE_FALLBACK_KEY);
    if (url && url.trim()) {
      localStorage.setItem(LAN_FALLBACK_KEY, url.trim().replace(/\/+$/, ''));
    } else {
      localStorage.removeItem(LAN_FALLBACK_KEY);
    }
  } catch {
    // ignore storage errors
  }
}

export function getActiveLanFallback(): string | null {
  try {
    return sessionStorage.getItem(ACTIVE_FALLBACK_KEY);
  } catch {
    return null;
  }
}

export function getApiBaseUrl(): string {
  try {
    const activeFallback = sessionStorage.getItem(ACTIVE_FALLBACK_KEY)?.trim();
    if (activeFallback) return activeFallback.replace(/\/+$/, '');
    const saved = localStorage.getItem(API_BASE_KEY)?.trim();
    if (saved) return saved.replace(/\/+$/, '');
  } catch {
    // ignore storage errors
  }
  const envBase = (import.meta.env?.VITE_API_BASE_URL as string | undefined)?.trim();
  return envBase ? envBase.replace(/\/+$/, '') : '';
}

export function setApiBaseUrl(url: string | null) {
  try {
    sessionStorage.removeItem(ACTIVE_FALLBACK_KEY);
    if (url && url.trim()) {
      localStorage.setItem(API_BASE_KEY, url.trim().replace(/\/+$/, ''));
    } else {
      localStorage.removeItem(API_BASE_KEY);
    }
  } catch {
    // ignore storage errors
  }
}

export function getToken(): string | null {
  return localStorage.getItem(TOKEN_KEY);
}

export function setToken(token: string | null) {
  if (token) {
    localStorage.setItem(TOKEN_KEY, token);
  } else {
    localStorage.removeItem(TOKEN_KEY);
  }
}

export class ApiError extends Error {
  status: number;
  code: string;
  constructor(status: number, code: string, message: string) {
    super(message);
    this.status = status;
    this.code = code;
  }
}

interface RequestOptions extends RequestInit {
  idempotencyKey?: string;
  timeoutMs?: number;
}

export async function apiFetch<T = any>(path: string, opts: RequestOptions = {}): Promise<T> {
  const headers: Record<string, string> = {
    'Content-Type': 'application/json',
    ...((opts.headers as Record<string, string>) || {}),
  };
  const token = getToken();
  if (token) {
    headers['Authorization'] = `Bearer ${token}`;
  }
  if (opts.idempotencyKey) {
    headers['Idempotency-Key'] = opts.idempotencyKey;
  }

  const performFetch = async (base: string): Promise<Response> => {
    const controller = new AbortController();
    const timeoutMs = opts.timeoutMs ?? DEFAULT_TIMEOUT_MS;
    const timer = window.setTimeout(() => controller.abort(), timeoutMs);
    try {
      return await fetch(`${base}/api/v1${path}`, {
        ...opts,
        headers,
        credentials: base ? 'include' : 'same-origin',
        signal: opts.signal ?? controller.signal,
      });
    } finally {
      window.clearTimeout(timer);
    }
  };

  const currentBase = getApiBaseUrl();
  let res: Response;
  try {
    res = await performFetch(currentBase);
  } catch (err: any) {
    const lanFallback = getLanFallbackUrl();
    const canFailover =
      !opts.signal?.aborted &&
      Boolean(lanFallback) &&
      lanFallback !== currentBase;

    if (canFailover) {
      try {
        const probeCtrl = new AbortController();
        const probeTimer = window.setTimeout(() => probeCtrl.abort(), 2500);
        const probe = await fetch(`${lanFallback}/health`, { signal: probeCtrl.signal }).finally(() =>
          window.clearTimeout(probeTimer)
        );
        if (probe.ok) {
          try {
            sessionStorage.setItem(ACTIVE_FALLBACK_KEY, lanFallback);
          } catch {
            // ignore storage errors
          }
          window.dispatchEvent(new CustomEvent('pos:api-failover', { detail: { url: lanFallback } }));
          res = await performFetch(lanFallback);
        } else {
          throw err;
        }
      } catch (fallbackErr: any) {
        if (fallbackErr?.name === 'AbortError' || err?.name === 'AbortError') {
          throw new ApiError(408, 'TIMEOUT', 'Permintaan melebihi batas waktu. Periksa koneksi Anda.');
        }
        throw err;
      }
    } else {
      if (err?.name === 'AbortError') {
        throw new ApiError(408, 'TIMEOUT', 'Permintaan melebihi batas waktu. Periksa koneksi Anda.');
      }
      throw err;
    }
  }

  if (res.status === 401 && !path.includes('/auth/login')) {
    setToken(null);
    window.dispatchEvent(new CustomEvent('pos:unauthorized'));
  }

  const text = await res.text();
  let json: any = null;
  try {
    json = text ? JSON.parse(text) : null;
  } catch {
    json = null;
  }

  if (!res.ok) {
    const code = json?.error?.code || 'HTTP_ERROR';
    const message = json?.error?.message || `Permintaan gagal (${res.status})`;
    throw new ApiError(res.status, code, message);
  }

  return json as T;
}
