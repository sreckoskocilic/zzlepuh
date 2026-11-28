import { expect, test } from '@playwright/test';
import { injectTauriMock } from './fixtures/tauri-mock';
import { KontabPage } from './fixtures/kontab-page';

let kontab: KontabPage;

test.beforeEach(async ({ page }) => {
	await injectTauriMock(page);
	kontab = new KontabPage(page);
	await kontab.goto();
});

test('renders a fresh game against AI opponents', async () => {
	await expect(kontab.root).toBeVisible();
	await expect(kontab.seats).toHaveCount(1);
	await expect(kontab.handCards).toHaveCount(1);
	await expect(kontab.table).toBeVisible();
});

test('lets the player change opponent count', async () => {
	await kontab.opponentCount.selectOption('3');
	await kontab.newGame.click();
	await expect(kontab.seats).toHaveCount(3);
});

test('playing a card drives AI turns to a deal summary, then game over', async () => {
	await kontab.playFirstCard();
	await expect(kontab.dealSummary).toBeVisible();
	await kontab.continueBtn.click();
	await expect(kontab.gameOver).toBeVisible();
	await expect(kontab.result).toContainText('lost');
});

async function wrapInvoke(page: import('@playwright/test').Page) {
	await page.addInitScript(() => {
		const internals = (window as any).__TAURI_INTERNALS__;
		const invoke = internals.invoke;
		internals.invoke = async (cmd: string, args?: any) => {
			const fail = (window as any).__FAIL_ONCE__;
			if (fail === cmd) {
				(window as any).__FAIL_ONCE__ = null;
				throw new Error(`${cmd} failed`);
			}
			return invoke(cmd, args);
		};
	});
}

test('a failed AI move does not lock the hand after starting a new game', async ({ page }) => {
	await wrapInvoke(page);
	await kontab.goto();
	await expect(kontab.handCards).toHaveCount(1);
	await page.evaluate(() => ((window as any).__FAIL_ONCE__ = 'kontab_ai_move'));
	await kontab.playFirstCard();
	await expect(page.getByTestId('kontab-error')).toBeVisible();

	await kontab.newGame.click();
	await expect(page.getByTestId('kontab-error')).toHaveCount(0);
	await expect(kontab.handCards).toHaveCount(1);
	await kontab.playFirstCard();
	await expect(kontab.handCards).toHaveCount(0);
});

test('a failed first deal offers a retry', async ({ page }) => {
	await page.addInitScript(() => ((window as any).__FAIL_ONCE__ = 'start_kontab_game'));
	await wrapInvoke(page);
	await kontab.goto();
	await expect(page.getByTestId('kontab-error')).toBeVisible();
	await page.getByTestId('kontab-retry').click();
	await expect(kontab.handCards).toHaveCount(1);
	await expect(page.getByTestId('kontab-error')).toHaveCount(0);
});
