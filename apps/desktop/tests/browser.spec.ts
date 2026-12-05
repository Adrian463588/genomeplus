import { expect, test } from '@playwright/test';

for (const width of [320, 375, 768, 1024, 1280, 1440, 1920]) {
  test(`browser fallback is readable and accessible at ${width}px`, async ({ page }) => {
    await page.setViewportSize({ width, height: 860 });
    await page.goto('/');
    await expect(page.getByRole('heading', { name: 'Open GenomePlus for Windows' })).toBeVisible();
    await page.keyboard.press('Tab');
    await expect(page.getByRole('link', { name: 'Skip to workspace' })).toBeFocused();
    const dims = await page.evaluate(() => ({
      client: document.documentElement.clientWidth,
      scroll: document.documentElement.scrollWidth,
    }));
    expect(dims.scroll).toBeLessThanOrEqual(dims.client);
  });
}

test('light and dark color schemes render without errors', async ({ page }) => {
  const errors: string[] = [];
  page.on('pageerror', (err) => errors.push(err.message));
  for (const scheme of ['light', 'dark'] as const) {
    await page.emulateMedia({ colorScheme: scheme });
    await page.goto('/');
    await expect(page.getByRole('heading', { name: 'Open GenomePlus for Windows' })).toBeVisible();
  }
  expect(errors).toEqual([]);
});
