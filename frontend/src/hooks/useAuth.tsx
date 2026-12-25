import React, { createContext, useContext, useEffect, useState, useCallback } from 'react';
import { apiFetch, getToken, setToken } from '../lib/api';
import type { UserInfo } from '../types';

export interface InitialSetupPayload {
  outlet_name: string;
  outlet_address?: string;
  outlet_phone?: string;
  username: string;
  full_name: string;
  email?: string;
  password: string;
  password_confirm: string;
}

interface AuthContextValue {
  user: UserInfo | null;
  loading: boolean;
  login: (username: string, password: string) => Promise<UserInfo>;
  completeSetup: (payload: InitialSetupPayload) => Promise<UserInfo>;
  logout: () => Promise<void>;
  hasPermission: (code: string) => boolean;
  hasAnyPermission: (codes: string[]) => boolean;
}

const AuthContext = createContext<AuthContextValue | null>(null);

export const AuthProvider: React.FC<{ children: React.ReactNode }> = ({ children }) => {
  const [user, setUser] = useState<UserInfo | null>(null);
  const [loading, setLoading] = useState(true);

  const loadMe = useCallback(async () => {
    const token = getToken();
    if (!token) {
      setUser(null);
      setLoading(false);
      return;
    }
    try {
      const me = await apiFetch<UserInfo>('/auth/me');
      setUser(me);
    } catch {
      setToken(null);
      setUser(null);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    loadMe();
    const onUnauth = () => {
      setUser(null);
    };
    window.addEventListener('pos:unauthorized', onUnauth);
    return () => window.removeEventListener('pos:unauthorized', onUnauth);
  }, [loadMe]);

  const login = async (username: string, password: string) => {
    const res = await apiFetch<{ token: string; user: UserInfo }>('/auth/login', {
      method: 'POST',
      body: JSON.stringify({ username, password }),
    });
    setToken(res.token);
    setUser(res.user);
    return res.user;
  };

  const completeSetup = async (payload: InitialSetupPayload) => {
    const res = await apiFetch<{ token: string; user: UserInfo }>('/auth/setup', {
      method: 'POST',
      body: JSON.stringify(payload),
    });
    setToken(res.token);
    setUser(res.user);
    return res.user;
  };

  const logout = async () => {
    try {
      await apiFetch('/auth/logout', { method: 'POST' });
    } catch {
      // ignore
    }
    setToken(null);
    setUser(null);
  };

  const hasPermission = (code: string) => !!user?.permissions.includes(code);
  const hasAnyPermission = (codes: string[]) => codes.some((c) => user?.permissions.includes(c));

  return (
    <AuthContext.Provider value={{ user, loading, login, completeSetup, logout, hasPermission, hasAnyPermission }}>
      {children}
    </AuthContext.Provider>
  );
};

export function useAuth() {
  const ctx = useContext(AuthContext);
  if (!ctx) throw new Error('useAuth must be used inside AuthProvider');
  return ctx;
}
