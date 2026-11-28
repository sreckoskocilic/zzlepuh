import { invoke } from '@tauri-apps/api/core';

export interface PoolStatus {
	game: string;
	size: number;
	difficulty: string;
	ready: boolean;
}

export async function getPuzzlePoolStatus(): Promise<PoolStatus[]> {
	return (await invoke<PoolStatus[] | null>('puzzle_pool_status')) ?? [];
}
