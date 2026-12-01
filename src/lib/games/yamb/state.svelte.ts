import { yambAdvice, yambSummary } from '$lib/services/yamb-tauri';
import { emptySheet, isSheet, type Advice, type Sheet, type SheetSummary } from '$lib/types/yamb';

const KEY = 'yamb:game';

interface Turn {
	whites: number[];
	colored: number[];
	roll: number;
}

interface Entry {
	col: number;
	row: number;
	loss: number;
	turn: Turn;
}

const die = () => 1 + Math.floor(Math.random() * 6);
const noHolds = () => [false, false, false, false, false];

function isTurn(v: unknown): v is Turn {
	const t = v as Turn;
	return !!t && Array.isArray(t.whites) && Array.isArray(t.colored) && [0, 1, 2, 3].includes(t.roll);
}

class YambState {
	sheet = $state<Sheet>(emptySheet());
	whites = $state<number[]>([]);
	colored = $state<number[]>([]);
	held = $state<boolean[]>(noHolds());
	roll = $state(0);
	columns = $state(4);
	showAdvice = $state(true);
	advice = $state<Advice | null>(null);
	summary = $state<SheetSummary | null>(null);
	history = $state<Entry[]>([]);
	thinking = $state(false);
	error = $state<string | null>(null);
	private seq = 0;

	get missed(): number {
		return this.history.reduce((s, e) => s + e.loss, 0);
	}

	get lastLoss(): number | null {
		return this.history.at(-1)?.loss ?? null;
	}

	get finished(): boolean {
		return this.sheet.every((c) => c.every((x) => x !== null));
	}

	get canThrow(): boolean {
		return !this.finished && this.roll < 3 && !this.thinking;
	}

	get canWrite(): boolean {
		return this.roll > 0 && !!this.advice && !this.thinking;
	}

	load(): void {
		try {
			const saved = JSON.parse(localStorage.getItem(KEY) ?? 'null');
			if (saved && isSheet(saved.sheet)) {
				this.sheet = saved.sheet;
				this.history = Array.isArray(saved.history) ? saved.history : [];
				this.columns = [1, 2, 3, 4].includes(saved.columns) ? saved.columns : 4;
				this.showAdvice = saved.showAdvice !== false;
				if (isTurn(saved.turn)) {
					this.whites = saved.turn.whites;
					this.colored = saved.turn.colored;
					this.roll = saved.turn.roll;
				}
			}
		} catch {
			/* corrupt save: start fresh */
		}
		void this.refresh();
	}

	private save(): void {
		try {
			localStorage.setItem(
				KEY,
				JSON.stringify({
					sheet: this.sheet,
					history: this.history,
					columns: this.columns,
					showAdvice: this.showAdvice,
					turn: { whites: this.whites, colored: this.colored, roll: this.roll }
				})
			);
		} catch {
			/* storage full or unavailable */
		}
	}

	throwDice(): void {
		if (!this.canThrow) return;
		if (this.roll === 0) {
			this.held = noHolds();
			this.colored = [0, 1, 2, 3].map((c) => (c < this.columns ? die() : 1));
			this.whites = [0, 1, 2, 3, 4].map(die);
		} else {
			this.whites = this.whites.map((v, i) => (this.held[i] ? v : die()));
		}
		this.roll += 1;
		this.advice = null;
		this.save();
		void this.refresh();
	}

	toggleHold(i: number): void {
		if (this.roll === 0 || this.roll === 3) return;
		this.held[i] = !this.held[i];
	}

	setShowAdvice(on: boolean): void {
		this.showAdvice = on;
		this.save();
	}

	async refresh(): Promise<void> {
		const id = ++this.seq;
		const sheet = $state.snapshot(this.sheet);
		this.error = null;
		this.thinking = this.roll > 0;
		try {
			const summary = await yambSummary(sheet);
			if (id !== this.seq) return;
			this.summary = summary;
			if (this.roll === 0 || this.finished) {
				this.advice = null;
				return;
			}
			const advice = await yambAdvice(sheet, this.whites, this.colored, this.roll);
			if (id !== this.seq) return;
			this.advice = advice;
		} catch (e) {
			if (id === this.seq) this.error = String(e);
		} finally {
			if (id === this.seq) this.thinking = false;
		}
	}

	write(col: number, row: number): void {
		const option = this.advice?.writes.find((w) => w.col === col && w.row === row);
		if (!this.canWrite || !this.advice || !option) return;
		const loss = Math.max(0, this.advice.expected_total - option.expected_total);
		const turn = { whites: [...this.whites], colored: [...this.colored], roll: this.roll };
		this.sheet[col][row] = option.score;
		this.history.push({ col, row, loss, turn });
		this.whites = [];
		this.colored = [];
		this.held = noHolds();
		this.roll = 0;
		this.advice = null;
		this.save();
		void this.refresh();
	}

	undo(): void {
		const last = this.history.pop();
		if (!last) return;
		this.sheet[last.col][last.row] = null;
		this.whites = last.turn.whites;
		this.colored = last.turn.colored;
		this.roll = last.turn.roll;
		this.held = noHolds();
		this.save();
		void this.refresh();
	}

	newGame(columns = this.columns): void {
		this.columns = columns;
		this.sheet = emptySheet().map((col, c) => (c < columns ? col : col.map(() => 0)));
		this.history = [];
		this.whites = [];
		this.colored = [];
		this.held = noHolds();
		this.roll = 0;
		this.advice = null;
		this.save();
		void this.refresh();
	}
}

export const yambState = new YambState();
