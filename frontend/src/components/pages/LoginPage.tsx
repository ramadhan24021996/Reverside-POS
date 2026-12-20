import React, { useState } from 'react';
import { AuthenticationTemplate } from '../templates';
import { Button, TextInput } from '../atoms';
import { FormField, NotificationBanner } from '../molecules';
import { useAuth } from '../../hooks/useAuth';

const DEMO_ACCOUNTS = [
  { label: 'Admin', username: 'admin' },
  { label: 'Manager', username: 'manager' },
  { label: 'Kasir', username: 'kasir' },
  { label: 'Pelayan', username: 'waiter' },
  { label: 'Dapur', username: 'kitchen' },
  { label: 'Bar', username: 'bar' },
  { label: 'Inventori', username: 'inventory' },
];

export const LoginPage: React.FC = () => {
  const { login } = useAuth();
  const showDemo = import.meta.env.VITE_SHOW_DEMO_ACCOUNTS === 'true' || import.meta.env.DEV;
  const [username, setUsername] = useState(showDemo ? 'admin' : '');
  const [password, setPassword] = useState(showDemo ? 'demo1234' : '');
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setLoading(true);
    try {
      await login(username, password);
    } catch (err: any) {
      setError(err.message || 'Gagal masuk');
    } finally {
      setLoading(false);
    }
  };

  return (
    <AuthenticationTemplate>
      <form onSubmit={handleSubmit} className="space-y-4">
        {error && <NotificationBanner type="error" message={error} onClose={() => setError(null)} />}
        <FormField label="Username">
          <TextInput
            value={username}
            onChange={(e) => setUsername(e.target.value)}
            autoComplete="username"
            required
          />
        </FormField>
        <FormField label="Password">
          <TextInput
            type="password"
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            autoComplete="current-password"
            required
          />
        </FormField>
        <Button type="submit" loading={loading} className="w-full" size="lg">
          Masuk ke Sistem
        </Button>
      </form>
      {showDemo && (
        <div className="mt-6 pt-5 border-t border-stone-200">
          <p className="text-[11px] font-medium text-stone-500 text-center mb-2">
            Akun demo development (password: <code className="bg-stone-100 px-1 rounded">demo1234</code>)
          </p>
          <div className="flex flex-wrap justify-center gap-1.5">
            {DEMO_ACCOUNTS.map((acc) => (
              <button
                key={acc.username}
                type="button"
                onClick={() => {
                  setUsername(acc.username);
                  setPassword('demo1234');
                }}
                className="text-[11px] px-2.5 py-1 rounded-full bg-stone-100 hover:bg-amber-100 text-stone-700 hover:text-amber-900 transition-colors"
              >
                {acc.label}
              </button>
            ))}
          </div>
        </div>
      )}
    </AuthenticationTemplate>
  );
};
