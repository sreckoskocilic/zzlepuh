<script lang="ts">
	import { onMount } from 'svelte';
	import { yambState } from '$lib/games/yamb/state.svelte';
	import { keepIndices } from '$lib/types/yamb';
	import ScoreSheet from '$lib/games/yamb/ScoreSheet.svelte';
	import DiceTray from '$lib/games/yamb/DiceTray.svelte';
	import AdvicePanel from '$lib/games/yamb/AdvicePanel.svelte';

	let newColumns = $state(4);
	let confirming = $state(false);
	let confirmTimer: ReturnType<typeof setTimeout> | undefined;

	function startNew() {
		const inProgress = yambState.history.length > 0 && !yambState.finished;
		if (inProgress && !confirming) {
			confirming = true;
			clearTimeout(confirmTimer);
			confirmTimer = setTimeout(() => (confirming = false), 3000);
			return;
		}
		confirming = false;
		clearTimeout(confirmTimer);
		yambState.newGame(newColumns);
	}

	onMount(() => {
		yambState.load();
		newColumns = yambState.columns;
	});

	const suggested = $derived.by(() => {
		const a = yambState.advice;
		const hold = a?.holds[0];
		if (!yambState.showAdvice || !a || !hold || hold.expected_total <= a.writes[0].expected_total) return [];
		return keepIndices(yambState.whites, hold.keep);
	});
</script>

<div class="page" data-testid="yamb-page">
	<div class="left">
		<ScoreSheet
			sheet={yambState.sheet}
			advice={yambState.canWrite ? yambState.advice : null}
			summary={yambState.summary}
			columns={yambState.columns}
			onwrite={(c, r) => yambState.write(c, r)}
		/>
	</div>

	<div class="right">
		<div class="stats">
			<div>
				<span class="lbl">Score</span>
				<span class="num" data-testid="yamb-total">{yambState.summary?.total ?? 0}</span>
			</div>
			{#if yambState.showAdvice}
				<div>
					<span class="lbl">Expected</span>
					<span class="num">{(yambState.advice?.expected_total ?? yambState.summary?.expected_total ?? 0).toFixed(0)}</span>
				</div>
			{/if}
			<div title="Expected points given up by not playing the best option">
				<span class="lbl">Missed</span>
				<span class="num missed" data-testid="yamb-missed">{yambState.missed.toFixed(1)}</span>
			</div>
		</div>
		{#if yambState.lastLoss}
			<p class="last">Last write cost {yambState.lastLoss.toFixed(1)} expected points.</p>
		{/if}

		{#if yambState.finished}
			<p class="done" data-testid="yamb-finished">Game over: {yambState.summary?.total ?? 0} points.</p>
		{:else}
			<DiceTray
				whites={yambState.whites}
				colored={yambState.colored}
				held={yambState.held}
				{suggested}
				roll={yambState.roll}
				columns={yambState.columns}
				canThrow={yambState.canThrow}
				started={yambState.history.length > 0}
				ontoggle={(i) => yambState.toggleHold(i)}
				onthrow={() => yambState.throwDice()}
			/>
		{/if}

		{#if yambState.showAdvice && !yambState.finished}
			<AdvicePanel advice={yambState.advice} thinking={yambState.thinking} rolled={yambState.roll > 0} />
		{/if}

		{#if yambState.error}
			<p class="error" data-testid="yamb-error">{yambState.error}</p>
		{/if}

		<label class="toggle">
			<input
				type="checkbox"
				data-testid="yamb-show-advice"
				checked={yambState.showAdvice}
				onchange={(e) => yambState.setShowAdvice(e.currentTarget.checked)}
			/>
			Show advice
		</label>

		<div class="actions">
			<button type="button" data-testid="yamb-undo" disabled={!yambState.history.length} onclick={() => yambState.undo()}>
				Undo write
			</button>
			<select bind:value={newColumns} data-testid="yamb-columns">
				{#each [1, 2, 3, 4] as n (n)}
					<option value={n}>{n} {n === 1 ? 'column' : 'columns'}</option>
				{/each}
			</select>
			<button
				type="button"
				data-testid="yamb-new"
				class:warn={confirming}
				onclick={startNew}
			>
				{confirming ? 'Click again to discard' : 'New game'}
			</button>
		</div>
	</div>
</div>

<style>
	.page {
		display: flex;
		gap: 2rem;
		padding: 1.25rem 1.5rem;
		align-items: flex-start;
		justify-content: center;
		min-height: 100vh;
	}

	.right {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.9rem;
		width: 400px;
	}

	.stats {
		display: flex;
		gap: 1.5rem;
	}

	.stats div {
		display: flex;
		flex-direction: column;
		align-items: center;
	}

	.lbl {
		font-size: 0.7rem;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		color: var(--color-text-muted);
	}

	.num {
		font-size: 1.4rem;
		font-weight: 700;
		color: var(--color-text-primary);
		font-variant-numeric: tabular-nums;
	}

	.missed {
		color: var(--color-error);
	}

	.last,
	.toggle {
		font-size: 0.8rem;
		color: var(--color-text-muted);
	}

	.toggle {
		display: flex;
		gap: 0.4rem;
		align-items: center;
		cursor: pointer;
	}

	.done {
		font-size: 1.2rem;
		font-weight: 700;
		color: var(--color-accent);
	}

	.error {
		color: var(--color-error);
		font-size: 0.85rem;
	}

	.actions {
		display: flex;
		gap: 0.5rem;
	}

	.actions select,
	.actions button {
		background: var(--color-surface);
		color: var(--color-text-primary);
		border: 1px solid var(--color-border-cell);
		border-radius: 6px;
		padding: 0.45rem 1rem;
		font-family: inherit;
		font-weight: 600;
		cursor: pointer;
	}

	.actions button.warn {
		border-color: var(--color-error);
		color: var(--color-error);
	}

	.actions button:disabled {
		opacity: 0.4;
		cursor: default;
	}
</style>
