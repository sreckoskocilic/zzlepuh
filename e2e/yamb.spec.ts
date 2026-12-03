import { expect, test } from '@playwright/test';
import { injectTauriMock } from './fixtures/tauri-mock';
import { YambPage } from './fixtures/yamb-page';

let yamb: YambPage;

test.beforeEach(async ({ page }) => {
	await injectTauriMock(page);
	yamb = new YambPage(page);
	await yamb.goto();
});

test('throwing rolls all dice and shows advice', async ({ page }) => {
	await expect(yamb.best).toHaveCount(0);
	await yamb.throwDice();
	await expect(page.locator('[data-testid^="yamb-white-"]')).toHaveCount(5);
	await expect(page.locator('[data-testid^="yamb-colored-"]')).toHaveCount(4);
	await expect(yamb.white(0)).toHaveAttribute('data-value', /^[1-6]$/);
	await expect(yamb.best).toHaveText('Write 0 in 1 · Green');
	await expect(page.getByTestId('yamb-advice')).toContainText('likely ends in Poker·Green 22% (≈56)');
});

test('held dice keep their value and the third throw is the last', async ({ page }) => {
	await yamb.throwDice();
	const kept = await yamb.white(0).getAttribute('data-value');
	await yamb.white(0).click();
	await yamb.throwDice();
	await expect(yamb.white(0)).toHaveAttribute('data-value', kept!);
	await expect(yamb.white(0)).toHaveClass(/selected/);
	await yamb.throwDice();
	await expect(page.getByTestId('yamb-throw')).toBeDisabled();
});

test('writing the advised cell costs nothing, another cell is booked as missed', async () => {
	await yamb.throwDice();
	await yamb.cell(0, 0).click();
	await expect(yamb.cell(0, 0)).toHaveText('0');
	await expect(yamb.missed).toHaveText('0.0');

	await yamb.throwDice();
	await yamb.cell(1, 2).click();
	await expect(yamb.total).toHaveText('12');
	await expect(yamb.missed).toHaveText('13.0');

	await yamb.undo.click();
	await expect(yamb.missed).toHaveText('0.0');
	await expect(yamb.white(0)).toHaveAttribute('data-value', /^[1-6]$/);
});

test('cells cannot be written before the first throw', async () => {
	await expect(yamb.cell(0, 0)).not.toHaveRole('button');
	await yamb.throwDice();
	await expect(yamb.cell(0, 0)).toHaveRole('button');
});

test('open cells show no scores', async () => {
	await yamb.throwDice();
	await expect(yamb.cell(2, 4)).toHaveText('');
});

test('sheet survives a reload', async ({ page }) => {
	await yamb.throwDice();
	await yamb.cell(3, 11).click();
	await page.reload();
	await expect(yamb.cell(3, 11)).toHaveText('41');
});

test('a game in progress needs a second click to discard', async ({ page }) => {
	await yamb.throwDice();
	await yamb.cell(0, 0).click();
	await page.getByTestId('yamb-new').click();
	await expect(yamb.cell(0, 0)).toHaveText('0');
	await expect(page.getByTestId('yamb-new')).toHaveText('Click again to discard');
	await page.getByTestId('yamb-new').click();
	await expect(yamb.cell(0, 0)).toHaveText('');
});

test('a one-column game rolls one colored die and shows one column', async ({ page }) => {
	await page.getByTestId('yamb-columns').selectOption('1');
	await page.getByTestId('yamb-new').click();
	await yamb.throwDice();
	await expect(page.locator('[data-testid^="yamb-colored-"]')).toHaveCount(1);
	await expect(yamb.cell(1, 0)).toHaveCount(0);
	await expect(yamb.best).toHaveText('Write 0 in 1 · Green');
});

test('advice can be hidden', async ({ page }) => {
	await page.getByTestId('yamb-show-advice').uncheck();
	await yamb.throwDice();
	await expect(page.getByTestId('yamb-advice')).toHaveCount(0);
});
