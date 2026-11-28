import { describe, it, expect, vi, beforeEach } from 'vitest';

const { recordWin, recordLoss, setup } = vi.hoisted(() => ({
	recordWin: vi.fn(async () => {}),
	recordLoss: vi.fn(async () => {}),
	setup: { phase: { kind: 'playing' } as unknown }
}));
vi.mock('$lib/stores/stats.svelte', () => ({ statsStore: { recordWin, recordLoss } }));

vi.mock('$lib/services/kontab-tauri', () => ({
	startKontabGame: vi.fn(async (n: number, target: number) => ({
		num_players: n,
		deck: [],
		table: [],
		hands: Array.from({ length: n }, () => [{ rank: 5, suit: 'spades' }]),
		piles: Array.from({ length: n }, () => []),
		scores: Array.from({ length: n }, () => 0),
		deal_scores: Array.from({ length: n }, () => 0),
		tablas: Array.from({ length: n }, () => 0),
		current: 0,
		dealer: n - 1,
		last_capturer: null,
		deal_number: 1,
		target,
		phase: setup.phase
	})),
	kontabLegalMoves: vi.fn(async () => []),
	kontabApplyMove: vi.fn(),
	kontabAiMove: vi.fn(),
	kontabNextDeal: vi.fn()
}));

import { kontabState } from './state.svelte';

beforeEach(() => {
	recordWin.mockClear();
	recordLoss.mockClear();
	setup.phase = { kind: 'playing' };
});

describe('kontab result recording', () => {
	it('starting a new game mid-game books exactly one loss', async () => {
		await kontabState.newGame(2, 51);
		expect(recordLoss).not.toHaveBeenCalled();
		await kontabState.newGame(2, 51);
		expect(recordLoss).toHaveBeenCalledTimes(1);
		expect(recordWin).not.toHaveBeenCalled();
	});

	it('a finished game records one result and leaving it afterwards adds nothing', async () => {
		setup.phase = { kind: 'game_over', loser: 1 };
		await kontabState.newGame(2, 51);
		expect(recordWin).toHaveBeenCalledTimes(1);
		recordLoss.mockClear();
		setup.phase = { kind: 'playing' };
		await kontabState.newGame(2, 51);
		expect(recordLoss).not.toHaveBeenCalled();
		expect(recordWin).toHaveBeenCalledTimes(1);
	});
});
