use std::sync::Arc;

use crate::pool::{PoolStatus, PuzzlePool};

#[tauri::command]
pub fn puzzle_pool_status(pool: tauri::State<'_, Arc<PuzzlePool>>) -> Vec<PoolStatus> {
    pool.status()
}
