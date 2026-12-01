<script lang="ts">
	import { COLUMNS, ROW_LABELS, type Advice, type Sheet, type SheetSummary, type WriteOption } from '$lib/types/yamb';

	interface Props {
		sheet: Sheet;
		advice: Advice | null;
		summary: SheetSummary | null;
		columns: number;
		onwrite: (col: number, row: number) => void;
	}

	let { sheet, advice, summary, columns, onwrite }: Props = $props();

	const shown = $derived(COLUMNS.slice(0, columns));

	const options = $derived(
		Object.fromEntries((advice?.writes ?? []).map((w) => [`${w.col}:${w.row}`, w])) as Record<string, WriteOption>
	);

	const SUMS: Record<number, (c: SheetSummary['columns'][number]) => string> = {
		5: (c) => `${c.upper}${c.bonus ? ' +30' : ''}`,
		7: (c) => `${c.max_min}`,
		11: (c) => `${c.lower}`
	};
</script>

<table class="sheet" data-testid="yamb-sheet">
	<thead>
		<tr>
			<th></th>
			{#each shown as col (col.name)}
				<th class="head" style:background={col.die}></th>
			{/each}
		</tr>
	</thead>
	<tbody>
		{#each ROW_LABELS as label, r (label)}
			<tr>
				<th>{label}</th>
				{#each shown as col, c (col.name)}
					{@const value = sheet[c][r]}
					{@const opt = options[`${c}:${r}`]}
					<td style:background={col.cell}>
						{#if value !== null}
							<span class="written" data-testid="yamb-cell-{c}-{r}">{value}</span>
						{:else if opt}
							<button
								type="button"
								class="option"
								data-testid="yamb-cell-{c}-{r}"
								aria-label="Write {opt.score}"
								onclick={() => onwrite(c, r)}
							></button>
						{:else}
							<span class="blank" data-testid="yamb-cell-{c}-{r}"></span>
						{/if}
					</td>
				{/each}
			</tr>
			{#if SUMS[r]}
				<tr class="sum">
					<th>∑</th>
					{#each shown as col, c (col.name)}
						<td>{summary ? SUMS[r](summary.columns[c]) : ''}</td>
					{/each}
				</tr>
			{/if}
		{/each}
		<tr class="sum total">
			<th>Total</th>
			{#each shown as col, c (col.name)}
				<td>{summary?.columns[c].total ?? ''}</td>
			{/each}
		</tr>
	</tbody>
</table>

<style>
	.sheet {
		border-collapse: collapse;
		font-variant-numeric: tabular-nums;
	}

	th,
	td {
		border: 1px solid #333;
		height: 2rem;
		text-align: center;
	}

	th {
		background: #3d3d3d;
		color: #eee;
		font-weight: 500;
		padding: 0 0.7rem;
		min-width: 5.5rem;
	}

	.head {
		height: 0.6rem;
		min-width: 0;
		padding: 0;
	}

	td {
		width: 6.2rem;
		color: #fff;
	}

	.written {
		font-weight: 700;
		font-size: 1.05rem;
	}

	.option {
		width: 100%;
		height: 100%;
		background: transparent;
		border: 2px solid transparent;
		cursor: pointer;
	}

	.option:hover {
		border-color: rgba(255, 255, 255, 0.5);
	}

	.sum td,
	.sum th {
		background: #2a2a2a;
		color: #ccc;
		font-size: 0.85rem;
	}

	.total td {
		font-weight: 700;
		color: #fff;
	}
</style>
