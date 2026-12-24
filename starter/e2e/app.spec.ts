import { expect, test } from '@playwright/test';

test.describe('Taoh full-stack smoke journey', () => {
    test('landing page renders TAOH brand, i18n toggle, and OpenAPI docs', async ({ page, request }) => {
        await page.goto('/');
        await expect(page.getByAltText('TAOH')).toBeVisible();

        await page.getByRole('button', { name: 'EN' }).click();
        await expect(page.getByRole('button', { name: 'Sync API State' })).toBeVisible();

        await page.getByRole('button', { name: 'ID' }).click();
        await expect(page.getByRole('button', { name: 'Sinkronisasi API' })).toBeVisible();

        const openapi = await request.get('/api/openapi.json');
        expect(openapi.ok()).toBeTruthy();
        const spec = (await openapi.json()) as { openapi: string };
        expect(spec.openapi).toBe('3.1.0');
    });

    test('user can register, open dashboard and profile, then logout', async ({ page }) => {
        const uniqueEmail = `e2e-${Date.now()}@example.com`;
        await page.goto('/register');

        await page.fill('#name', 'Taoh E2E User');
        await page.fill('#email', uniqueEmail);
        await page.fill('#password', 'secret-password-123');
        await page.fill('#password_confirmation', 'secret-password-123');
        await page.getByRole('button', { name: 'Daftar' }).click();

        await expect(page).toHaveURL(/\/dashboard$/);
        await expect(page.getByText('Taoh E2E User')).toBeVisible();

        await page.getByRole('link', { name: 'Profil & Token' }).click();
        await expect(page).toHaveURL(/\/settings\/profile$/);

        await page.getByRole('link', { name: 'Dashboard' }).click();
        await page.getByRole('button', { name: 'Keluar' }).click();
        await expect(page).toHaveURL(/\/$/);
    });
});
