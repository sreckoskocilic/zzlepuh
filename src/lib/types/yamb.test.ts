import { describe, expect, it } from 'vitest';
import { emptySheet, isSheet, keepIndices } from './yamb';

describe('keepIndices', () => {
	it('maps kept faces onto die positions once each', () => {
		expect(keepIndices([4, 2, 4, 6, 4], [4, 4])).toEqual([0, 2]);
		expect(keepIndices([1, 2, 3, 4, 5], [])).toEqual([]);
	});
});

describe('isSheet', () => {
	it('accepts a fresh sheet and rejects malformed ones', () => {
		expect(isSheet(emptySheet())).toBe(true);
		expect(isSheet([[1, 2]])).toBe(false);
		const bad = emptySheet();
		bad[0][0] = 99;
		expect(isSheet(bad)).toBe(false);
	});
});
