import { invoke } from '@tauri-apps/api/core';
import type { Advice, Sheet, SheetSummary } from '$lib/types/yamb';

export async function yambAdvice(sheet: Sheet, white: number[], colored: number[], roll: number): Promise<Advice> {
	return invoke<Advice>('yamb_advice', { sheet, white, colored, roll });
}

export async function yambSummary(sheet: Sheet): Promise<SheetSummary> {
	return invoke<SheetSummary>('yamb_summary', { sheet });
}
