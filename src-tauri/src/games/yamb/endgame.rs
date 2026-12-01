use std::collections::HashMap;

use super::advisor::{solve_turn, START_ROLLS_LEFT};
use super::dice::tables;
use super::score::{cell_score, column_total, COLS, MAX_SCORE, ROWS};
use super::types::Sheet;

#[derive(Default)]
pub struct Endgame {
    memo: HashMap<Sheet, f64>,
}

pub fn open_cells(sheet: &Sheet) -> Vec<(usize, usize)> {
    (0..COLS)
        .flat_map(|c| (0..ROWS).map(move |r| (c, r)))
        .filter(|&(c, r)| sheet[c][r].is_none())
        .collect()
}

fn colored_combos(sheet: &Sheet) -> Vec<[u8; COLS]> {
    let mut combos = vec![[1u8; COLS]];
    for c in 0..COLS {
        if sheet[c].iter().all(Option::is_some) {
            continue;
        }
        combos = combos
            .into_iter()
            .flat_map(|base| {
                (1..=6).map(move |d| {
                    let mut x = base;
                    x[c] = d;
                    x
                })
            })
            .collect();
    }
    combos
}

impl Endgame {
    pub fn value(&mut self, sheet: &Sheet) -> f64 {
        let open = open_cells(sheet);
        if open.is_empty() {
            return sheet.iter().map(column_total).sum::<i32>() as f64;
        }
        if let Some(&v) = self.memo.get(sheet) {
            return v;
        }
        let combos = colored_combos(sheet);
        let mut total = 0.0;
        for colored in &combos {
            let term = self.terminal(sheet, &open, colored);
            total += solve_turn(&term, START_ROLLS_LEFT).start_value;
        }
        let v = total / combos.len() as f64;
        self.memo.insert(*sheet, v);
        v
    }

    pub fn after_write(&mut self, sheet: &Sheet, col: usize, row: usize, score: i32) -> f64 {
        let mut next = *sheet;
        next[col][row] = Some(score);
        self.value(&next)
    }

    pub fn terminal(&mut self, sheet: &Sheet, open: &[(usize, usize)], colored: &[u8; COLS]) -> Vec<f64> {
        let mut seen: Vec<Vec<Option<f64>>> = vec![vec![None; MAX_SCORE + 1]; open.len()];
        let mut term = vec![f64::NEG_INFINITY; tables().fives.len()];
        for (i, w) in tables().fives.iter().enumerate() {
            for (j, &(c, r)) in open.iter().enumerate() {
                let s = cell_score(r, colored[c], w);
                let v = match seen[j][s as usize] {
                    Some(v) => v,
                    None => {
                        let v = self.after_write(sheet, c, r, s);
                        seen[j][s as usize] = Some(v);
                        v
                    }
                };
                term[i] = term[i].max(v);
            }
        }
        term
    }
}

