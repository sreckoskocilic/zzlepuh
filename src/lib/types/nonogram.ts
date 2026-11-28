export type CellState = 'empty' | 'filled' | 'marked';

export interface NonogramPuzzle {
	rows: number;
	cols: number;
	row_clues: number[][];
	col_clues: number[][];
	difficulty: string;
	title?: string;
}

/** No title, so the picker can't spoil the image. */
export interface PictureMeta {
	id: string;
	rows: number;
	cols: number;
}

export interface NonogramHint {
	row: number;
	col: number;
	filled: boolean;
	reason: string;
	is_error: boolean;
}
