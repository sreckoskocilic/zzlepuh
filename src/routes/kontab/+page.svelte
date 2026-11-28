<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import { kontabState } from '$lib/games/kontab/state.svelte';
	import { kontabNames } from '$lib/games/kontab/names.svelte';
	import { sortHand, type Card } from '$lib/types/kontab';
	import Controls from '$lib/games/kontab/Controls.svelte';
	import NameSettings from '$lib/games/kontab/NameSettings.svelte';
	import OpponentSeat from '$lib/games/kontab/OpponentSeat.svelte';
	import ScoreBoard from '$lib/games/kontab/ScoreBoard.svelte';
	import Table from '$lib/games/kontab/Table.svelte';
	import Hand from '$lib/games/kontab/Hand.svelte';
	import CaptureBox from '$lib/games/kontab/CaptureBox.svelte';
	import DealSummary from '$lib/games/kontab/DealSummary.svelte';
	import GameOver from '$lib/games/kontab/GameOver.svelte';

	let previewCard = $state<Card | null>(null);

	const game = $derived(kontabState.game);

	const OPP_POS: Record<number, ('top' | 'left' | 'right')[]> = {
		1: ['top'],
		2: ['left', 'right'],
		3: ['left', 'top', 'right']
	};
	const seatPositions = $derived(OPP_POS[(game?.num_players ?? 2) - 1] ?? ['top']);

	const previewCaptured = $derived.by(() => {
		if (!previewCard || !kontabState.isHumanTurn) return [];
		return kontabState.moveFor(previewCard)?.captures.flat() ?? [];
	});

	const lastCaptured = $derived(kontabState.lastEvent?.captured ?? []);
	const tableHighlight = $derived(previewCaptured.length ? previewCaptured : lastCaptured);

	onMount(() => {
		kontabNames.load();
		kontabState.resumeClock();
		if (!kontabState.game) void kontabState.newGame();
	});
	onDestroy(() => kontabState.pauseClock());
</script>

<div class="page" data-testid="kontab-page">
	{#if kontabState.error}
		<p class="error" data-testid="kontab-error">{kontabState.error}</p>
		{#if !game}
			<button class="retry" data-testid="kontab-retry" disabled={kontabState.busy} onclick={() => kontabState.newGame()}>
				Try again
			</button>
		{/if}
	{/if}

	{#if game}
		<div class="arena" data-testid="kontab-opponents">
			<div class="hud hud-left">
				<Controls
					numPlayers={kontabState.numPlayers}
					target={kontabState.target}
					busy={kontabState.busy}
					onnew={(n, t) => kontabState.newGame(n, t)}
				>
					{#snippet names()}
						<NameSettings />
					{/snippet}
				</Controls>
			</div>
			<div class="hud hud-right">
				<ScoreBoard {game} />
			</div>

			{#each Array.from({ length: game.num_players - 1 }, (_, i) => i + 1) as seat (seat)}
				<OpponentSeat
					{game}
					{seat}
					thinking={kontabState.thinking}
					position={seatPositions[seat - 1] ?? 'top'}
					captured={kontabState.krugCaptures[seat] ?? []}
				/>
			{/each}

			<div class="talon">
				<Table cards={game.table} highlighted={tableHighlight} />
			</div>

			<section class="me">
				<Hand
					cards={sortHand(game.hands[0])}
					enabled={kontabState.isHumanTurn}
					overlap={true}
					onplay={(c) => kontabState.playCard(c)}
					onpreview={(c) => (previewCard = c)}
				/>
				<div class="me-capwrap">
					<CaptureBox cards={kontabState.krugCaptures[0] ?? []} />
				</div>
			</section>

		</div>

	{/if}

	{#if kontabState.lastEvent?.is_tabla}
		<div class="tabla-flash" data-testid="kontab-tabla">Sweep! +10</div>
	{/if}
</div>

{#if game && kontabState.showDealSummary}
	<DealSummary
		{game}
		breakdown={kontabState.dealSummary?.deal_breakdown ?? null}
		oncontinue={() => kontabState.continueDeal()}
		busy={kontabState.busy}
	/>
{/if}

{#if game && game.phase.kind === 'game_over'}
	<GameOver {game} loser={game.phase.loser} onnew={() => kontabState.newGame()} busy={kontabState.busy} />
{/if}

<style>
	.page {
		max-width: 1400px;
		height: 100vh;
		margin: 0 auto;
		padding: 1rem 1.25rem;
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		overflow: hidden;
	}

	/* HUD overlays inside the arena corners */
	.hud {
		position: absolute;
		top: 0.9rem;
		z-index: 15;
	}

	.hud-left {
		left: 0.9rem;
	}

	.hud-right {
		right: 0.9rem;
	}

	.error {
		color: #e06666;
		font-size: 0.85rem;
	}

	.retry {
		align-self: flex-start;
		background: #207959;
		color: #e9e1e1;
		border: none;
		border-radius: 6px;
		padding: 0.5rem 1.1rem;
		font-family: inherit;
		font-weight: 600;
		font-size: 0.85rem;
		cursor: pointer;
	}

	.retry:disabled {
		opacity: 0.5;
		cursor: default;
	}

	/* ===== Hearts arena: rectangle of 4 hands around the talon ===== */
	.arena {
		position: relative;
		flex: 1;
		min-height: 0;
		overflow: hidden;
		border-radius: 22px;
		display: grid;
		grid-template-columns: auto 1fr auto;
		grid-template-rows: auto 1fr auto;
		grid-template-areas:
			'.    top    .'
			'left center right'
			'.    me     .';
		align-items: center;
		justify-items: center;
		gap: 0.5rem;
		padding: 0.75rem 1.25rem;
		/* modern: dark radial glow + accent inner border */
		background: radial-gradient(
			80% 65% at 50% 48%,
			color-mix(in srgb, var(--color-accent) 9%, var(--color-surface)) 0%,
			var(--color-surface) 55%,
			var(--color-bg) 100%
		);
		box-shadow:
			inset 0 0 0 1px color-mix(in srgb, var(--color-accent) 18%, transparent),
			inset 0 0 60px rgba(0, 0, 0, 0.45);
	}

	.talon {
		grid-area: center;
		/* talon cards: still fit two rows vertically with hand + top seat */
		--lg-w: clamp(78px, 13vmin, 168px);
		--lg-h: calc(var(--lg-w) * 1.452);
	}

	.me {
		grid-area: me;
		position: relative;
		/* my hand: the big, prominent cards */
		--lg-w: clamp(90px, 14vmin, 185px);
		--lg-h: calc(var(--lg-w) * 1.452);
	}

	/* human capture box: beside the hand (right), absolute so it never shifts
	   the hand layout */
	.me-capwrap {
		position: absolute;
		left: calc(100% + 0.6rem);
		top: 50%;
		transform: translateY(-50%);
		z-index: 12;
		pointer-events: none;
	}


	.tabla-flash {
		position: fixed;
		top: 1.5rem;
		left: 50%;
		transform: translateX(-50%);
		background: var(--color-accent);
		color: var(--color-bg);
		font-weight: 700;
		padding: 0.4rem 1rem;
		border-radius: 8px;
		z-index: 70;
	}
</style>
