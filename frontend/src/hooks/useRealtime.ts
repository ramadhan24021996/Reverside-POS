import { useEffect, useRef, useState } from 'react';
import { getToken } from '../lib/api';

export interface RealtimeMsg {
  id: string;
  event_type: string;
  payload: any;
  timestamp: string;
}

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

    const connect = () => {
      if (closed) return;
      es = new EventSource(`/api/v1/events/stream?token=${encodeURIComponent(token)}`);
      es.onopen = () => {
        setConnected(true);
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
