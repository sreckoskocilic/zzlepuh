import type { CalcudokuPuzzle } from '$lib/types/calcudoku';
import type { Difficulty } from '$lib/types/game';
import {
	generateCalcudokuPuzzle,
	validateCalcudokuSolution,
	getCalcudokuHint,
	checkCalcudokuErrors
} from '$lib/services/calcudoku-tauri';
import { UndoStack } from '$lib/stores/undo-stack.svelte';

interface CellChange {
	row: number;
	col: number;
	prevValue: number;
	nextValue: number;
	prevNotes: number[];
	nextNotes: number[];
}

interface Move {
	changes: CellChange[];
}

function emptyNotes(size: number): number[][][] {
	return Array.from({ length: size }, () =>
		Array.from({ length: size }, () => [] as number[])
	);
}

class CalcudokuState {
	puzzle = $state<CalcudokuPuzzle | null>(null);
	grid = $state<number[][]>([]);
	notes = $state<number[][][]>([]);
	selectedCell = $state<[number, number] | null>(null);
	notesMode = $state(false);
	isComplete = $state(false);
	hintsUsed = $state(0);
	isGenerating = $state(false);
	error = $state<string | null>(null);
	errorCells = $state<Set<string>>(new Set());
	winRecordedForGameId = $state(-1);
	savedElapsedMs = $state(0);
	locked = $state<Set<string>>(new Set());
	private gameId = $state(0);
	get currentGameId() {
		return this.gameId;
	}
	private isValidating = false;
	private isHinting = false;
	private checkSeq = 0;
	private lastErrorHint: string | null = null;
	private errorTimeout: ReturnType<typeof setTimeout> | null = null;
	private undoStack = new UndoStack<Move>();

	get isActive(): boolean {
		return this.puzzle !== null && !this.isComplete;
	}

	/** True while a win validation is in flight — the grid is full and being checked. */
	get isValidatingSolution(): boolean {
		return this.isValidating;
	}

	isLocked(row: number, col: number): boolean {
		return this.locked.has(`${row},${col}`);
	}

	/** Pre-fill single-cell cages (value is forced = target) into grid; return their keys. */
	private applySingles(puzzle: CalcudokuPuzzle, grid: number[][]): Set<string> {
		const keys: string[] = [];
		for (const cage of puzzle.cages) {
			if (cage.cells.length === 1) {
				const [r, c] = cage.cells[0];
				grid[r][c] = cage.target;
				keys.push(`${r},${c}`);
			}
		}
		return new Set(keys);
	}

	get canUndo(): boolean {
		return this.undoStack.canUndo;
	}

	get canRedo(): boolean {
		return this.undoStack.canRedo;
	}

	async startNewGame(difficulty: Difficulty, size?: number): Promise<void> {
		if (this.isGenerating) return;
		this.isGenerating = true;
		this.error = null;
		if (this.errorTimeout) {
			clearTimeout(this.errorTimeout);
			this.errorTimeout = null;
		}
		this.errorCells = new Set();
		this.selectedCell = null;

		try {
			const puzzle = await generateCalcudokuPuzzle(difficulty, size);
			this.puzzle = puzzle;
			const grid = Array.from({ length: puzzle.size }, () =>
				Array.from({ length: puzzle.size }, () => 0)
			);
			this.locked = this.applySingles(puzzle, grid);
			this.grid = grid;
			this.notes = emptyNotes(puzzle.size);
			this.isComplete = false;
			this.hintsUsed = 0;
			this.gameId++;
			this.savedElapsedMs = 0;
			this.isValidating = false;
			this.undoStack.clear();
			if (this.errorTimeout) {
				clearTimeout(this.errorTimeout);
				this.errorTimeout = null;
			}
			this.errorCells = new Set();
		} catch (e) {
			this.error = String(e);
		} finally {
			this.isGenerating = false;
		}
	}

	selectCell(row: number, col: number): void {
		if (!this.puzzle || this.isComplete) return;
		if (this.selectedCell && this.selectedCell[0] === row && this.selectedCell[1] === col) {
			this.selectedCell = null;
		} else {
			this.selectedCell = [row, col];
		}
	}

	enterNumber(value: number, asNote?: boolean): void {
		if (!this.puzzle || this.isComplete || !this.selectedCell) return;
		const [row, col] = this.selectedCell;
		if (this.isLocked(row, col)) return;
		if (value < 1 || value > this.puzzle.size) return;

		const isNote = asNote ?? this.notesMode;

		if (isNote) {
			if (this.grid[row][col] !== 0) return;
			const prevValue = this.grid[row][col];
			const prevNotes = [...this.notes[row][col]];
			const current = [...prevNotes];
			const idx = current.indexOf(value);
			if (idx >= 0) {
				current.splice(idx, 1);
			} else {
				current.push(value);
				current.sort((a, b) => a - b);
			}

			this.undoStack.push({
				changes: [
					{ row, col, prevValue, nextValue: 0, prevNotes, nextNotes: [...current] }
				]
			});
			this.grid[row][col] = 0;
			this.notes[row][col] = current;
		} else {
			const prev = this.grid[row][col];
			if (prev === value) return;
			const prevNotes = [...this.notes[row][col]];

			this.undoStack.push({
				changes: [
					{ row, col, prevValue: prev, nextValue: value, prevNotes, nextNotes: [] }
				]
			});
			this.grid[row][col] = value;
			this.notes[row][col] = [];
			this.checkWin();
		}
	}

	clearCell(): void {
		if (!this.puzzle || this.isComplete || !this.selectedCell) return;
		const [row, col] = this.selectedCell;
		if (this.isLocked(row, col)) return;
		const prevValue = this.grid[row][col];
		const prevNotes = [...this.notes[row][col]];
		if (prevValue === 0 && prevNotes.length === 0) return;

		this.undoStack.push({
			changes: [{ row, col, prevValue, nextValue: 0, prevNotes, nextNotes: [] }]
		});
		this.grid[row][col] = 0;
		this.notes[row][col] = [];
	}

	async requestHint(): Promise<boolean> {
		if (!this.puzzle || this.isHinting) return false;
		this.isHinting = true;
		const capturedGameId = this.gameId;
		const sent = $state.snapshot(this.grid);

		try {
			const hint = await getCalcudokuHint(this.grid, this.puzzle);
			if (!hint || this.gameId !== capturedGameId) return false;
			if (hint.is_error) {
				// Point at the mistake without fixing it, unless the player already changed that cell.
				if (this.grid[hint.row][hint.col] !== sent[hint.row][hint.col]) return false;
				++this.checkSeq;
				this.flashErrors([[hint.row, hint.col]]);
				// Pointing again at the same untouched mistake is free.
				const key = `${this.gameId}:${hint.row},${hint.col}:${sent[hint.row][hint.col]}`;
				if (key !== this.lastErrorHint) this.hintsUsed++;
				this.lastErrorHint = key;
				return true;
			}
			const prev = this.grid[hint.row][hint.col];
			// Computed against the grid at call time; don't clobber a move made since.
			if (prev !== 0) return false;

			const prevNotes = [...this.notes[hint.row][hint.col]];
			this.undoStack.push({
				changes: [
					{
						row: hint.row,
						col: hint.col,
						prevValue: prev,
						nextValue: hint.value,
						prevNotes,
						nextNotes: []
					}
				]
			});
			this.grid[hint.row][hint.col] = hint.value;
			this.notes[hint.row][hint.col] = [];
			this.hintsUsed++;
			this.selectedCell = [hint.row, hint.col];
			this.checkWin();
			return true;
		} catch (e) {
			console.error('requestHint failed', e);
			return false;
		} finally {
			this.isHinting = false;
		}
	}

	async requestCheck(): Promise<void> {
		if (!this.puzzle) return;
		const capturedGameId = this.gameId;
		const seq = ++this.checkSeq;

		try {
			const errors = await checkCalcudokuErrors(this.grid, this.puzzle);
			// Bail if a newer check started (out-of-order resolution would otherwise
			// overwrite fresher errors with this stale result).
			if (this.gameId !== capturedGameId || seq !== this.checkSeq) return;
			this.flashErrors(errors);
		} catch {
			/* check failed */
		}
	}

	private flashErrors(cells: [number, number][]): void {
		if (this.errorTimeout) clearTimeout(this.errorTimeout);
		this.errorCells = new Set(cells.map(([r, c]) => `${r},${c}`));
		this.errorTimeout = setTimeout(() => {
			this.errorCells = new Set();
		}, 2500);
	}

	hasError(row: number, col: number): boolean {
		return this.errorCells.has(`${row},${col}`);
	}

	undo(): void {
		if (!this.puzzle) return;
		const undone = this.undoStack.undo((move) => {
			for (let i = move.changes.length - 1; i >= 0; i--) {
				const { row, col, prevValue, prevNotes } = move.changes[i];
				this.grid[row][col] = prevValue;
				this.notes[row][col] = [...prevNotes];
			}
		});
		if (undone && this.isComplete) this.isComplete = false;
	}

	redo(): void {
		if (!this.puzzle) return;
		const redone = this.undoStack.redo((move) => {
			for (const { row, col, nextValue, nextNotes } of move.changes) {
				this.grid[row][col] = nextValue;
				this.notes[row][col] = [...nextNotes];
			}
		});
		if (redone) this.checkWin();
	}

	reset(): void {
		if (!this.puzzle) return;
		const grid = Array.from({ length: this.puzzle.size }, () =>
			Array.from({ length: this.puzzle!.size }, () => 0)
		);
		this.locked = this.applySingles(this.puzzle, grid);
		this.grid = grid;
		this.notes = emptyNotes(this.puzzle.size);
		this.isComplete = false;
		this.errorCells = new Set();
		this.selectedCell = null;
		this.undoStack.clear();
	}

	private checkWin(): void {
		if (!this.puzzle || this.isValidating) return;
		const hasEmpty = this.grid.some((row) => row.some((cell) => cell === 0));
		if (hasEmpty) return;

		this.isValidating = true;
		const currentGameId = this.gameId;
		const puzzle = this.puzzle;
		const grid = this.grid.map((row) => [...row]);
		setTimeout(async () => {
			try {
				const valid = await validateCalcudokuSolution(grid, puzzle);
				if (valid && this.gameId === currentGameId) {
					const gridUnchanged = this.grid.every((row, r) =>
						row.every((cell, c) => cell === grid[r][c])
					);
					if (gridUnchanged) {
						this.isComplete = true;
					}
				}
			} catch (e) {
				console.error('checkWin validation failed', e);
			} finally {
				this.isValidating = false;
			}
		}, 0);
	}
}

export const calcudokuState = new CalcudokuState();
