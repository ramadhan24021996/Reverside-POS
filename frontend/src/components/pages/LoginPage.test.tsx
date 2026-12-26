import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { LoginPage } from './LoginPage';

const loginMock = vi.fn();
const completeSetupMock = vi.fn();
const apiFetchMock = vi.fn();
const getApiBaseUrlMock = vi.fn(() => '');
const setApiBaseUrlMock = vi.fn();

vi.mock('../../hooks/useAuth', () => ({
  useAuth: () => ({
    login: loginMock,
    completeSetup: completeSetupMock,
  }),
}));

vi.mock('../../lib/api', () => ({
  apiFetch: (...args: any[]) => apiFetchMock(...args),
  getApiBaseUrl: () => getApiBaseUrlMock(),
  setApiBaseUrl: (url: string | null) => setApiBaseUrlMock(url),
  getLanFallbackUrl: () => '',
  setLanFallbackUrl: vi.fn(),
}));

const getLocalServerStatusMock = vi.fn(() => Promise.resolve(null as any));
const saveDesktopServerModeMock = vi.fn();
const restartLocalServerMock = vi.fn();

vi.mock('../../lib/desktop', () => ({
  getLocalServerStatus: () => getLocalServerStatusMock(),
  saveDesktopServerMode: (...args: any[]) => saveDesktopServerModeMock(...args),
  restartLocalServer: () => restartLocalServerMock(),
}));

describe('LoginPage First-Run Setup Wizard', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    getLocalServerStatusMock.mockResolvedValue(null);
  });

  it('shows setup wizard when backend reports needs_setup=true and submits valid data', async () => {
    apiFetchMock.mockResolvedValueOnce({ needs_setup: true });
    completeSetupMock.mockResolvedValueOnce({ id: 'u1', username: 'owner' });

    render(<LoginPage />);

    await waitFor(() => {
      expect(screen.getByText('Setup Awal Reverside POS')).toBeInTheDocument();
    });

    fireEvent.change(screen.getByPlaceholderText('Contoh: Kedai Kopi Nusantara'), {
      target: { value: 'Reverside Cafe' },
    });
    fireEvent.change(screen.getByPlaceholderText('admin'), {
      target: { value: 'owner_pos' },
    });
    fireEvent.change(screen.getByPlaceholderText('Nama Pemilik'), {
      target: { value: 'Budi Pemilik' },
    });

    const passwordInputs = document.querySelectorAll('input[type="password"]');
    fireEvent.change(passwordInputs[0], { target: { value: 'StrongPass123' } });
    fireEvent.change(passwordInputs[1], { target: { value: 'DifferentPass' } });

    fireEvent.click(screen.getByRole('button', { name: /Simpan & Masuk ke Sistem/i }));
    await waitFor(() => {
      expect(screen.getByText('Konfirmasi password tidak cocok dengan password')).toBeInTheDocument();
    });
    expect(completeSetupMock).not.toHaveBeenCalled();

    fireEvent.change(passwordInputs[1], { target: { value: 'StrongPass123' } });
    fireEvent.click(screen.getByRole('button', { name: /Simpan & Masuk ke Sistem/i }));

    await waitFor(() => {
      expect(completeSetupMock).toHaveBeenCalledWith({
        outlet_name: 'Reverside Cafe',
        outlet_address: undefined,
        outlet_phone: undefined,
        username: 'owner_pos',
        full_name: 'Budi Pemilik',
        email: undefined,
        password: 'StrongPass123',
        password_confirm: 'StrongPass123',
      });
    });
  });

  it('shows standard login form when needs_setup=false', async () => {
    apiFetchMock.mockResolvedValueOnce({ needs_setup: false });
    render(<LoginPage />);

    await waitFor(() => {
      expect(screen.getByRole('button', { name: /Masuk ke Sistem/i })).toBeInTheDocument();
    });
    expect(screen.queryByText('Setup Awal Reverside POS')).not.toBeInTheDocument();
  });

  it('falls back to standard login form when setup-status fails', async () => {
    apiFetchMock.mockRejectedValueOnce(new Error('Network error'));
    render(<LoginPage />);

    await waitFor(() => {
      expect(screen.getByRole('button', { name: /Masuk ke Sistem/i })).toBeInTheDocument();
    });
    expect(screen.queryByText('Setup Awal Reverside POS')).not.toBeInTheDocument();
  });

  it('opens server settings, validates URL, saves it, and re-checks setup status', async () => {
    apiFetchMock
      .mockResolvedValueOnce({ needs_setup: false })
      .mockResolvedValueOnce({ needs_setup: true });

    render(<LoginPage />);

    await waitFor(() => {
      expect(screen.getByRole('button', { name: /Pengaturan Server/i })).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole('button', { name: /Pengaturan Server/i }));
    const input = screen.getByPlaceholderText('https://pos.namatoko.com');

    fireEvent.change(input, { target: { value: 'pos.namatoko.com' } });
    fireEvent.click(screen.getByRole('button', { name: /^Simpan$/i }));
    await waitFor(() => {
      expect(screen.getByText(/harus diawali https:\/\/ atau http:\/\//i)).toBeInTheDocument();
    });
    expect(setApiBaseUrlMock).not.toHaveBeenCalled();

    fireEvent.change(input, { target: { value: 'https://pos.namatoko.com/' } });
    fireEvent.click(screen.getByRole('button', { name: /^Simpan$/i }));

    await waitFor(() => {
      expect(setApiBaseUrlMock).toHaveBeenCalledWith('https://pos.namatoko.com');
      expect(screen.getByText('Setup Awal Reverside POS')).toBeInTheDocument();
    });
  });

  it('allows saving bundled local mode and LAN toggle without validating hidden remote URL', async () => {
    getLocalServerStatusMock
      .mockResolvedValueOnce({
        available: true,
        mode: 'local',
        state: 'ready',
        message: 'Server lokal aktif',
        api_url: 'http://127.0.0.1:8080',
        allow_lan: false,
        backend_port: 8080,
        pg_port: 5433,
        data_dir: 'C:\\Users\\Test\\AppData\\Local\\ReversidePOS',
      })
      .mockResolvedValueOnce({
        available: true,
        mode: 'local',
        state: 'ready',
        message: 'Server lokal aktif',
        api_url: 'http://127.0.0.1:8080',
        allow_lan: true,
        backend_port: 8080,
        pg_port: 5433,
        data_dir: 'C:\\Users\\Test\\AppData\\Local\\ReversidePOS',
      });
    saveDesktopServerModeMock.mockResolvedValueOnce({
      available: true,
      mode: 'local',
      state: 'idle',
      message: 'Memulai ulang...',
      api_url: 'http://127.0.0.1:8080',
      allow_lan: true,
      backend_port: 8080,
      pg_port: 5433,
      data_dir: 'C:\\Users\\Test\\AppData\\Local\\ReversidePOS',
    });
    apiFetchMock
      .mockResolvedValueOnce({ needs_setup: false })
      .mockResolvedValueOnce({ needs_setup: false });

    render(<LoginPage />);

    await waitFor(() => {
      expect(screen.getByRole('button', { name: /Server Lokal/i })).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole('button', { name: /Server Lokal/i }));
    fireEvent.click(screen.getByRole('button', { name: /Klien \(Server Lain\)/i }));
    const urlInput = screen.getByPlaceholderText('https://pos.namatoko.com');
    expect((urlInput as HTMLInputElement).value).toBe('');
    // Type an invalid remote URL, then switch back to local mode and save
    fireEvent.change(urlInput, { target: { value: 'invalid-url-without-scheme' } });
    fireEvent.click(screen.getByRole('button', { name: /Server Lokal \(PC Ini\)/i }));
    fireEvent.click(screen.getByRole('checkbox'));
    fireEvent.click(screen.getByRole('button', { name: /^Simpan$/i }));

    await waitFor(() => {
      expect(saveDesktopServerModeMock).toHaveBeenCalledWith('local', '', true);
    });
  });

  it('shows error banner and retry button when bundled local server fails to start', async () => {
    getLocalServerStatusMock.mockResolvedValueOnce({
      available: true,
      mode: 'local',
      state: 'error',
      message: 'Inisialisasi database lokal gagal',
      api_url: 'http://127.0.0.1:8080',
      allow_lan: false,
      backend_port: 8080,
      pg_port: 5433,
      data_dir: 'C:\\Users\\Test\\AppData\\Local\\ReversidePOS',
    });
    render(<LoginPage />);

    await waitFor(() => {
      expect(screen.getByText('Inisialisasi database lokal gagal')).toBeInTheDocument();
      expect(screen.getByRole('button', { name: /Coba Lagi/i })).toBeInTheDocument();
    });
  });
});
