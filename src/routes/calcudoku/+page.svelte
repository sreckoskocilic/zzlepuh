<script lang="ts">
	import { onDestroy, onMount, untrack } from 'svelte';
	import { calcudokuState } from '$lib/games/calcudoku/state.svelte';
	import Board from '$lib/games/calcudoku/Board.svelte';
	import Controls from '$lib/games/calcudoku/Controls.svelte';
	import WinOverlay from '$lib/components/WinOverlay.svelte';
	import Leaderboard from '$lib/components/Leaderboard.svelte';
	import { timer } from '$lib/stores/timer.svelte';
	import { statsStore } from '$lib/stores/stats.svelte';
	import { leaderboardStore } from '$lib/stores/leaderboard.svelte';
	import type { Difficulty } from '$lib/types/game';
	import type { GridSize } from '$lib/games/calcudoku/Controls.svelte';
	import { formatTime } from '$lib/utils/format';

	onMount(() => {
		if (!calcudokuState.puzzle) {
			timer.reset();
			return;
		}
		difficulty = calcudokuState.puzzle.difficulty as Difficulty;
		gridSize = calcudokuState.puzzle.size as GridSize;
		timer.setElapsed(calcudokuState.savedElapsedMs);
		if (!calcudokuState.isComplete) timer.start();
	});
	onDestroy(() => {
		timer.pause();
		if (calcudokuState.puzzle) calcudokuState.savedElapsedMs = timer.elapsedMs;
		if (winTimeout) clearTimeout(winTimeout);
	});

	let difficulty: Difficulty = $state('medium');
	let gridSize: GridSize = $state(6);
	let winTimeout: ReturnType<typeof setTimeout> | null = null;
	let showLeaderboard = $state(false);
	let lastRank = $state<{ rank: number | null; difficulty: Difficulty; size: GridSize } | null>(null);
	let areaWidth = $state(0);
	let areaHeight = $state(0);

	let cellSize = $derived.by(() => {
		if (!calcudokuState.puzzle || !areaWidth || !areaHeight) return 48;
		const n = calcudokuState.puzzle.size;
		const fromW = (areaWidth - 4) / n;
		const fromH = (areaHeight - 48) / n;
		return Math.floor(Math.max(32, Math.min(96, fromW, fromH)));
	});

	async function handleNewGame(d: Difficulty, size: GridSize) {
		if (calcudokuState.isGenerating) return;
		if (winTimeout) { clearTimeout(winTimeout); winTimeout = null; }
		// Don't book a loss while a win validation is in flight — the grid is full
		// and being checked, so abandoning here is a pending win, not a loss.
		// A won game reopened by undo is settled, not abandoned.
		const abandoning = calcudokuState.isActive && !calcudokuState.isValidatingSolution
			&& calcudokuState.winRecordedForGameId !== calcudokuState.currentGameId;
		difficulty = d;
		gridSize = size;
		lastRank = null;
		const before = calcudokuState.currentGameId;
		await calcudokuState.startNewGame(d, size);
		if (calcudokuState.currentGameId === before) return;
		if (abandoning && calcudokuState.winRecordedForGameId !== before) statsStore.recordLoss('calcudoku');
	}

	function handleHint() {
		calcudokuState.requestHint();
	}

	function handleCheck() {
		calcudokuState.requestCheck();
	}

	function handleReset() {
		calcudokuState.reset();
	}

	function handleCellClick(row: number, col: number) {
		calcudokuState.selectCell(row, col);
	}

	function handleKeydown(e: KeyboardEvent) {
		if (e.metaKey || e.ctrlKey) {
			if (e.key === 'z' && !e.shiftKey) {
				e.preventDefault();
				calcudokuState.undo();
			} else if ((e.key === 'z' && e.shiftKey) || e.key === 'y') {
				e.preventDefault();
				calcudokuState.redo();
			}
			return;
		}

		if (!calcudokuState.puzzle) return;

		const key = e.key;
		// Shift+2 reports key "@" (or '"'), so read the physical digit row from e.code.
		const digit = /^Digit([1-9])$/.exec(e.code)?.[1] ?? (key >= '1' && key <= '9' ? key : null);
		if (digit) {
			const num = parseInt(digit);
			if (num <= calcudokuState.puzzle.size) {
				calcudokuState.enterNumber(num, e.shiftKey ? true : undefined);
			}
		} else if (key === 'n' || key === 'N') {
			calcudokuState.notesMode = !calcudokuState.notesMode;
		} else if (key === 'Delete' || key === 'Backspace') {
			e.preventDefault();
			calcudokuState.clearCell();
		} else if (key.startsWith('Arrow')) {
			e.preventDefault();
			moveSelection(key);
		} else if (key === 'Escape') {
			calcudokuState.selectedCell = null;
		}
	}

	function moveSelection(key: string) {
		if (!calcudokuState.puzzle) return;
		const n = calcudokuState.puzzle.size;
		const from = calcudokuState.selectedCell;
		let [r, c] = from ?? [0, 0];

		if (key === 'ArrowUp') r = Math.max(0, r - 1);
		else if (key === 'ArrowDown') r = Math.min(n - 1, r + 1);
		else if (key === 'ArrowLeft') c = Math.max(0, c - 1);
		else if (key === 'ArrowRight') c = Math.min(n - 1, c + 1);

		if (from && from[0] === r && from[1] === c) return;
		calcudokuState.selectCell(r, c);
	}

	$effect(() => {
		if (calcudokuState.isComplete) untrack(() => timer.pause());
		if (calcudokuState.isComplete && calcudokuState.winRecordedForGameId !== calcudokuState.currentGameId) {
			calcudokuState.winRecordedForGameId = calcudokuState.currentGameId;
			const gameDifficulty = (calcudokuState.puzzle?.difficulty ?? difficulty) as Difficulty;
			const gameSize = (calcudokuState.puzzle?.size ?? gridSize) as GridSize;
			const ms = timer.elapsedMs;
			const hints = calcudokuState.hintsUsed;
			const recordedGameId = calcudokuState.currentGameId;
			winTimeout = setTimeout(async () => {
				winTimeout = null;
				await statsStore.recordWin('calcudoku', gameDifficulty, ms);
				const rank = await leaderboardStore.addEntry(
					'calcudoku',
					gameDifficulty,
					gameSize,
					ms,
					hints
				);
				if (recordedGameId === calcudokuState.currentGameId) {
					lastRank = { rank, difficulty: gameDifficulty, size: gameSize };
				}
			}, 0);
		}
	});

	// Restart on a new game from whichever page instance is mounted when generation finishes.
	let seenGameId = calcudokuState.currentGameId;
	$effect(() => {
		const gid = calcudokuState.currentGameId;
		if (gid === seenGameId) return;
		seenGameId = gid;
		untrack(() => timer.restart());
	});

	// Resume the paused timer when an undo reopens an already-won game (same gameId).
	// A new game changes gameId, so it is skipped here.
	let prevComplete = false;
	let prevGameId = -1;
	$effect(() => {
		const complete = calcudokuState.isComplete;
		const gid = calcudokuState.currentGameId;
		if (prevComplete && !complete && gid === prevGameId && !timer.isRunning) {
			timer.start();
		}
		prevComplete = complete;
		prevGameId = gid;
	});

	$effect(() => {
		leaderboardStore.load('calcudoku', difficulty, gridSize);
	});

	$effect(() => {
		statsStore.load('calcudoku');
	});

	let leaderboardEntries = $derived(leaderboardStore.getEntries('calcudoku', difficulty, gridSize));
	let stats = $derived(statsStore.getStats('calcudoku'));
	let shownRank = $derived(
		lastRank && lastRank.difficulty === difficulty && lastRank.size === gridSize ? lastRank.rank : null
	);
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="game-page">
	<div class="toolbar">
		<div class="toolbar-controls">
			<Controls
				isGenerating={calcudokuState.isGenerating}
				isActive={calcudokuState.isActive}
				onNewGame={handleNewGame}
				onHint={handleHint}
				onCheck={handleCheck}
				onReset={handleReset}
				bind:difficulty
				bind:gridSize
			/>
		</div>

		<button
			class="btn-undo"
			disabled={!calcudokuState.canUndo}
			onclick={() => calcudokuState.undo()}
			title="Undo (Ctrl+Z)"
		>
			<svg width="14" height="14" viewBox="0 0 14 14" fill="none">
				<path
					d="M3 5h6a3 3 0 0 1 0 6H7"
					stroke="currentColor"
					stroke-width="1.4"
					stroke-linecap="round"
				/>
				<path
					d="M5.5 2.5 3 5l2.5 2.5"
					stroke="currentColor"
					stroke-width="1.4"
					stroke-linecap="round"
					stroke-linejoin="round"
				/>
			</svg>
		</button>
		<button
			class="btn-undo"
			disabled={!calcudokuState.canRedo}
			onclick={() => calcudokuState.redo()}
			title="Redo (Ctrl+Shift+Z)"
		>
			<svg width="14" height="14" viewBox="0 0 14 14" fill="none" style="transform: scaleX(-1)">
				<path
					d="M3 5h6a3 3 0 0 1 0 6H7"
					stroke="currentColor"
					stroke-width="1.4"
					stroke-linecap="round"
				/>
				<path
					d="M5.5 2.5 3 5l2.5 2.5"
					stroke="currentColor"
					stroke-width="1.4"
					stroke-linecap="round"
					stroke-linejoin="round"
				/>
			</svg>
		</button>

		{#if calcudokuState.puzzle}
			<span class="timer" data-testid="timer">{timer.formatted}</span>
		{/if}
	</div>

	{#if calcudokuState.error}
		<p class="error" data-testid="error">{calcudokuState.error}</p>
	{/if}

	{#if calcudokuState.puzzle}
		<div class="board-area" bind:clientWidth={areaWidth} bind:clientHeight={areaHeight}>
			<div class="board-container">
				<Board
					puzzle={calcudokuState.puzzle}
					grid={calcudokuState.grid}
					notes={calcudokuState.notes}
					selectedCell={calcudokuState.selectedCell}
					onCellClick={handleCellClick}
					hasError={(r, c) => calcudokuState.hasError(r, c)}
					isLocked={(r, c) => calcudokuState.isLocked(r, c)}
					{cellSize}
				/>

				{#if calcudokuState.isComplete}
					<WinOverlay
						hintsUsed={calcudokuState.hintsUsed}
						elapsedMs={timer.elapsedMs}
						leaderboardRank={lastRank?.rank ?? null}
						onNewGame={() => handleNewGame(difficulty, gridSize)}
					/>
				{/if}
			</div>
		</div>

		<div class="number-pad" data-testid="number-pad">
			<button
				class="num-btn notes-toggle"
				class:active={calcudokuState.notesMode}
				onclick={() => (calcudokuState.notesMode = !calcudokuState.notesMode)}
				title="Notes mode (N) — Shift+number also works"
			>
				<svg width="14" height="14" viewBox="0 0 14 14" fill="none">
					<path d="M2 12L10.5 3.5a1.4 1.4 0 0 1 2 2L4 12H2z" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round"/>
					<path d="M9 5l2 2" stroke="currentColor" stroke-width="1.3"/>
				</svg>
			</button>
			{#each Array(calcudokuState.puzzle.size) as _, i (i)}
				<button
					class="num-btn"
					data-testid="num-{i + 1}"
					onclick={() => calcudokuState.enterNumber(i + 1)}
					disabled={!calcudokuState.selectedCell}
				>
					{i + 1}
				</button>
			{/each}
			<button
				class="num-btn num-clear"
				data-testid="num-clear"
				onclick={() => calcudokuState.clearCell()}
				disabled={!calcudokuState.selectedCell}
			>
				✕
			</button>
		</div>

	{:else if !calcudokuState.isGenerating}
		<div class="empty-state" data-testid="empty-state">
			<p>Click "New Game" to start</p>
		</div>
	{/if}

	<!-- Stats + leaderboard live outside the puzzle block so they're visible
	     between games (pick difficulty/size in the toolbar to view that board). -->
	{#if !calcudokuState.isGenerating}
		<div class="stats-bar" data-testid="stats-bar">
			<span>Games: {stats.gamesPlayed}</span>
			<span>Won: {stats.gamesWon}</span>
			<span>Streak: {stats.currentStreak}</span>
			{#if stats.bestTimeMs[difficulty]}
				<span>Best: {formatTime(stats.bestTimeMs[difficulty]!)}</span>
			{/if}
			<button class="btn-leaderboard" onclick={() => (showLeaderboard = !showLeaderboard)}>
				{showLeaderboard ? 'Hide Board' : 'Leaderboard'}
			</button>
		</div>

		{#if showLeaderboard}
			<Leaderboard entries={leaderboardEntries} highlightRank={shownRank} />
		{/if}
	{/if}
</div>

<style>
	.game-page {
		height: 100vh;
		display: flex;
		flex-direction: column;
		padding: 0.8rem 1.2rem;
	}

	.toolbar {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.toolbar-controls {
		flex: 1;
		min-width: 0;
	}

	.timer {
		font-variant-numeric: tabular-nums;
		font-size: 0.9rem;
		background: var(--color-surface);
		padding: 0.25rem 0.6rem;
		border-radius: 5px;
		color: var(--color-text-muted);
		white-space: nowrap;
	}

	.board-area {
		flex: 1;
		display: flex;
		align-items: center;
		justify-content: center;
		min-height: 0;
		padding: 0.5rem 0;
	}

	.board-container {
		position: relative;
	}

	.number-pad {
		display: flex;
		gap: 0.3rem;
		justify-content: center;
		padding: 0.4rem 0;
	}

	.num-btn {
		width: 36px;
		height: 36px;
		border: 1px solid var(--color-border-cell);
		border-radius: 6px;
		background: var(--color-surface);
		color: var(--color-text-primary);
		font-size: 1rem;
		font-weight: 600;
		cursor: pointer;
		font-family: inherit;
		transition:
			background 0.1s,
			border-color 0.1s;
	}

	.num-btn:hover:not(:disabled) {
		background: var(--color-surface-hover);
		border-color: var(--color-accent-dim);
		color: var(--color-accent);
	}

	.num-btn:disabled {
		opacity: 0.3;
		cursor: default;
	}

	.num-clear {
		color: var(--color-text-muted);
	}

	.notes-toggle {
		color: var(--color-text-muted);
		transition:
			color 0.15s,
			background 0.15s,
			border-color 0.15s;
	}

	.notes-toggle.active {
		color: var(--color-accent);
		border-color: var(--color-accent);
		background: var(--color-accent-dim);
	}

	.stats-bar {
		display: flex;
		gap: 1.2rem;
		font-size: 0.85rem;
		color: var(--color-text-primary);
		opacity: 0.7;
		padding: 0.4rem 0;
	}

	.empty-state {
		flex: 1;
		display: flex;
		align-items: center;
		justify-content: center;
		color: var(--color-text-muted);
		font-size: 1.05rem;
	}

	.btn-leaderboard {
		margin-left: auto;
		background: none;
		border: 1px solid var(--color-border-cell);
		border-radius: 5px;
		padding: 0.15rem 0.5rem;
		font-size: 0.8rem;
		color: var(--color-text-muted);
		cursor: pointer;
		font-family: inherit;
	}

	.btn-leaderboard:hover {
		color: var(--color-accent);
		border-color: var(--color-accent-dim);
	}

	.btn-undo {
		background: none;
		border: 1px solid var(--color-border-cell);
		color: var(--color-text-muted);
		cursor: pointer;
		padding: 0.3rem;
		border-radius: 5px;
		display: flex;
		align-items: center;
		transition:
			color 0.15s,
			border-color 0.15s;
	}

	.btn-undo:hover:not(:disabled) {
		color: var(--color-accent);
		border-color: var(--color-accent-dim);
	}

	.btn-undo:disabled {
		opacity: 0.3;
		cursor: default;
	}

	.error {
		color: var(--color-error);
		font-size: 0.95rem;
		margin-top: 0.5rem;
	}
</style>
