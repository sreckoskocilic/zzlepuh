use serde::{Deserialize, Serialize};

use super::score::{COLS, ROWS};

pub type Column = [Option<i32>; ROWS];
pub type Sheet = [Column; COLS];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WriteOption {
    pub col: usize,
    pub row: usize,
    pub score: i32,
    pub expected_total: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Landing {
    pub col: usize,
    pub row: usize,
    pub chance: f64,
    pub avg_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HoldOption {
    pub keep: Vec<u8>,
    pub expected_total: f64,
    pub outcomes: Vec<Landing>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Advice {
    pub expected_total: f64,
    pub writes: Vec<WriteOption>,
    pub holds: Vec<HoldOption>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ColumnSummary {
    pub upper: i32,
    pub bonus: i32,
    pub max_min: i32,
    pub lower: i32,
    pub total: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SheetSummary {
    pub columns: Vec<ColumnSummary>,
    pub total: i32,
    pub expected_total: f64,
}
