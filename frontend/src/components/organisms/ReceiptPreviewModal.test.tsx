import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { ReceiptPreviewModal } from './index';
import type { ReceiptRecord } from '../../types';

const sampleReceipt: ReceiptRecord = {
  id: 'rcp-1',
  order_id: 'ord-1',
  payment_id: 'pay-1',
  receipt_number: 'RCP-20261225-001',
  reprint_count: 0,
  issued_at: '2026-12-25T10:00:00Z',
  snapshot: {
    receipt_number: 'RCP-20261225-001',
    order_number: 'ORD-001',
    cashier_name: 'Nadia Kasir',
    payment_ref: 'PAY-001',
    outlet_name: 'Kopi Kita',
    issued_at: '2026-12-25T10:00:00Z',
    payment_method: 'QRIS',
    provider_mode: 'SANDBOX',
    items: [
      {
        name: 'Es Kopi Susu',
        quantity: 2,
        unit_price: '20000.00',
        modifier_total: '0.00',
        line_total: '40000.00',
        modifiers: [],
      },
    ],
    subtotal: '40000.00',
    discount_amount: '0.00',
    loyalty_discount_amount: '0.00',
    service_charge_amount: '2000.00',
    tax_amount: '4620.00',
    total_amount: '46620.00',
  },
};

describe('ReceiptPreviewModal email feedback', () => {
  it('displays error inside modal and preserves email input on failure', async () => {
    const onEmail = vi.fn().mockRejectedValueOnce(new Error('SMTP belum aktif'));
    render(<ReceiptPreviewModal receipt={sampleReceipt} onClose={() => {}} onEmail={onEmail} />);

    const input = screen.getByPlaceholderText('email.pelanggan@contoh.com') as HTMLInputElement;
    fireEvent.change(input, { target: { value: 'tamu@contoh.com' } });
    fireEvent.click(screen.getByRole('button', { name: /^Email$/i }));

    await waitFor(() => {
      expect(screen.getByText('SMTP belum aktif')).toBeInTheDocument();
    });
    expect(input.value).toBe('tamu@contoh.com');
  });

  it('displays success inside modal and clears email input on success', async () => {
    const onEmail = vi.fn().mockResolvedValueOnce(undefined);
    render(<ReceiptPreviewModal receipt={sampleReceipt} onClose={() => {}} onEmail={onEmail} />);

    const input = screen.getByPlaceholderText('email.pelanggan@contoh.com') as HTMLInputElement;
    fireEvent.change(input, { target: { value: 'tamu@contoh.com' } });
    fireEvent.click(screen.getByRole('button', { name: /^Email$/i }));

    await waitFor(() => {
      expect(screen.getByText('Struk terkirim ke tamu@contoh.com.')).toBeInTheDocument();
    });
    expect(input.value).toBe('');
  });
});
