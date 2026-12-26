import { describe, it, expect, vi, beforeEach } from 'vitest';
import { apiFetch, getApiBaseUrl, setApiBaseUrl, setLanFallbackUrl, getToken, setToken, ApiError } from './api';
import { isVersionBelow } from './desktop';

describe('api helpers', () => {
  beforeEach(() => {
    localStorage.clear();
    sessionStorage.clear();
    vi.restoreAllMocks();
  });

  it('normalizes and persists API base URL', () => {
    expect(getApiBaseUrl()).toBe('');
    setApiBaseUrl('http://192.168.1.10:8080///');
    expect(getApiBaseUrl()).toBe('http://192.168.1.10:8080');
    setApiBaseUrl(null);
    expect(getApiBaseUrl()).toBe('');
  });

  it('stores and clears auth token', () => {
    expect(getToken()).toBeNull();
    setToken('tok_123');
    expect(getToken()).toBe('tok_123');
    setToken(null);
    expect(getToken()).toBeNull();
  });

  it('sends Authorization and Idempotency-Key headers', async () => {
    setToken('tok_abc');
    const fetchSpy = vi.spyOn(globalThis, 'fetch').mockResolvedValue(
      new Response(JSON.stringify({ ok: true }), { status: 200 })
    );

    const res = await apiFetch('/orders', {
      method: 'POST',
      idempotencyKey: 'idem-1',
    });

    expect(res).toEqual({ ok: true });
    expect(fetchSpy).toHaveBeenCalledTimes(1);
    const [url, init] = fetchSpy.mock.calls[0];
    expect(url).toBe('/api/v1/orders');
    const headers = init?.headers as Record<string, string>;
    expect(headers.Authorization).toBe('Bearer tok_abc');
    expect(headers['Idempotency-Key']).toBe('idem-1');
  });

  it('clears token and dispatches pos:unauthorized on 401', async () => {
    setToken('tok_expired');
    const listener = vi.fn();
    window.addEventListener('pos:unauthorized', listener);
    vi.spyOn(globalThis, 'fetch').mockResolvedValue(
      new Response(JSON.stringify({ error: { code: 'UNAUTHORIZED', message: 'Expired' } }), { status: 401 })
    );

    await expect(apiFetch('/orders')).rejects.toBeInstanceOf(ApiError);
    expect(getToken()).toBeNull();
    expect(listener).toHaveBeenCalledTimes(1);
    window.removeEventListener('pos:unauthorized', listener);
  });

  it('compares semantic versions for client compatibility', () => {
    expect(isVersionBelow('1.0.0', '1.1.0')).toBe(true);
    expect(isVersionBelow('1.0.0', '1.0.0')).toBe(false);
    expect(isVersionBelow('v1.2.0', '1.1.5')).toBe(false);
  });

  it('automatically fails over to LAN fallback when primary domain is unreachable', async () => {
    setApiBaseUrl('https://pos.namatoko.com');
    setLanFallbackUrl('http://100.100.10.95:8080');
    setToken('tok_lan');

    const fetchSpy = vi.spyOn(globalThis, 'fetch').mockImplementation(async (url) => {
      const u = String(url);
      if (u.startsWith('https://pos.namatoko.com')) {
        throw new TypeError('Failed to fetch');
      }
      if (u === 'http://100.100.10.95:8080/health') {
        return new Response(JSON.stringify({ status: 'ok' }), { status: 200 });
      }
      if (u === 'http://100.100.10.95:8080/api/v1/orders') {
        return new Response(JSON.stringify({ id: 'ord-1' }), { status: 200 });
      }
      return new Response('{}', { status: 404 });
    });

    const res = await apiFetch('/orders', { method: 'POST', idempotencyKey: 'idem-lan-1' });
    expect(res).toEqual({ id: 'ord-1' });
    expect(getApiBaseUrl()).toBe('http://100.100.10.95:8080');
    expect(fetchSpy).toHaveBeenCalledTimes(3);
  });
});
