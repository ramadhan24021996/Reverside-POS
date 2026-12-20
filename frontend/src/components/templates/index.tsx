import React from 'react';
import { Coffee } from 'lucide-react';
import { ApplicationHeader, ApplicationSidebar, type PageKey } from '../organisms';
import type { UserInfo } from '../../types';

// ─── AuthenticationTemplate ───────────────────────────────────
export const AuthenticationTemplate: React.FC<{ children: React.ReactNode }> = ({ children }) => (
  <div className="min-h-screen bg-gradient-to-br from-stone-900 via-stone-800 to-amber-950 flex items-center justify-center p-4">
    <div className="w-full max-w-md bg-white rounded-2xl shadow-2xl p-8">
      <div className="flex flex-col items-center mb-6 text-center">
        <div className="w-14 h-14 rounded-2xl bg-amber-600 text-white flex items-center justify-center mb-3 shadow-lg">
          <Coffee className="w-7 h-7" />
        </div>
        <h1 className="text-xl font-bold text-stone-900">Kopi Senja &amp; Kitchen</h1>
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
  return (
    <div className="h-screen flex overflow-hidden bg-stone-50">
      <ApplicationSidebar
        user={user}
        active={active}
        onSelect={onSelect}
        mobileOpen={mobileOpen}
        onCloseMobile={() => setMobileOpen(false)}
      />
      <div className="flex-1 flex flex-col min-w-0 overflow-hidden">
        <ApplicationHeader
          title={title}
          user={user}
          connected={connected}
          onLogout={onLogout}
          onOpenMobile={() => setMobileOpen(true)}
        />
        <main className="flex-1 overflow-y-auto p-4 md:p-6">{children}</main>
      </div>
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
