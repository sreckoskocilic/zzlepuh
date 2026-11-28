use std::sync::Arc;

use crate::games::nonogram::{generator, hint, pictures, solver, types::*};
use crate::pool::PuzzlePool;
use serde::Serialize;

/// Anonymous catalog entry — no title, so the picker can't spoil the image.
#[derive(Serialize)]
pub struct PictureMeta {
    pub id: String,
    pub rows: usize,
    pub cols: usize,
}

#[tauri::command]
pub fn list_nonogram_pictures() -> Vec<PictureMeta> {
    pictures::CATALOG
        .iter()
        .filter(|p| p.is_good()) // hide ambiguous (not logic-solvable) ones
        .map(|p| PictureMeta {
            id: p.id.to_string(),
            rows: p.rows(),
            cols: p.cols(),
        })
        .collect()
}

#[tauri::command]
pub fn generate_nonogram_picture(id: String) -> Result<NonogramPuzzle, String> {
    let pic = pictures::by_id(&id).ok_or_else(|| format!("Unknown picture: {}", id))?;
    if !pic.is_good() {
        return Err(format!("Picture not solvable by logic: {}", id));
    }
    Ok(pic.to_puzzle())
}

#[tauri::command]
pub async fn generate_nonogram_puzzle(
    pool: tauri::State<'_, Arc<PuzzlePool>>,
    difficulty: String,
    rows: Option<usize>,
    cols: Option<usize>,
) -> Result<NonogramPuzzle, String> {
    let rows = rows.unwrap_or(10).clamp(5, 25);
    let cols = cols.unwrap_or(10).clamp(5, 25);
    if rows == cols {
        if let Some(puzzle) = pool.take_nonogram(rows, &difficulty) {
            return Ok(puzzle);
        }
    }

    tauri::async_runtime::spawn_blocking(move || {
        generator::generate(rows, cols, &difficulty)
            .map(|sol| sol.puzzle)
            .ok_or_else(|| "Failed to generate puzzle after max attempts".to_string())
    })
    .await
    .map_err(|e| format!("Task failed: {}", e))?
}

#[tauri::command]
pub fn validate_nonogram_solution(
    player_grid: Vec<Vec<CellState>>,
    row_clues: Vec<Vec<usize>>,
    col_clues: Vec<Vec<usize>>,
) -> bool {
    let rows = player_grid.len();
    if rows == 0 {
        return false;
    }
    let cols = player_grid[0].len();
    if player_grid.iter().any(|row| row.len() != cols) {
        return false;
    }

    if row_clues.len() != rows || col_clues.len() != cols {
        return false;
    }

    solver::is_valid_solution(&player_grid, &row_clues, &col_clues, rows)
}

#[tauri::command]
pub async fn get_nonogram_hint(
    player_grid: Vec<Vec<CellState>>,
    row_clues: Vec<Vec<usize>>,
    col_clues: Vec<Vec<usize>>,
) -> Option<NonogramHint> {
    let rows = player_grid.len();
    if rows == 0 {
        return None;
    }
    let cols = player_grid[0].len();
    if player_grid.iter().any(|row| row.len() != cols) {
        return None;
    }
    if row_clues.len() != rows || col_clues.len() != cols {
        return None;
    }

    // Off the async reactor: the hint solver can spin to its deadline on a sparse grid.
    tauri::async_runtime::spawn_blocking(move || {
        hint::get_hint(&row_clues, &col_clues, &player_grid, rows, cols)
    })
    .await
    .ok()
    .flatten()
}

#[tauri::command]
pub async fn check_nonogram_errors(
    player_grid: Vec<Vec<CellState>>,
    row_clues: Vec<Vec<usize>>,
    col_clues: Vec<Vec<usize>>,
) -> Vec<(usize, usize)> {
    let rows = player_grid.len();
    if rows == 0 {
        return vec![];
    }
    let cols = player_grid[0].len();
    if player_grid.iter().any(|row| row.len() != cols) {
        return vec![];
    }
    if row_clues.len() != rows || col_clues.len() != cols {
        return vec![];
    }

    // Off the async reactor: solve_timed can spin up to its 5s deadline.
    tauri::async_runtime::spawn_blocking(move || {
        let Some(solution) =
            solver::solve_timed(&row_clues, &col_clues, rows, cols, std::time::Duration::from_secs(5))
        else {
            return vec![];
        };

        let mut errors = Vec::new();
        for r in 0..rows {
            for c in 0..cols {
                if player_grid[r][c] == CellState::Empty {
                    continue;
                }
                let player_filled = player_grid[r][c] == CellState::Filled;
                if player_filled != solution[r][c] {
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

    fn make_test_puzzle() -> (Vec<Vec<bool>>, Vec<Vec<usize>>, Vec<Vec<usize>>) {
        let sol = generator::generate(5, 5, "easy").expect("generate test puzzle");
        (sol.solution, sol.puzzle.row_clues, sol.puzzle.col_clues)
    }

    #[test]
    fn test_validate_correct() {
        let (solution, row_clues, col_clues) = make_test_puzzle();
        let player: Vec<Vec<CellState>> = solution.iter()
            .map(|row| row.iter().map(|&b| {
                if b { CellState::Filled } else { CellState::Marked }
            }).collect())
            .collect();
        assert!(validate_nonogram_solution(player, row_clues, col_clues));
    }

    #[test]
    fn test_validate_wrong() {
        let (mut solution, row_clues, col_clues) = make_test_puzzle();
        solution[0][0] = !solution[0][0];
        let player: Vec<Vec<CellState>> = solution.iter()
            .map(|row| row.iter().map(|&b| {
                if b { CellState::Filled } else { CellState::Marked }
            }).collect())
            .collect();
        assert!(!validate_nonogram_solution(player, row_clues, col_clues));
    }

    #[test]
    fn test_validate_empty_grid() {
        let grid: Vec<Vec<CellState>> = vec![];
        assert!(!validate_nonogram_solution(grid, vec![], vec![]));
    }

    #[test]
    fn test_validate_blanks_left_empty() {
        let (solution, row_clues, col_clues) = make_test_puzzle();
        let player: Vec<Vec<CellState>> = solution.iter()
            .map(|row| row.iter().map(|&b| {
                if b { CellState::Filled } else { CellState::Empty }
            }).collect())
            .collect();
        assert!(validate_nonogram_solution(player, row_clues, col_clues));
    }

    #[test]
    fn test_validate_incomplete_is_invalid() {
        let (_, row_clues, col_clues) = make_test_puzzle();
        let grid = vec![vec![CellState::Empty; 5]; 5];
        assert!(!validate_nonogram_solution(grid, row_clues, col_clues));
    }

    #[tokio::test]
    async fn test_hint_returns_something() {
        let (solution, row_clues, col_clues) = make_test_puzzle();
        let player = vec![vec![CellState::Empty; 5]; 5];
        let hint = get_nonogram_hint(player, row_clues, col_clues).await;
        let h = hint.expect("hint on empty grid");
        assert_eq!(h.filled, solution[h.row][h.col], "hint filled must match solution");
    }

    #[tokio::test]
    async fn test_check_errors_correct() {
        let (solution, row_clues, col_clues) = make_test_puzzle();
        let player: Vec<Vec<CellState>> = solution.iter()
            .map(|row| row.iter().map(|&b| {
                if b { CellState::Filled } else { CellState::Marked }
            }).collect())
            .collect();
        let errors = check_nonogram_errors(player, row_clues, col_clues).await;
        assert!(errors.is_empty());
    }

    #[test]
    fn test_list_pictures_nonempty_and_resolvable() {
        let list = list_nonogram_pictures();
        assert!(!list.is_empty());
        for meta in &list {
            let pic = pictures::by_id(&meta.id).expect("listed id must resolve");
            assert!(pic.is_good(), "listed picture must be solvable: {}", meta.id);
            assert_eq!(meta.rows, pic.rows());
            assert_eq!(meta.cols, pic.cols());
        }
    }

    #[test]
    fn test_generate_picture_unknown_id_errors() {
        assert!(generate_nonogram_picture("no_such_picture".into()).is_err());
    }

    #[test]
    fn test_generate_picture_returns_titled_puzzle_with_matching_clues() {
        let id = list_nonogram_pictures()[0].id.clone();
        let puzzle = generate_nonogram_picture(id.clone()).expect("good id must generate");
        assert_eq!(puzzle.difficulty, "picture");
        assert!(puzzle.title.is_some());
        let pic = pictures::by_id(&id).unwrap();
        let (row_clues, col_clues) = clues_from_grid(&pic.cells());
        assert_eq!(puzzle.row_clues, row_clues);
        assert_eq!(puzzle.col_clues, col_clues);
    }

    #[tokio::test]
    async fn test_check_errors_wrong_cell() {
        let (solution, row_clues, col_clues) = make_test_puzzle();
        let mut player: Vec<Vec<CellState>> = solution.iter()
            .map(|row| row.iter().map(|&b| {
                if b { CellState::Filled } else { CellState::Marked }
            }).collect())
            .collect();
        let flipped = if player[0][0] == CellState::Filled {
            CellState::Marked
        } else {
            CellState::Filled
        };
        player[0][0] = flipped;
        let errors = check_nonogram_errors(player, row_clues, col_clues).await;
        assert!(errors.contains(&(0, 0)));
    }
}
