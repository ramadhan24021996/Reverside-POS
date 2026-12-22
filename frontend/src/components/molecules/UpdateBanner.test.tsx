import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { UpdateBanner } from './UpdateBanner';

describe('UpdateBanner', () => {
  afterEach(() => {
    delete (window as any).__TAURI_INTERNALS__;
  });

  it('renders nothing in standard browser environment', () => {
    const { container } = render(<UpdateBanner />);
    expect(container.firstChild).toBeNull();
  });

  it('shows update banner in Tauri and handles install + restart', async () => {
    const invoke = vi.fn().mockImplementation((cmd: string) => {
      if (cmd === 'plugin:updater|check') {
        return Promise.resolve({
          rid: 42,
          currentVersion: '1.0.0',
          version: '1.1.0',
          body: 'Perbaikan bug',
        });
      }
      return Promise.resolve();
    });
    (window as any).__TAURI_INTERNALS__ = { invoke };

    render(<UpdateBanner />);
    await waitFor(() => {
      expect(screen.getByText('Update Tersedia (v1.1.0)')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByText('Perbarui & Restart'));
    await waitFor(() => {
      expect(invoke).toHaveBeenCalledWith('plugin:updater|download_and_install', { rid: 42 });
      expect(invoke).toHaveBeenCalledWith('plugin:process|restart');
    });
  });

  it('dismisses banner when clicking Nanti', async () => {
    (window as any).__TAURI_INTERNALS__ = {
      invoke: vi.fn().mockResolvedValue({ rid: 1, currentVersion: '1.0.0', version: '1.2.0' }),
    };

    render(<UpdateBanner />);
    await waitFor(() => {
      expect(screen.getByText('Update Tersedia (v1.2.0)')).toBeInTheDocument();
    });
    fireEvent.click(screen.getByText('Nanti'));
    expect(screen.queryByText('Update Tersedia (v1.2.0)')).not.toBeInTheDocument();
  });
});
