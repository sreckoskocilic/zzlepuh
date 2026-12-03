use std::collections::HashMap;

use super::dice::{size, sub_multisets, tables, to_faces, Counts};
use super::endgame::{open_cells, Endgame};
use super::model::{learned, Values};
use super::score::{cell_score, column_total, COLS, ROWS, STRAIGHT, UPPER_BONUS, UPPER_BONUS_AT};
use super::types::{Advice, ColumnSummary, HoldOption, Landing, Sheet, SheetSummary, WriteOption};

pub const START_ROLLS_LEFT: u8 = 2;
const SHOWN_HOLDS: usize = 3;

pub struct TurnPlan {
    hold_ev: Vec<Vec<f64>>,
    pub start_value: f64,
}

impl TurnPlan {
    fn best_hold_index(&self, five: usize, left: u8) -> Option<(usize, f64)> {
        tables().five_holds[five]
            .iter()
            .map(|&h| (h, self.hold_ev[left as usize][h]))
            .max_by(|a, b| a.1.total_cmp(&b.1))
    }

    pub fn hold_ev(&self, h: &Counts, left: u8) -> f64 {
        self.hold_ev[left as usize][tables().hold(h)]
    }

    pub fn best_hold(&self, w: &Counts, left: u8) -> Option<(Counts, f64)> {
        if left == 0 {
            return None;
        }
        let t = tables();
        t.five_holds[t.five(w)]
            .iter()
            .map(|&h| (t.holds[h], self.hold_ev[left as usize][h]))
            .max_by(|a, b| a.1.total_cmp(&b.1))
    }
}

pub fn solve_turn(term: &[f64], max_left: u8) -> TurnPlan {
    let t = tables();
    let mut hold_ev = vec![Vec::new()];
    let mut value = term.to_vec();
    for _ in 1..=max_left {
        let ev: Vec<f64> = t
            .hold_outcomes
            .iter()
            .map(|outs| outs.iter().map(|&(f, p)| p * value[f]).sum())
            .collect();
        value = t
            .five_holds
            .iter()
            .enumerate()
            .map(|(f, hs)| hs.iter().map(|&h| ev[h]).fold(term[f], f64::max))
            .collect();
        hold_ev.push(ev);
    }
    let start_value = t.start.iter().map(|&(f, p)| p * value[f]).sum();
    TurnPlan { hold_ev, start_value }
}

fn open_count(sheet: &Sheet) -> usize {
    sheet.iter().flatten().filter(|c| c.is_none()).count()
}

fn expectation(values: &Values, sheet: &Sheet, turns_left: usize) -> f64 {
    sheet.iter().map(|c| values.column_expectation(c, turns_left)).sum()
}

pub fn summarize(sheet: &Sheet) -> SheetSummary {
    let columns: Vec<ColumnSummary> = sheet
        .iter()
        .map(|col| {
            let upper: i32 = (0..6).filter_map(|r| col[r]).sum();
            let total = column_total(col);
            let lower: i32 = (STRAIGHT..ROWS).filter_map(|r| col[r]).sum();
            let bonus = if upper >= UPPER_BONUS_AT { UPPER_BONUS } else { 0 };
            ColumnSummary { upper, bonus, max_min: total - upper - bonus - lower, lower, total }
        })
        .collect();
    let total = columns.iter().map(|c| c.total).sum();
    SheetSummary { columns, total, expected_total: expectation(learned(), sheet, open_count(sheet)) }
}

pub const ENDGAME_CELLS: usize = 3;

trait Evaluator {
    fn after_write(&mut self, sheet: &Sheet, col: usize, row: usize, score: i32) -> f64;
}

struct Approx<'a> {
    values: &'a Values,
    turns_left: usize,
    base: f64,
    memo: HashMap<(usize, usize, i32), f64>,
}

impl Evaluator for Approx<'_> {
    fn after_write(&mut self, sheet: &Sheet, col: usize, row: usize, score: i32) -> f64 {
        if let Some(&v) = self.memo.get(&(col, row, score)) {
            return v;
        }
        let mut c = sheet[col];
        let before = self.values.column_expectation(&c, self.turns_left);
        c[row] = Some(score);
        let v = self.base + self.values.column_expectation(&c, self.turns_left) - before;
        self.memo.insert((col, row, score), v);
        v
    }
}

impl Evaluator for Endgame {
    fn after_write(&mut self, sheet: &Sheet, col: usize, row: usize, score: i32) -> f64 {
        Endgame::after_write(self, sheet, col, row, score)
    }
}

pub fn advise(sheet: &Sheet, whites: &Counts, colored: &[u8; COLS], roll: u8) -> Advice {
    advise_with(learned(), sheet, whites, colored, roll, true, true)
}

const SHOWN_OUTCOMES: usize = 3;

type Spread = Vec<((usize, i32), f64)>;

struct Landings<'a> {
    plan: &'a TurnPlan,
    term: &'a [f64],
    choice: &'a [(usize, i32)],
    memo: HashMap<(usize, u8), Spread>,
}

impl Landings<'_> {
    fn from_five(&mut self, five: usize, left: u8) -> Spread {
        if let Some(d) = self.memo.get(&(five, left)) {
            return d.clone();
        }
        let best = if left > 0 { self.plan.best_hold_index(five, left) } else { None };
        let d = match best {
            Some((h, ev)) if ev > self.term[five] => self.from_hold(h, left),
            _ => vec![(self.choice[five], 1.0)],
        };
        self.memo.insert((five, left), d.clone());
        d
    }

    fn from_hold(&mut self, hold: usize, left: u8) -> Spread {
        let mut acc: HashMap<(usize, i32), f64> = HashMap::new();
        for &(f, p) in &tables().hold_outcomes[hold] {
            for (k, q) in self.from_five(f, left - 1) {
                *acc.entry(k).or_default() += p * q;
            }
        }
        acc.into_iter().collect()
    }

    fn summarize(&mut self, hold: usize, left: u8, open: &[(usize, usize)]) -> Vec<Landing> {
        let mut by_cell: HashMap<usize, (f64, f64)> = HashMap::new();
        for ((cell, score), p) in self.from_hold(hold, left) {
            let e = by_cell.entry(cell).or_default();
            e.0 += p;
            e.1 += p * score as f64;
        }
        let mut out: Vec<Landing> = by_cell
            .into_iter()
            .map(|(cell, (chance, sum))| Landing {
                col: open[cell].0,
                row: open[cell].1,
                chance,
                avg_score: sum / chance,
            })
            .collect();
        out.sort_by(|a, b| b.chance.total_cmp(&a.chance));
        out.truncate(SHOWN_OUTCOMES);
        out
    }
}

pub fn advise_with(
    values: &Values,
    sheet: &Sheet,
    whites: &Counts,
    colored: &[u8; COLS],
    roll: u8,
    exact_endgame: bool,
    with_outcomes: bool,
) -> Advice {
    let open = open_cells(sheet);
    if open.is_empty() {
        let total = sheet.iter().map(column_total).sum::<i32>() as f64;
        return Advice { expected_total: total, writes: vec![], holds: vec![] };
    }
    let turns_left = open.len() - 1;
    let mut eval: Box<dyn Evaluator> = if exact_endgame && open.len() <= ENDGAME_CELLS {
        Box::new(Endgame::default())
    } else {
        Box::new(Approx {
            values,
            turns_left,
            base: expectation(values, sheet, turns_left),
            memo: HashMap::new(),
        })
    };

    let left = 3u8.saturating_sub(roll.clamp(1, 3));
    let mut holds = Vec::new();
    if left > 0 {
        let n = tables().fives.len();
        let mut term = vec![f64::NEG_INFINITY; n];
        let mut choice = vec![(0usize, 0i32); n];
        for (i, w) in tables().fives.iter().enumerate() {
            for (j, &(c, r)) in open.iter().enumerate() {
                let s = cell_score(r, colored[c], w);
                let v = eval.after_write(sheet, c, r, s);
                if v > term[i] {
                    term[i] = v;
                    choice[i] = (j, s);
                }
            }
        }
        let plan = solve_turn(&term, left);
        let mut ranked: Vec<(Counts, f64)> = sub_multisets(whites)
            .into_iter()
            .filter(|h| size(h) < 5)
            .map(|h| (h, plan.hold_ev(&h, left)))
            .collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
        ranked.truncate(SHOWN_HOLDS);
        let mut landings = Landings { plan: &plan, term: &term, choice: &choice, memo: HashMap::new() };
        holds = ranked
            .into_iter()
            .map(|(h, ev)| HoldOption {
                keep: to_faces(&h),
                expected_total: ev,
                outcomes: if with_outcomes { landings.summarize(tables().hold(&h), left, &open) } else { vec![] },
            })
            .collect();
    }

    let mut writes: Vec<WriteOption> = open
        .iter()
        .map(|&(col, row)| {
            let score = cell_score(row, colored[col], whites);
            WriteOption { col, row, score, expected_total: eval.after_write(sheet, col, row, score) }
        })
        .collect();
    writes.sort_by(|a, b| b.expected_total.total_cmp(&a.expected_total));

    let best_hold = holds.first().map_or(f64::NEG_INFINITY, |h| h.expected_total);
    Advice { expected_total: writes[0].expected_total.max(best_hold), writes, holds }
}

#[cfg(test)]
pub fn empty_sheet() -> Sheet {
    [[None; ROWS]; COLS]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::yamb::dice::from_faces;
    use crate::games::yamb::score::{MIN, ONES, YAMB};
    use crate::games::yamb::learn::play_with;

    fn play_game(seed: u64) -> i32 {
        play_with(learned(), seed, &mut |_, _| {})
    }

    #[test]
    fn hold_outcomes_are_probabilities_of_where_the_turn_lands() {
        let a = advise(&empty_sheet(), &from_faces(&[6, 6, 6, 1, 2]), &[6, 6, 6, 6], 1);
        let h = &a.holds[0];
        assert!(!h.outcomes.is_empty());
        let total: f64 = h.outcomes.iter().map(|o| o.chance).sum();
        assert!(total > 0.3 && total <= 1.0 + 1e-9);
        assert!(h.outcomes.windows(2).all(|w| w[0].chance >= w[1].chance));
    }

    #[test]
    fn last_roll_offers_no_holds() {
        let a = advise(&empty_sheet(), &from_faces(&[1, 2, 3, 4, 5]), &[1, 2, 3, 4], 3);
        assert!(a.holds.is_empty());
        assert_eq!(a.writes.len(), 48);
    }

    #[test]
    fn five_sixes_with_matching_colored_die_go_to_yamb() {
        let a = advise(&empty_sheet(), &from_faces(&[6, 6, 6, 6, 2]), &[1, 6, 3, 4], 1);
        let best = &a.writes[0];
        assert_eq!((best.col, best.row, best.score), (1, YAMB, 80));
        assert_eq!(a.holds[0].keep, vec![6, 6, 6, 6]);
        assert!(a.holds[0].expected_total >= best.expected_total - 1e-6);
    }

    #[test]
    fn two_ones_early_are_rerolled_but_kept() {
        let a = advise(&empty_sheet(), &from_faces(&[1, 1, 3, 4, 6]), &[2, 3, 4, 5], 1);
        assert!(a.holds[0].expected_total > a.writes[0].expected_total);
    }

    #[test]
    fn forced_last_cell_takes_whatever_comes() {
        let mut sheet = empty_sheet();
        for col in sheet.iter_mut() {
            for cell in col.iter_mut() {
                *cell = Some(0);
            }
        }
        sheet[0][ONES] = None;
        let a = advise(&sheet, &from_faces(&[1, 1, 3, 4, 6]), &[2, 3, 4, 5], 3);
        assert_eq!(a.writes.len(), 1);
        assert_eq!(a.writes[0].score, 2);
    }

    #[test]
    fn ones_column_prefers_low_min_when_ones_are_many() {
        let mut sheet = empty_sheet();
        sheet[0][ONES] = Some(4);
        let a = advise(&sheet, &from_faces(&[1, 1, 2, 2, 3]), &[1, 6, 6, 6], 3);
        let best = &a.writes[0];
        assert_eq!((best.col, best.row), (0, MIN));
    }

    #[test]
    fn summary_matches_totals() {
        let mut sheet = empty_sheet();
        sheet[1][crate::games::yamb::score::POKER] = Some(56);
        sheet[2][crate::games::yamb::score::FULL] = Some(52);
        assert_eq!(summarize(&sheet).total, 108);
    }

    #[test]
    fn simulated_games_score_reasonably() {
        let n = 3;
        let avg: f64 = (0..n).map(|s| play_game(s) as f64).sum::<f64>() / n as f64;
        assert!(avg > 1400.0, "avg {avg}");
    }
}
