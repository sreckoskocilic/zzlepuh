import { test, expect, type Page } from '@playwright/test';
import { injectTauriMock } from './fixtures/tauri-mock';
import { NonogramPage } from './fixtures/nonogram-page';

test.use({ userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Safari/537.36' });

type UpdaterMode = 'none' | 'hang-check' | 'check-fails' | 'update';

async function mockUpdater(page: Page, mode: UpdaterMode) {
	await injectTauriMock(page);
	await page.addInitScript((m: UpdaterMode) => {
		const internals = (window as any).__TAURI_INTERNALS__;
		const invoke = internals.invoke;
		let nextId = 1;
		internals.transformCallback = (cb: (msg: unknown) => void) => {
			const id = nextId++;
			(window as any)[`_${id}`] = cb;
			return id;
		};
		internals.invoke = async (cmd: string, args?: any) => {
			if (cmd === 'plugin:updater|check') {
				if (m === 'hang-check') return new Promise(() => {});
				if (m === 'check-fails') throw new Error('network down');
				if (m === 'none') return null;
				return { rid: 1, currentVersion: '1.0.0', version: '9.9.9', rawJson: {} };
			}
			if (cmd === 'plugin:updater|download_and_install') return new Promise(() => {});
			return invoke(cmd, args);
		};
	}, mode);
}

test('no update: the overlay goes away and games are playable', async ({ page }) => {
	await mockUpdater(page, 'none');
	const nono = new NonogramPage(page);
	await nono.goto();
	await expect(page.getByTestId('update-overlay')).toHaveCount(0);
	await nono.sizeSelect.selectOption('5');
	await nono.startNewGame();
});

test('an unanswered update check times out and lets the player in', async ({ page }) => {
	await mockUpdater(page, 'hang-check');
	const nono = new NonogramPage(page);
	await nono.goto();
	await expect(page.getByTestId('update-overlay')).toContainText('Checking for updates');
	await expect(page.getByTestId('update-overlay')).toHaveCount(0, { timeout: 10_000 });
	await nono.sizeSelect.selectOption('5');
	await nono.startNewGame();
});

test('a failed update check lets the player in', async ({ page }) => {
	await mockUpdater(page, 'check-fails');
	const nono = new NonogramPage(page);
	await nono.goto();
	await expect(page.getByTestId('update-overlay')).toHaveCount(0);
	await nono.sizeSelect.selectOption('5');
	await nono.startNewGame();
});

test('an available update blocks starting a game while it installs', async ({ page }) => {
	await mockUpdater(page, 'update');
	const nono = new NonogramPage(page);
	await nono.goto();
	await expect(page.getByTestId('update-overlay')).toContainText('Updating to v9.9.9');
	await expect(nono.btnNewGame).toBeVisible();
	await expect(nono.btnNewGame.click({ timeout: 1000 })).rejects.toThrow(/intercepts pointer events/);
	await expect(nono.boardArea).toHaveCount(0);
});
