<script lang="ts">
	interface Props {
		value: number | null;
		face?: string;
		pip?: string;
		selected?: boolean;
		keep?: boolean;
		testid?: string;
		onclick?: () => void;
	}

	let { value, face = '#f4f4f4', pip = '#111', selected = false, keep = false, testid, onclick }: Props = $props();

	const PIPS: Record<number, number[]> = {
		1: [4],
		2: [2, 6],
		3: [2, 4, 6],
		4: [0, 2, 6, 8],
		5: [0, 2, 4, 6, 8],
		6: [0, 2, 3, 5, 6, 8]
	};
	const on = $derived(new Set(value ? PIPS[value] : []));
</script>

<button
	type="button"
	class="die"
	class:selected
	class:keep
	class:empty={value === null}
	style:--face={face}
	style:--pip={pip}
	data-testid={testid}
	data-value={value ?? ''}
	{onclick}
>
	{#each Array.from({ length: 9 }, (_, i) => i) as i (i)}
		<span class="spot" class:on={on.has(i)}></span>
	{/each}
</button>

<style>
	.die {
		width: 52px;
		height: 52px;
		padding: 7px;
		border-radius: 10px;
		border: 3px solid transparent;
		background: var(--face);
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		grid-template-rows: repeat(3, 1fr);
		place-items: center;
		cursor: pointer;
		box-shadow: 0 2px 6px rgba(0, 0, 0, 0.5);
	}

	.die.empty {
		opacity: 0.35;
	}

	.die.selected {
		border-color: var(--color-accent);
		box-shadow: 0 0 0 2px var(--color-accent);
	}

	.die.keep {
		outline: 3px solid var(--color-accent-light);
		outline-offset: 3px;
	}

	.spot {
		width: 9px;
		height: 9px;
		border-radius: 50%;
	}

	.spot.on {
		background: var(--pip);
	}
</style>
