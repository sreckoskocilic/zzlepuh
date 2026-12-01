<script lang="ts">
	import { COLUMNS } from '$lib/types/yamb';
	import Die from './Die.svelte';

	interface Props {
		whites: number[];
		colored: number[];
		held: boolean[];
		suggested: number[];
		roll: number;
		columns: number;
		canThrow: boolean;
		started: boolean;
		ontoggle: (i: number) => void;
		onthrow: () => void;
	}

	let { whites, colored, held, suggested, roll, columns, canThrow, started, ontoggle, onthrow }: Props = $props();
</script>

<div class="tray" data-testid="yamb-dice">
	{#if roll === 0}
		<p class="hint">{started ? 'Written. Start the next turn.' : 'Start the game with the first throw.'}</p>
	{:else}
		<div class="row">
			{#each whites as v, i (i)}
				<div class="slot" class:held={held[i]}>
					<Die value={v} selected={held[i]} keep={suggested.includes(i)} testid="yamb-white-{i}" onclick={() => ontoggle(i)} />
				</div>
			{/each}
		</div>
		<div class="row">
			{#each colored.slice(0, columns) as v, i (i)}
				<Die value={v} face={COLUMNS[i].die} pip={COLUMNS[i].pip} testid="yamb-colored-{i}" />
			{/each}
		</div>
		{#if roll < 3}
			<p class="hint">Click white dice to hold them, then throw again — or write into a cell.</p>
		{:else}
			<p class="hint">Last throw: write into a cell.</p>
		{/if}
	{/if}

	<button type="button" class="throw" data-testid="yamb-throw" disabled={!canThrow} onclick={onthrow}>
		{roll === 0 ? (started ? 'Next turn' : 'Start game') : roll < 3 ? `Throw again (${roll + 1}/3)` : 'No throws left'}
	</button>
</div>

<style>
	.tray {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.7rem;
		min-height: 13rem;
		justify-content: center;
	}

	.row {
		display: flex;
		gap: 0.6rem;
	}

	.slot {
		transition: transform 0.12s;
	}

	.slot.held {
		transform: translateY(-8px);
	}

	.hint {
		font-size: 0.78rem;
		color: var(--color-text-muted);
		text-align: center;
	}

	.throw {
		background: var(--color-accent);
		color: var(--color-bg-primary);
		border: none;
		border-radius: 8px;
		padding: 0.6rem 1.6rem;
		font-family: inherit;
		font-weight: 700;
		font-size: 0.95rem;
		cursor: pointer;
	}

	.throw:disabled {
		opacity: 0.4;
		cursor: default;
	}
</style>
