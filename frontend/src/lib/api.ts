const TOKEN_KEY = 'pos_auth_token';
const DEFAULT_TIMEOUT_MS = 15000;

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

  // FINDING-009: Enforce request timeout with AbortController
  const controller = new AbortController();
  const timeoutMs = opts.timeoutMs ?? DEFAULT_TIMEOUT_MS;
  const timer = window.setTimeout(() => controller.abort(), timeoutMs);

  let res: Response;
  try {
    res = await fetch(`/api/v1${path}`, {
      ...opts,
      headers,
      credentials: 'same-origin',
      signal: opts.signal ?? controller.signal,
    });
  } catch (err: any) {
    if (err?.name === 'AbortError') {
      throw new ApiError(408, 'TIMEOUT', 'Permintaan melebihi batas waktu. Periksa koneksi Anda.');
    }
    throw err;
  } finally {
    window.clearTimeout(timer);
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
