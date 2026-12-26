import React from 'react';
import { ApplicationHeader, ApplicationSidebar, type PageKey } from '../organisms';
import { UpdateBanner } from '../molecules/UpdateBanner';
import { apiFetch, getActiveLanFallback, getApiBaseUrl } from '../../lib/api';
import { CLIENT_APP_VERSION, isVersionBelow } from '../../lib/desktop';
import type { OutletSettings, UserInfo } from '../../types';

// ─── AuthenticationTemplate ───────────────────────────────────
export const AuthenticationTemplate: React.FC<{ children: React.ReactNode }> = ({ children }) => (
  <div className="min-h-screen bg-gradient-to-br from-stone-900 via-stone-800 to-amber-950 flex items-center justify-center p-4">
    <div className="w-full max-w-md bg-white rounded-2xl shadow-2xl p-8">
      <div className="flex flex-col items-center mb-6 text-center">
        <img
          src="/logo-emblem.png"
          alt="Reverside POS"
          className="w-14 h-14 rounded-2xl object-cover mb-3 shadow-lg"
        />
        <h1 className="text-xl font-bold text-stone-900">Reverside POS</h1>
        <p className="text-xs text-stone-500 mt-0.5">POS Cafe &amp; Resto Management System</p>
      </div>
      {children}
    </div>
  </div>
);

// ─── AppShellTemplate (base layout for Dashboard, Management, POS, Station) ─
export const AppShellTemplate: React.FC<{
  title: string;
  user: UserInfo;
  active: PageKey;
  connected: boolean;
  onSelect: (k: PageKey) => void;
  onLogout: () => void;
  children: React.ReactNode;
}> = ({ title, user, active, connected, onSelect, onLogout, children }) => {
  const [mobileOpen, setMobileOpen] = React.useState(false);
  const [outletInfo, setOutletInfo] = React.useState<{ name?: string; phone?: string }>({});
  const [versionWarning, setVersionWarning] = React.useState<string | null>(null);
  const [lanFailoverUrl, setLanFailoverUrl] = React.useState<string | null>(() => getActiveLanFallback());
  const [sidebarCollapsed, setSidebarCollapsed] = React.useState<boolean>(() => {
    try {
      return localStorage.getItem('pos_sidebar_hidden') === 'true';
    } catch {
      return false;
    }
  });

  React.useEffect(() => {
    let activeReq = true;
    apiFetch<OutletSettings>('/settings')
      .then((s) => {
        if (!activeReq) return;
        setOutletInfo({ name: s.outlet_name, phone: s.outlet_phone || '' });
      })
      .catch(() => {
        // ignore if role cannot read settings
      });

    const onOutletUpdated = (ev: Event) => {
      const detail = (ev as CustomEvent<{ outlet_name?: string; outlet_phone?: string }>).detail;
      if (detail) {
        setOutletInfo({
          name: detail.outlet_name,
          phone: detail.outlet_phone || '',
        });
      }
    };
    window.addEventListener('pos:outlet-updated', onOutletUpdated);

    const onFailover = (ev: Event) => {
      const detail = (ev as CustomEvent<{ url?: string }>).detail;
      if (detail?.url) setLanFailoverUrl(detail.url);
    };
    window.addEventListener('pos:api-failover', onFailover);

    fetch(`${getApiBaseUrl()}/health`)
      .then((r) => (r.ok ? r.json() : null))
      .then((h: { minimum_client_version?: string; api_version?: string } | null) => {
        if (!activeReq || !h?.minimum_client_version) return;
        if (isVersionBelow(CLIENT_APP_VERSION, h.minimum_client_version)) {
          setVersionWarning(
            `Versi aplikasi desktop (v${CLIENT_APP_VERSION}) di bawah batas minimum server (v${h.minimum_client_version}). Segera perbarui aplikasi.`
          );
        }
      })
      .catch(() => {
        // ignore network errors during background compatibility check
      });

    return () => {
      activeReq = false;
      window.removeEventListener('pos:outlet-updated', onOutletUpdated);
      window.removeEventListener('pos:api-failover', onFailover);
    };
  }, [user.id]);

  const toggleSidebar = React.useCallback(() => {
    setSidebarCollapsed((prev) => {
      const next = !prev;
      try {
        localStorage.setItem('pos_sidebar_hidden', String(next));
      } catch {
        // ignore storage errors
      }
      return next;
    });
  }, []);

  return (
    <div className="h-screen flex overflow-hidden bg-stone-50">
      <ApplicationSidebar
        user={user}
        active={active}
        onSelect={onSelect}
        mobileOpen={mobileOpen}
        onCloseMobile={() => setMobileOpen(false)}
        collapsed={sidebarCollapsed}
        onToggleCollapse={toggleSidebar}
        outletName={outletInfo.name}
        outletPhone={outletInfo.phone}
      />
      <div className="flex-1 flex flex-col min-w-0 overflow-hidden">
        <ApplicationHeader
          title={title}
          user={user}
          connected={connected}
          onLogout={onLogout}
          onOpenMobile={() => setMobileOpen(true)}
          sidebarCollapsed={sidebarCollapsed}
          onExpandSidebar={toggleSidebar}
        />
        <main className="flex-1 overflow-y-auto p-4 md:p-6">
          {lanFailoverUrl && (
            <div className="mb-3 rounded-xl border border-emerald-300 bg-emerald-50 px-4 py-2 text-xs font-medium text-emerald-900">
              Domain utama tidak terjangkau — otomatis terhubung ke Server LAN ({lanFailoverUrl}). Semua transaksi tetap tersimpan di server utama.
            </div>
          )}
          {versionWarning && (
            <div className="mb-4 rounded-xl border border-amber-300 bg-amber-50 px-4 py-2.5 text-xs font-medium text-amber-900">
              {versionWarning}
            </div>
          )}
          {children}
        </main>
      </div>
      <UpdateBanner />
    </div>
  );
};

// ─── PageHeaderSection (used inside ManagementListTemplate & ReportTemplate) ─
export const PageToolbar: React.FC<{
  description?: string;
  actions?: React.ReactNode;
}> = ({ description, actions }) => (
  <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3 mb-4">
    {description && <p className="text-sm text-stone-500">{description}</p>}
    {actions && <div className="flex flex-wrap items-center gap-2">{actions}</div>}
  </div>
);
