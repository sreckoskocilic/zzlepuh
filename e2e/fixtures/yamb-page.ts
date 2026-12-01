import type { Locator, Page } from '@playwright/test';

export class YambPage {
	readonly page: Page;
	readonly root: Locator;
	readonly best: Locator;
	readonly total: Locator;
	readonly missed: Locator;
	readonly undo: Locator;

	constructor(page: Page) {
		this.page = page;
		this.root = page.getByTestId('yamb-page');
		this.best = page.getByTestId('yamb-best');
		this.total = page.getByTestId('yamb-total');
		this.missed = page.getByTestId('yamb-missed');
		this.undo = page.getByTestId('yamb-undo');
	}

	async goto() {
		await this.page.goto('/yamb');
	}

	cell(col: number, row: number): Locator {
		return this.page.getByTestId(`yamb-cell-${col}-${row}`);
	}

	white(i: number): Locator {
		return this.page.getByTestId(`yamb-white-${i}`);
	}

	async throwDice() {
		await this.page.getByTestId('yamb-throw').click();
	}
}
