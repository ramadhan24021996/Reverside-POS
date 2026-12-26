import { useEffect, useRef, useState } from 'react';
import { apiFetch, getApiBaseUrl, getToken } from '../lib/api';

export interface RealtimeMsg {
  id: string;
  event_type: string;
  payload: any;
  timestamp: string;
}

/**
 * Connects to the authenticated SSE stream using a short-lived single-use ticket
 * (POST /api/v1/events/ticket) and/or HttpOnly cookie. Long-lived session tokens
 * are NEVER passed in URL query strings (FINDING-002).
 */
export function useRealtime(onEvent: (msg: RealtimeMsg) => void) {
  const [connected, setConnected] = useState(false);
  const [lastUpdate, setLastUpdate] = useState<string | null>(null);
  const handlerRef = useRef(onEvent);
  handlerRef.current = onEvent;

  useEffect(() => {
    const token = getToken();
    if (!token) return;

    let es: EventSource | null = null;
    let closed = false;
    let retryTimer: number | null = null;

    const connect = async () => {
      if (closed) return;
      try {
        // Request single-use short-lived ticket via Authorization header
        const { ticket } = await apiFetch<{ ticket: string }>('/events/ticket', {
          method: 'POST',
        });
        if (closed) return;

        es = new EventSource(`${getApiBaseUrl()}/api/v1/events/stream?ticket=${encodeURIComponent(ticket)}`, {
          withCredentials: true,
        });
        es.onopen = () => {
          setConnected(true);
          handlerRef.current({
            id: 'resync',
            event_type: 'RESYNC',
            payload: null,
            timestamp: new Date().toISOString(),
          });
        };
        es.addEventListener('pos', (ev: MessageEvent) => {
          try {
            const parsed = JSON.parse(ev.data) as RealtimeMsg;
            setLastUpdate(new Date().toISOString());
            handlerRef.current(parsed);
          } catch {
            // ignore malformed event
          }
        });
        es.onerror = () => {
          setConnected(false);
          es?.close();
          if (!closed) {
            retryTimer = window.setTimeout(connect, 4000);
          }
        };
      } catch {
        setConnected(false);
        if (!closed) {
          retryTimer = window.setTimeout(connect, 5000);
        }
      }
    };

    connect();
    return () => {
      closed = true;
      if (retryTimer) window.clearTimeout(retryTimer);
      es?.close();
    };
  }, []);

  return { connected, lastUpdate };
}
