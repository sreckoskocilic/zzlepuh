import { getPuzzlePoolStatus, type PoolStatus } from '$lib/services/pool-tauri';

const POLL_MS = 1000;

class PuzzlePoolStore {
	private status = $state<PoolStatus[]>([]);
	private poll: ReturnType<typeof setInterval> | null = null;
	private watchers = 0;

	/** Unpooled combinations are always ready; pooled ones once the background worker has one. */
	isReady(game: string, size: number, difficulty: string): boolean {
		const s = this.status.find((p) => p.game === game && p.size === size && p.difficulty === difficulty);
		return !s || s.ready;
	}

	watch(): () => void {
		this.watchers++;
		if (!this.poll) {
			void this.refresh();
			this.poll = setInterval(() => void this.refresh(), POLL_MS);
		}
		return () => {
			if (--this.watchers > 0 || !this.poll) return;
			clearInterval(this.poll);
			this.poll = null;
		};
	}

	async refresh(): Promise<void> {
		try {
			this.status = await getPuzzlePoolStatus();
		} catch {
			this.status = [];
		}
	}
}

export const puzzlePool = new PuzzlePoolStore();
