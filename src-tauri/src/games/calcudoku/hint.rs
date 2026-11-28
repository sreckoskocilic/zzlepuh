use std::time::Duration;

use super::solver;
use super::types::*;

const SOLVE_TIMEOUT: Duration = Duration::from_secs(5);

pub fn get_hint(
    puzzle: &CalcudokuPuzzle,
    player_grid: &[Vec<u8>],
) -> Option<CalcudokuHint> {
    let solution = solver::solve_with_partial_timed(puzzle, None, SOLVE_TIMEOUT)?;

    let n = puzzle.size;
    let cells = || (0..n).flat_map(|r| (0..n).map(move |c| (r, c)));

    if let Some((r, c)) = cells().find(|&(r, c)| player_grid[r][c] != 0 && player_grid[r][c] != solution[r][c]) {
        return Some(CalcudokuHint {
            row: r,
            col: c,
            value: solution[r][c],
            reason: format!("This cell is wrong — it should be {}", solution[r][c]),
            is_correction: true,
        });
    }

    cells()
        .find(|&(r, c)| player_grid[r][c] == 0)
        .map(|(r, c)| CalcudokuHint {
            row: r,
            col: c,
            value: solution[r][c],
            reason: format!("This cell should be {}", solution[r][c]),
            is_correction: false,
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::calcudoku::generator;

    #[test]
    fn test_hint_returns_valid() {
        let sol = generator::generate(4, "easy").unwrap();
        let player_grid = vec![vec![0u8; 4]; 4];
        let hint = get_hint(&sol.puzzle, &player_grid);
        assert!(hint.is_some());
        let h = hint.unwrap();
        assert_eq!(h.value, sol.solution[h.row][h.col]);
    }

    #[test]
    fn test_hint_skips_filled_cells() {
        let sol = generator::generate(4, "easy").unwrap();
        let mut grid = vec![vec![0u8; 4]; 4];
        grid[0][0] = sol.solution[0][0];
        let hint = get_hint(&sol.puzzle, &grid);
        assert!(hint.is_some());
        let h = hint.unwrap();
        assert!(h.row != 0 || h.col != 0);
        assert_eq!(h.value, sol.solution[h.row][h.col]);
    }

    #[test]
    fn test_hint_none_when_complete() {
        let sol = generator::generate(4, "easy").unwrap();
        let hint = get_hint(&sol.puzzle, &sol.solution);
        assert!(hint.is_none());
    }

    #[test]
    fn test_hint_corrects_wrong_cell() {
        let sol = generator::generate(4, "easy").unwrap();
        let mut grid = vec![vec![0u8; 4]; 4];
        grid[1][2] = sol.solution[1][2] % 4 + 1;
        let h = get_hint(&sol.puzzle, &grid).unwrap();
        assert!(h.is_correction);
        assert_eq!((h.row, h.col), (1, 2));
        assert_eq!(h.value, sol.solution[1][2]);
    }
}
