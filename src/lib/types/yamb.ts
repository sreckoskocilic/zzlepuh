export type Cell = number | null;
export type Sheet = Cell[][];

export const ROW_LABELS = ['1', '2', '3', '4', '5', '6', 'Max', 'Min', 'Straight', 'Full', 'Poker', 'Yamb'];
export const NUM_ROWS = ROW_LABELS.length;

export const COLUMNS = [
	{ name: 'Green', cell: '#06400f', die: '#1f9e36', pip: '#fff' },
	{ name: 'Red', cell: '#470b0b', die: '#e02424', pip: '#fff' },
	{ name: 'Yellow', cell: '#454212', die: '#ece64a', pip: '#111' },
	{ name: 'Blue', cell: '#120f55', die: '#2b1fe0', pip: '#fff' }
];

export interface WriteOption {
	col: number;
	row: number;
	score: number;
	expected_total: number;
}

export interface Landing {
	col: number;
	row: number;
	chance: number;
	avg_score: number;
}

export interface HoldOption {
	keep: number[];
	expected_total: number;
	outcomes: Landing[];
}

export interface Advice {
	expected_total: number;
	writes: WriteOption[];
	holds: HoldOption[];
}

export interface ColumnSummary {
	upper: number;
	bonus: number;
	max_min: number;
	lower: number;
	total: number;
}

export interface SheetSummary {
	columns: ColumnSummary[];
	total: number;
	expected_total: number;
}

export function emptySheet(): Sheet {
	return COLUMNS.map(() => Array.from({ length: NUM_ROWS }, () => null));
}

export function keepIndices(whites: number[], keep: number[]): number[] {
	const left = [...keep];
	const out: number[] = [];
	whites.forEach((v, i) => {
		const k = left.indexOf(v);
		if (k >= 0) {
			left.splice(k, 1);
			out.push(i);
		}
	});
	return out;
}

export function isSheet(v: unknown): v is Sheet {
	return (
		Array.isArray(v) &&
		v.length === COLUMNS.length &&
		v.every(
			(c) =>
				Array.isArray(c) &&
				c.length === NUM_ROWS &&
				c.every((x) => x === null || (typeof x === 'number' && Number.isInteger(x) && x >= 0 && x <= 80))
		)
	);
}
