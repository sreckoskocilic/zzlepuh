export class UndoStack<M> {
	private history = $state<M[]>([]);
	private redoStack = $state<M[]>([]);

	get canUndo(): boolean {
		return this.history.length > 0;
	}

	get canRedo(): boolean {
		return this.redoStack.length > 0;
	}

	push(move: M): void {
		this.history.push(move);
		this.redoStack = [];
	}

	undo(apply: (move: M) => void): boolean {
		const move = this.history.pop();
		if (move === undefined) return false;
		apply(move);
		this.redoStack.push(move);
		return true;
	}

	redo(apply: (move: M) => void): boolean {
		const move = this.redoStack.pop();
		if (move === undefined) return false;
		apply(move);
		this.history.push(move);
		return true;
	}

	clear(): void {
		this.history = [];
		this.redoStack = [];
	}
}
