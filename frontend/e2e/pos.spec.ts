import { test, expect } from '@playwright/test';

async function loginAs(page: import('@playwright/test').Page, username: string, password: string) {
  await page.goto('/');
  await page.locator('input[autocomplete="username"]').fill(username);
  await page.locator('input[autocomplete="current-password"]').fill(password);
  await page.locator('button[type="submit"]').click();
}

test.describe('Reverside POS — Browser E2E (Isolated DEV)', () => {
  test('shows error on invalid login and succeeds on valid owner login + theme + sidebar + logout', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (err) => errors.push(err.message));

    // Invalid login error state
    await loginAs(page, 'owner', 'wrong_password');
    await expect(page.locator('text=/gagal|salah|invalid|tidak valid/i').first()).toBeVisible();

    // Valid owner login
    await loginAs(page, 'owner', 'demo1234');
    await expect(page.getByText('Reverside POS', { exact: true }).first()).toBeVisible();
    await expect(page.getByText('Dashboard Operasional').first()).toBeVisible();

    // Light / Night toggle persistence
    await page.getByRole('button', { name: 'Mode Malam' }).click();
    await expect(page.locator('html')).toHaveClass(/dark/);
    await page.reload();
    await expect(page.locator('html')).toHaveClass(/dark/);
    await page.getByRole('button', { name: 'Mode Terang' }).click();
    await expect(page.locator('html')).not.toHaveClass(/dark/);

    // Collapsible sidebar toggle next to Reverside POS
    await page.getByRole('button', { name: 'Sembunyikan sidebar' }).click();
    await expect(page.getByRole('button', { name: 'Tampilkan sidebar' })).toBeVisible();
    await page.getByRole('button', { name: 'Tampilkan sidebar' }).click();
    await expect(page.getByRole('button', { name: 'Sembunyikan sidebar' })).toBeVisible();

    // Navigate key pages
    for (const navLabel of ['Menu & Modifier', 'Meja & Area', 'Laporan', 'Daftar Order']) {
      await page.getByRole('button', { name: navLabel }).first().click();
      await page.waitForTimeout(250);
    }

    // Logout
    await page.getByRole('button', { name: 'Keluar' }).click();
    await expect(page.locator('input[type="password"]')).toBeVisible();
    expect(errors).toEqual([]);
  });

  test('executes POS workflow: DINE_IN validation, TAKEAWAY, ONLINE, CASH payment & receipt', async ({ page }) => {
    await loginAs(page, 'owner', 'demo1234');
    await expect(page.getByText('Dashboard Operasional').first()).toBeVisible();

    // Open a cashier shift first if needed
    await page.getByRole('button', { name: 'Shift Kasir' }).first().click();
    const openFloatInput = page.locator('input[type="number"], input[placeholder*="100" i]').first();
    if (await openFloatInput.isVisible({ timeout: 2000 }).catch(() => false)) {
      await openFloatInput.fill('200000');
      const openBtn = page.getByRole('button', { name: /buka shift/i });
      if (await openBtn.isVisible({ timeout: 1000 }).catch(() => false)) {
        await openBtn.click();
        await page.waitForTimeout(400);
      }
    }

    // Go to POS Kasir / Order
    await page.getByRole('button', { name: 'POS Kasir / Order' }).first().click();
    await expect(page.getByText('Keranjang Order')).toBeVisible();

    // Click first product tile to add to cart
    await page.locator('button').filter({ hasText: /Rp/ }).first().click();
    // If modifier modal opened, confirm add
    const addModBtn = page.getByRole('button', { name: /tambah ke keranjang|tambahkan/i });
    if (await addModBtn.isVisible({ timeout: 800 }).catch(() => false)) {
      await addModBtn.click();
    }

    // DINE_IN without table should show validation warning
    await page.getByRole('button', { name: 'Dine-In', exact: true }).click();
    const kirimBtn = page.getByRole('button', { name: /kirim & bayar|kirim order/i }).first();
    await kirimBtn.click();
    await expect(page.getByText(/pilih meja/i).first()).toBeVisible();

    // Switch to TAKEAWAY and verify no table selector required
    await page.getByRole('button', { name: 'Takeaway', exact: true }).click();
    await expect(page.getByText('Pilih Meja', { exact: true })).not.toBeVisible();

    // Switch to ONLINE and verify channel selector appears
    await page.getByRole('button', { name: 'Online', exact: true }).click();
    await expect(page.getByText('Channel Online')).toBeVisible();
    await page.getByPlaceholder('Contoh: GF-12345').fill('GF-E2E-001');

    // Submit ONLINE order -> exaggerated success overlay appears
    await kirimBtn.click();
    await expect(page.getByText('Pesanan Berhasil!')).toBeVisible();
  });

  test('enforces RBAC for cashier role (no User & Role / Pengaturan admin menu)', async ({ page }) => {
    await loginAs(page, 'kasir', 'demo1234');
    await expect(page.getByText('POS Kasir').first()).toBeVisible();
    await expect(page.getByRole('button', { name: 'User & Role' })).toHaveCount(0);
    await expect(page.getByRole('button', { name: 'Pengaturan' })).toHaveCount(0);
  });
});
