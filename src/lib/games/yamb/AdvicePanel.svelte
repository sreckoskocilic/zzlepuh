<script lang="ts">
	import { COLUMNS, ROW_LABELS, type Advice, type Landing } from '$lib/types/yamb';

	interface Props {
		advice: Advice | null;
		thinking: boolean;
		rolled: boolean;
	}

	let { advice, thinking, rolled }: Props = $props();

	interface Option {
		label: string;
		value: number;
		detail?: string;
	}

	const landing = (l: Landing) =>
		`${ROW_LABELS[l.row]}·${COLUMNS[l.col].name} ${Math.round(l.chance * 100)}% (≈${Math.round(l.avg_score)})`;

	const options = $derived.by<Option[]>(() => {
		if (!advice) return [];
		const writes = advice.writes.map((w) => ({
			label: `Write ${w.score} in ${ROW_LABELS[w.row]} · ${COLUMNS[w.col].name}`,
			value: w.expected_total
		}));
		const holds = advice.holds.map((h) => ({
			label: h.keep.length ? `Hold ${h.keep.join(' ')} and throw again` : 'Throw all white dice again',
			value: h.expected_total,
			detail: h.outcomes.length ? `likely ends in ${h.outcomes.map(landing).join(' · ')}` : undefined
		}));
		return [...writes, ...holds].sort((a, b) => b.value - a.value).slice(0, 6);
	});
</script>

<section class="advice" data-testid="yamb-advice">
	{#if !rolled}
		<p class="idle">Advice appears after each throw.</p>
	{:else if options.length}
		<p class="tag">Best move</p>
		<p class="best" data-testid="yamb-best">{options[0].label}</p>
		{#if options[0].detail}
			<p class="detail" data-testid="yamb-best-detail">{options[0].detail}</p>
		{/if}
		<p class="tag alt">Alternatives — points lost vs. the best move</p>
		<ol>
			{#each options.slice(1) as o (o.label)}
				<li>
					<div class="line">
						<span>{o.label}</span>
						<span class="delta">−{(options[0].value - o.value).toFixed(1)}</span>
					</div>
					{#if o.detail}
						<p class="detail">{o.detail}</p>
					{/if}
				</li>
			{/each}
		</ol>
	{:else if thinking}
		<p class="idle">Calculating…</p>
	{/if}
</section>

<style>
	.advice {
		background: var(--color-surface);
		border: 1px solid var(--color-border-cell);
		border-radius: 10px;
		padding: 0.9rem 1rem;
		min-height: 11rem;
		width: 100%;
	}

	.tag {
		font-size: 0.68rem;
		text-transform: uppercase;
		letter-spacing: 0.06em;
		color: var(--color-text-muted);
	}

	.tag.alt {
		margin-top: 0.8rem;
		margin-bottom: 0.3rem;
	}

	.best {
		font-size: 1.15rem;
		font-weight: 700;
		color: var(--color-accent);
		background: var(--color-accent-dim);
		border-radius: 6px;
		padding: 0.45rem 0.6rem;
		margin-top: 0.2rem;
	}

	ol {
		list-style: none;
		padding: 0;
		margin: 0;
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		font-size: 0.85rem;
		color: var(--color-text-primary);
	}

	.line {
		display: flex;
		justify-content: space-between;
		gap: 1rem;
	}

	.detail {
		font-size: 0.72rem;
		color: var(--color-text-muted);
		margin-top: 0.1rem;
	}

	.delta {
		color: var(--color-error);
		font-variant-numeric: tabular-nums;
	}

	.idle {
		color: var(--color-text-muted);
		font-size: 0.9rem;
	}
</style>
