import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import { ActionFeedbackOverlay } from './ActionFeedbackOverlay';

describe('ActionFeedbackOverlay', () => {
  it('renders nothing when feedback is null', () => {
    const { container } = render(<ActionFeedbackOverlay feedback={null} onClose={vi.fn()} />);
    expect(container.firstChild).toBeNull();
  });

  it('renders success feedback and closes on click', () => {
    const onClose = vi.fn();
    render(
      <ActionFeedbackOverlay
        feedback={{ type: 'success', title: 'Pesanan Berhasil!', subtitle: 'Order #ORD-1' }}
        onClose={onClose}
      />
    );
    expect(screen.getByText('Pesanan Berhasil!')).toBeInTheDocument();
    expect(screen.getByText('Order #ORD-1')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('status'));
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it('renders cancel feedback and auto-dismisses', () => {
    vi.useFakeTimers();
    const onClose = vi.fn();
    render(
      <ActionFeedbackOverlay
        feedback={{ type: 'cancel', title: 'Pesanan Dibatalkan', subtitle: 'Order #ORD-2' }}
        onClose={onClose}
        durationMs={1000}
      />
    );
    expect(screen.getByText('Pesanan Dibatalkan')).toBeInTheDocument();
    vi.advanceTimersByTime(1000);
    expect(onClose).toHaveBeenCalledTimes(1);
    vi.useRealTimers();
  });
});
