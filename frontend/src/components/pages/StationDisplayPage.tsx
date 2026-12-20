import React, { useEffect, useState, useCallback } from 'react';
import { RefreshCw } from 'lucide-react';
import { Button, Spinner } from '../atoms';
import { NotificationBanner } from '../molecules';
import { StationOrderBoard } from '../organisms';
import { PageToolbar } from '../templates';
import { apiFetch } from '../../lib/api';
import { useAuth } from '../../hooks/useAuth';
import type { PrepItem } from '../../types';

export const StationDisplayPage: React.FC<{ station: 'KITCHEN' | 'BAR'; refreshSignal: number }> = ({
  station,
  refreshSignal,
}) => {
  const { hasPermission } = useAuth();
  const [items, setItems] = useState<PrepItem[]>([]);
  const [loading, setLoading] = useState(true);
  const [notice, setNotice] = useState<{ type: 'success' | 'error' | 'warning'; message: string } | null>(null);
  const [, setTick] = useState(0);

  const canUpdate = station === 'KITCHEN' ? hasPermission('kitchen.update') : hasPermission('bar.update');

  const load = useCallback(async () => {
    try {
      const data = await apiFetch<PrepItem[]>(`/preparation/${station}`);
      setItems(data);
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    } finally {
      setLoading(false);
    }
  }, [station]);

  useEffect(() => {
    load();
  }, [load, refreshSignal]);

  // Refresh elapsed time display every second
  useEffect(() => {
    const timer = window.setInterval(() => setTick((t) => t + 1), 1000);
    return () => window.clearInterval(timer);
  }, []);

  const handleTransition = async (id: string, nextStatus: string) => {
    try {
      await apiFetch(`/preparation/items/${id}/status`, {
        method: 'PATCH',
        body: JSON.stringify({ status: nextStatus }),
      });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  const handleFlagIssue = async (id: string) => {
    const issue = window.prompt('Tuliskan kendala / bahan habis:');
    if (!issue) return;
    try {
      await apiFetch(`/preparation/items/${id}/issue`, {
        method: 'POST',
        body: JSON.stringify({ issue }),
      });
      setNotice({ type: 'warning', message: 'Isu operasional dilaporkan.' });
      load();
    } catch (e: any) {
      setNotice({ type: 'error', message: e.message });
    }
  };

  if (loading) return <Spinner label={`Memuat antrian ${station}...`} />;

  return (
    <div className="space-y-4">
      {notice && <NotificationBanner type={notice.type} message={notice.message} onClose={() => setNotice(null)} />}
      <PageToolbar
        description={`Hanya menampilkan item yang diarahkan POS Hub ke stasiun ${station === 'KITCHEN' ? 'Dapur (Makanan)' : 'Bar (Minuman)'}.`}
        actions={
          <Button size="sm" variant="secondary" onClick={load}>
            <RefreshCw className="w-4 h-4" /> Refresh
          </Button>
        }
      />
      <StationOrderBoard
        stationLabel={station === 'KITCHEN' ? 'Dapur' : 'Bar'}
        items={items}
        canUpdate={canUpdate}
        onTransition={handleTransition}
        onFlagIssue={handleFlagIssue}
      />
    </div>
  );
};
