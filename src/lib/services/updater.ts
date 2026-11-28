import { check, type Update } from '@tauri-apps/plugin-updater';
import { relaunch } from '@tauri-apps/plugin-process';
import { info, error } from '@tauri-apps/plugin-log';

export type UpdatePhase =
	| { kind: 'checking' }
	| { kind: 'downloading'; version: string; percent: number | null }
	| { kind: 'idle' };

const CHECK_TIMEOUT_MS = 5000;
const DOWNLOAD_TIMEOUT_MS = 120_000;

let running = false;

export function updatesSupported(): boolean {
	return typeof window !== 'undefined'
		&& '__TAURI_INTERNALS__' in window
		&& /Windows/i.test(navigator.userAgent);
}

function withTimeout<T>(p: Promise<T>, ms: number): Promise<T> {
	return Promise.race([
		p,
		new Promise<T>((_, reject) => setTimeout(() => reject(new Error(`timed out after ${ms} ms`)), ms))
	]);
}

export async function runUpdate(onPhase: (phase: UpdatePhase) => void): Promise<void> {
	if (!updatesSupported() || running) {
		onPhase({ kind: 'idle' });
		return;
	}
	running = true;
	onPhase({ kind: 'checking' });

	try {
		await info('[updater] checking…');
		const update: Update | null = await withTimeout(check({ timeout: CHECK_TIMEOUT_MS }), CHECK_TIMEOUT_MS + 1000);
		if (!update) {
			await info('[updater] no update (already latest)');
			onPhase({ kind: 'idle' });
			return;
		}
		await info(`[updater] found ${update.currentVersion} → ${update.version}; downloading…`);
		let total = 0;
		let received = 0;
		onPhase({ kind: 'downloading', version: update.version, percent: null });
		await update.downloadAndInstall((ev) => {
			if (ev.event === 'Started') total = ev.data.contentLength ?? 0;
			if (ev.event === 'Progress') received += ev.data.chunkLength;
			const percent = total > 0 ? Math.min(100, Math.round((received / total) * 100)) : null;
			onPhase({ kind: 'downloading', version: update.version, percent });
		}, { timeout: DOWNLOAD_TIMEOUT_MS });
		// The Windows installer exits the app itself; this only runs if it didn't.
		await info(`[updater] installed ${update.version}; relaunching…`);
		await relaunch();
	} catch (err) {
		await error(`[updater] FAILED: ${err instanceof Error ? err.message : String(err)}`).catch(() => {});
		onPhase({ kind: 'idle' });
	} finally {
		running = false;
	}
}
