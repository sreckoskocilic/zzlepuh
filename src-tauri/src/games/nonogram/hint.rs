use std::time::Duration;

use super::solver;
use super::types::*;

const SOLVE_TIMEOUT: Duration = Duration::from_secs(5);

pub fn get_hint(
    row_clues: &[Vec<usize>],
    col_clues: &[Vec<usize>],
    player_grid: &[Vec<CellState>],
    rows: usize,
    cols: usize,
) -> Option<NonogramHint> {
    let solution =
        solver::solve_with_partial_timed(row_clues, col_clues, rows, cols, None, SOLVE_TIMEOUT)?;

    let cells = || (0..rows).flat_map(|r| (0..cols).map(move |c| (r, c)));
    let is_wrong = |r: usize, c: usize| match player_grid[r][c] {
        CellState::Filled => !solution[r][c],
        CellState::Marked => solution[r][c],
        CellState::Empty => false,
    };

    if let Some((r, c)) = cells().find(|&(r, c)| is_wrong(r, c)) {
        return Some(NonogramHint {
            row: r,
            col: c,
            filled: solution[r][c],
            reason: "This cell is wrong — correcting it".to_string(),
            is_correction: true,
        });
    }

    cells()
        .find(|&(r, c)| player_grid[r][c] == CellState::Empty)
        .map(|(r, c)| NonogramHint {
            row: r,
            col: c,
            filled: solution[r][c],
            reason: if solution[r][c] {
                "This cell must be filled".to_string()
            } else {
                "This cell must be empty".to_string()
            },
            is_correction: false,
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::nonogram::generator;

    #[test]
    fn test_hint_returns_valid() {
        let sol = generator::generate(5, 5, "easy").unwrap();
        let player_grid = vec![vec![CellState::Empty; 5]; 5];
        let hint = get_hint(
            &sol.puzzle.row_clues,
            &sol.puzzle.col_clues,
            &player_grid,
            5, 5,
        );
        assert!(hint.is_some());
        let h = hint.unwrap();
        assert_eq!(h.filled, sol.solution[h.row][h.col]);
    }

    #[test]
    fn test_hint_none_when_complete() {
        let sol = generator::generate(5, 5, "easy").unwrap();
        let player_grid: Vec<Vec<CellState>> = sol.solution.iter()
            .map(|row| row.iter().map(|&b| {
                if b { CellState::Filled } else { CellState::Marked }
            }).collect())
            .collect();
        let hint = get_hint(
            &sol.puzzle.row_clues,
            &sol.puzzle.col_clues,
            &player_grid,
            5, 5,
        );
        assert!(hint.is_none());
    }

    #[test]
    fn test_hint_corrects_wrong_cell() {
        let sol = generator::generate(5, 5, "easy").unwrap();
        let mut player_grid = vec![vec![CellState::Empty; 5]; 5];
        player_grid[2][3] = if sol.solution[2][3] { CellState::Marked } else { CellState::Filled };
        let h = get_hint(&sol.puzzle.row_clues, &sol.puzzle.col_clues, &player_grid, 5, 5).unwrap();
        assert!(h.is_correction);
        assert_eq!((h.row, h.col), (2, 3));
        assert_eq!(h.filled, sol.solution[2][3]);
    }
}
