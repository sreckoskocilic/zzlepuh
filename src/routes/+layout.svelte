<script lang="ts">
	import '../app.css';
	import { onMount } from 'svelte';
	import { themeStore } from '$lib/stores/theme.svelte';
	import { runUpdate, updatesSupported, type UpdatePhase } from '$lib/services/updater';
	import Sidebar from '$lib/components/Sidebar.svelte';

	let { children } = $props();

	void themeStore.init();

	let update = $state<UpdatePhase>({ kind: updatesSupported() ? 'checking' : 'idle' });

	onMount(() => {
		void runUpdate((phase) => (update = phase));
	});
</script>

<div class="app-shell">
	<Sidebar />
	<main class="app-content">
		{@render children()}
	</main>
</div>

{#if update.kind !== 'idle'}
	<div class="update-overlay" class:checking={update.kind === 'checking'} data-testid="update-overlay">
		<div class="update-box">
			{#if update.kind === 'checking'}
				<p>Checking for updates…</p>
			{:else}
				<p>Updating to v{update.version}…</p>
				<div class="update-bar"><div class="update-fill" style:width="{update.percent ?? 0}%"></div></div>
				<p class="update-note">The app will restart when it's done.</p>
			{/if}
		</div>
	</div>
{/if}

<style>
	.app-shell {
		display: flex;
		height: 100vh;
		overflow: hidden;
	}

	.app-content {
		flex: 1;
		min-width: 0;
		overflow: hidden;
	}

	.update-overlay {
		position: fixed;
		inset: 0;
		z-index: 1000;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgb(0 0 0 / 0.7);
	}

	/* A fast "no update" answer shouldn't flash a dialog on every launch. */
	.update-overlay.checking {
		background: transparent;
		animation: dim 0s 0.6s forwards;
	}

	.update-overlay.checking .update-box {
		animation: appear 0s 0.6s backwards;
	}

	@keyframes dim {
		to { background: rgb(0 0 0 / 0.7); }
	}

	@keyframes appear {
		from { visibility: hidden; }
	}

	.update-box {
		min-width: 18rem;
		padding: 1.25rem 1.5rem;
		border-radius: 10px;
		background: var(--color-surface);
		border: 1px solid var(--color-border-cell);
		color: var(--color-text-primary);
		text-align: center;
	}

	.update-bar {
		height: 6px;
		margin-top: 0.75rem;
		border-radius: 3px;
		background: var(--color-accent-dim);
		overflow: hidden;
	}

	.update-fill {
		height: 100%;
		background: var(--color-accent);
		transition: width 0.2s;
	}

	.update-note {
		margin-top: 0.75rem;
		font-size: 0.8rem;
		color: var(--color-text-muted);
	}
</style>
