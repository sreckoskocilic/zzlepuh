import { describe, it, expect, vi, beforeEach } from 'vitest';

type Files = Record<string, Record<string, unknown>>;
let files: Files;
let present: boolean;

vi.mock('@tauri-apps/plugin-log', () => ({ error: vi.fn(async () => {}) }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn(async () => present) }));
vi.mock('@tauri-apps/plugin-store', () => ({
	load: vi.fn(async (name: string) => {
		const cache = { ...(files[name] ?? {}) };
		return {
			get: async (k: string) => cache[k],
			set: async (k: string, v: unknown) => void (cache[k] = v),
			length: async () => Object.keys(cache).length,
			entries: async () => Object.entries(cache),
			save: async () => void (files[name] = { ...cache })
		};
	})
}));

async function freshModule() {
	vi.resetModules();
	return import('./persistence');
}

beforeEach(() => {
	files = {};
	present = false;
});

describe('persistence', () => {
	it('fresh install: stamps both files and stores data', async () => {
		const { getData, setData } = await freshModule();
		expect(await getData('theme')).toBeNull();
		await setData('theme', 'ocean');
		expect(files['zzlepuh-data.json']).toEqual({ __schemaVersion: 1, theme: 'ocean' });
		expect(files['zzlepuh-data.bak.json']).toEqual({ __schemaVersion: 1, theme: 'ocean' });
	});

	it('restores the primary from the mirror when the primary opens empty', async () => {
		files['zzlepuh-data.bak.json'] = { __schemaVersion: 1, theme: 'ember' };
		const { getData } = await freshModule();
		expect(await getData('theme')).toBe('ember');
		expect(files['zzlepuh-data.json']).toMatchObject({ theme: 'ember' });
	});

	it('both files unreadable: refuses to read and writes nothing', async () => {
		present = true;
		const { getData, setData } = await freshModule();
		await expect(getData('theme')).rejects.toThrow();
		await setData('theme', 'ocean');
		expect(files).toEqual({});
	});
});
