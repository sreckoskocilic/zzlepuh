import { test, expect } from '@playwright/test';
import { injectTauriMock } from './fixtures/tauri-mock';
import { BimaruPage } from './fixtures/bimaru-page';

test('a slow combination stays disabled until its puzzle is prepared', async ({ page }) => {
	await injectTauriMock(page);
	await page.addInitScript(() => {
		(window as any).__POOL_STATUS__ = [{ game: 'bimaru', size: 12, difficulty: 'hard', ready: false }];
	});
	const bimaru = new BimaruPage(page);
	await bimaru.goto();

	await bimaru.sizeSelect.selectOption('12');
	const hard = bimaru.difficultySelect.locator('option[value="hard"]');
	await expect(hard).toBeDisabled();
	await expect(bimaru.difficultySelect.locator('option[value="medium"]')).toBeEnabled();

	await page.evaluate(() => {
		(window as any).__POOL_STATUS__ = [{ game: 'bimaru', size: 12, difficulty: 'hard', ready: true }];
	});
	await expect(hard).toBeEnabled({ timeout: 3000 });
});
