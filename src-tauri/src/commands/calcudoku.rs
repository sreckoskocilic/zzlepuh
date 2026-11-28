use crate::games::calcudoku::{generator, hint, solver, types::*};

/// Largest legal cage. The generator never exceeds 4 cells (hard difficulty);
/// 6 leaves headroom while keeping the solver's per-cage `enumerate_combos`
/// (O(domain^cells)) cheap. Without this cap a tampered IPC puzzle could ship a
/// single huge cage and spin the solver effectively forever — the 5s deadline
/// only guards backtracking, not the propagation pass that runs first.
const MAX_CAGE_CELLS: usize = 6;

/// Structural validation of a puzzle arriving over IPC, before any solver runs.
/// Guards size range, cage size, and that the cages form an exact partition of
/// the grid (every cell covered exactly once — no gaps, no overlaps). Rejecting
/// malformed shapes here closes the IPC-puzzle DoS and cheat-vector classes.
fn puzzle_is_valid_shape(puzzle: &CalcudokuPuzzle) -> bool {
    let n = puzzle.size;
    if !(4..=9).contains(&n) {
        return false;
    }

    let mut covered = vec![vec![false; n]; n];
    for cage in &puzzle.cages {
        if cage.cells.is_empty() || cage.cells.len() > MAX_CAGE_CELLS {
            return false;
        }
        for &(r, c) in &cage.cells {
            if r >= n || c >= n || covered[r][c] {
                return false; // out of bounds or duplicate/overlapping cell
            }
            covered[r][c] = true;
        }
    }

    // Every cell must belong to exactly one cage.
    covered.iter().all(|row| row.iter().all(|&v| v))
}

#[tauri::command]
pub async fn generate_calcudoku_puzzle(
    difficulty: String,
    size: Option<usize>,
) -> Result<CalcudokuPuzzle, String> {
    let size = size.unwrap_or(6).clamp(4, 9);

    tauri::async_runtime::spawn_blocking(move || {
        generator::generate(size, &difficulty)
            .map(|sol| sol.puzzle)
            .ok_or_else(|| "Failed to generate puzzle after max attempts".to_string())
    })
    .await
    .map_err(|e| format!("Task failed: {}", e))?
}

#[tauri::command]
pub fn validate_calcudoku_solution(
    player_grid: Vec<Vec<u8>>,
    puzzle: CalcudokuPuzzle,
) -> bool {
    let n = puzzle.size;
    if player_grid.len() != n {
        return false;
    }
    if player_grid.iter().any(|row| row.len() != n) {
        return false;
    }
    if !puzzle_is_valid_shape(&puzzle) {
        return false;
    }

    solver::is_valid_solution(&player_grid, &puzzle)
}

#[tauri::command]
pub async fn get_calcudoku_hint(
    player_grid: Vec<Vec<u8>>,
    puzzle: CalcudokuPuzzle,
) -> Option<CalcudokuHint> {
    let n = puzzle.size;
    if player_grid.len() != n {
        return None;
    }
    if player_grid.iter().any(|row| row.len() != n) {
        return None;
    }
    if !puzzle_is_valid_shape(&puzzle) {
        return None;
    }

    // Off the async reactor: the hint solver can spin to its deadline.
    tauri::async_runtime::spawn_blocking(move || hint::get_hint(&puzzle, &player_grid))
        .await
        .ok()
        .flatten()
}

#[tauri::command]
pub async fn check_calcudoku_errors(
    player_grid: Vec<Vec<u8>>,
    puzzle: CalcudokuPuzzle,
) -> Vec<(usize, usize)> {
    let n = puzzle.size;
    if player_grid.len() != n {
        return vec![];
    }
    if player_grid.iter().any(|row| row.len() != n) {
        return vec![];
    }
    if !puzzle_is_valid_shape(&puzzle) {
        return vec![];
    }

    // Off the async reactor: solve_timed can spin up to its 5s deadline.
    tauri::async_runtime::spawn_blocking(move || {
        let Some(solution) = solver::solve_timed(&puzzle, std::time::Duration::from_secs(5)) else {
            return vec![];
        };

        let mut errors = Vec::new();
        for r in 0..n {
            for c in 0..n {
                if player_grid[r][c] > 0 && player_grid[r][c] != solution[r][c] {
                    errors.push((r, c));
                }
            }
        }
        errors
    })
    .await
    .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_test_puzzle() -> (Vec<Vec<u8>>, CalcudokuPuzzle) {
        let sol = generator::generate(4, "easy").expect("generate test puzzle");
        (sol.solution, sol.puzzle)
    }

    #[test]
    fn test_validate_correct() {
        let (solution, puzzle) = make_test_puzzle();
        assert!(validate_calcudoku_solution(solution, puzzle));
    }

    #[test]
    fn test_validate_correct_after_json_roundtrip() {
        // Mimic the IPC boundary: puzzle is serialized to JSON (generate -> frontend)
        // then deserialized back (frontend -> validate). Catches any serde mismatch.
        for size in 4..=9 {
            for diff in ["easy", "medium", "hard"] {
                let sol = generator::generate(size, diff).unwrap();
                let json = serde_json::to_string(&sol.puzzle).unwrap();
                let puzzle2: CalcudokuPuzzle = serde_json::from_str(&json).unwrap();
                assert!(
                    validate_calcudoku_solution(sol.solution.clone(), puzzle2),
                    "validate failed after JSON round-trip for size={size} diff={diff}"
                );
            }
        }
    }

    #[test]
    fn test_validate_wrong() {
        let (mut solution, puzzle) = make_test_puzzle();
        let orig = solution[0][0];
        solution[0][0] = if orig == 1 { 2 } else { 1 };
        assert!(!validate_calcudoku_solution(solution, puzzle));
    }

    #[test]
    fn test_validate_rejects_latin_square_that_breaks_a_cage() {
        let (solution, puzzle) = make_test_puzzle();
        // Swapping two columns keeps every row and column a permutation; the puzzle's
        // unique solution means some cage must now fail.
        let swapped: Vec<Vec<u8>> = solution.iter().map(|row| {
            let mut r = row.clone();
            r.swap(0, 1);
            r
        }).collect();
        assert!(!validate_calcudoku_solution(swapped, puzzle));
    }

    #[test]
    fn test_validate_empty() {
        let (_, puzzle) = make_test_puzzle();
        let grid = vec![vec![0u8; 4]; 4];
        assert!(!validate_calcudoku_solution(grid, puzzle));
    }

    #[tokio::test]
    async fn test_hint_returns_something() {
        let (solution, puzzle) = make_test_puzzle();
        let grid = vec![vec![0u8; 4]; 4];
        let hint = get_calcudoku_hint(grid, puzzle).await;
        let h = hint.expect("hint on empty grid");
        assert_eq!(h.value, solution[h.row][h.col], "hint value must match solution");
    }

    #[tokio::test]
    async fn test_check_errors_correct() {
        let (solution, puzzle) = make_test_puzzle();
        let errors = check_calcudoku_errors(solution, puzzle).await;
        assert!(errors.is_empty());
    }

    #[test]
    fn test_validate_wrong_size_grid() {
        let (_, puzzle) = make_test_puzzle();
        let grid = vec![vec![1u8; 3]; 3];
        assert!(!validate_calcudoku_solution(grid, puzzle));
    }

    #[test]
    fn test_validate_duplicate_in_row() {
        let (mut solution, puzzle) = make_test_puzzle();
        solution[0][0] = solution[0][1];
        assert!(!validate_calcudoku_solution(solution, puzzle));
    }

    #[tokio::test]
    async fn test_hint_with_partial_progress() {
        let (solution, puzzle) = make_test_puzzle();
        let mut grid = vec![vec![0u8; 4]; 4];
        grid[0][0] = solution[0][0];
        grid[0][1] = solution[0][1];
        let hint = get_calcudoku_hint(grid.clone(), puzzle).await;
        assert!(hint.is_some());
        let h = hint.unwrap();
        assert!(h.row != 0 || (h.col != 0 && h.col != 1));
    }

    #[tokio::test]
    async fn test_hint_wrong_size_grid() {
        let (_, puzzle) = make_test_puzzle();
        let grid = vec![vec![0u8; 3]; 3];
        assert!(get_calcudoku_hint(grid, puzzle).await.is_none());
    }

    #[tokio::test]
    async fn test_check_errors_empty_grid() {
        let (_, puzzle) = make_test_puzzle();
        let grid = vec![vec![0u8; 4]; 4];
        let errors = check_calcudoku_errors(grid, puzzle).await;
        assert!(errors.is_empty());
    }

    #[tokio::test]
    async fn test_check_errors_wrong() {
        let (mut solution, puzzle) = make_test_puzzle();
        let orig = solution[0][0];
        solution[0][0] = if orig == 1 { 2 } else { 1 };
        let errors = check_calcudoku_errors(solution, puzzle).await;
        assert!(errors.contains(&(0, 0)));
    }
}
