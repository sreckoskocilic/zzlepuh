use std::sync::OnceLock;

use super::advisor::{solve_turn, START_ROLLS_LEFT};
use super::dice::tables;
use serde::{Deserialize, Serialize};

use super::score::{
    cell_score, is_upper, COLS, MAX, MAX_SCORE, MIN, ONES, ROWS, STRAIGHT, UPPER_BONUS, UPPER_BONUS_AT,
};
use super::types::Column;

pub struct Par {
    pub dist: Vec<f64>,
    pub mean: f64,
}

fn dedicated_dist(row: usize, colored: u8) -> Vec<f64> {
    let t = tables();
    let sign = if row == MIN { -1.0 } else { 1.0 };
    let term: Vec<f64> = t.fives.iter().map(|w| sign * cell_score(row, colored, w) as f64).collect();
    let plan = solve_turn(&term, START_ROLLS_LEFT);

    let point = |w| {
        let mut d = vec![0.0; MAX_SCORE + 1];
        d[cell_score(row, colored, w) as usize] = 1.0;
        d
    };
    let mut dist: Vec<Vec<f64>> = t.fives.iter().map(point).collect();
    for left in 1..=START_ROLLS_LEFT {
        let next: Vec<Vec<f64>> = t
            .fives
            .iter()
            .enumerate()
            .map(|(i, w)| match plan.best_hold(w, left) {
                Some((h, ev)) if ev > term[i] + 1e-12 => {
                    let mut d = vec![0.0; MAX_SCORE + 1];
                    for &(f, p) in &t.hold_outcomes[t.hold(&h)] {
                        for (s, q) in dist[f].iter().enumerate() {
                            d[s] += p * q;
                        }
                    }
                    d
                }
                _ => point(w),
            })
            .collect();
        dist = next;
    }
    let mut out = vec![0.0; MAX_SCORE + 1];
    for &(f, p) in &t.start {
        for (s, q) in dist[f].iter().enumerate() {
            out[s] += p * q;
        }
    }
    out
}

pub fn pars() -> &'static [Par] {
    static P: OnceLock<Vec<Par>> = OnceLock::new();
    P.get_or_init(|| {
        (0..ROWS)
            .map(|row| {
                let mut dist = vec![0.0; MAX_SCORE + 1];
                for colored in 1..=6 {
                    for (s, p) in dedicated_dist(row, colored).iter().enumerate() {
                        dist[s] += p / 6.0;
                    }
                }
                Par::from_dist(dist)
            })
            .collect()
    })
}

impl Par {
    pub fn from_dist(dist: Vec<f64>) -> Par {
        let mean = dist.iter().enumerate().map(|(s, p)| s as f64 * p).sum();
        Par { dist, mean }
    }
}

pub const TURNS: usize = COLS * ROWS;

pub struct Values {
    pub levels: Vec<Vec<Par>>,
}

#[derive(Serialize, Deserialize)]
pub struct StoredValues {
    pub levels: Vec<Vec<Vec<(usize, f64)>>>,
}

impl Values {
    #[cfg(test)]
    pub fn par_only() -> Values {
        Values::from_stored(&StoredValues { levels: vec![] })
    }

    pub fn from_stored(stored: &StoredValues) -> Values {
        let levels = (0..=TURNS)
            .map(|k| {
                (0..ROWS)
                    .map(|row| match stored.levels.get(k).and_then(|l| l.get(row)) {
                        Some(sparse) if !sparse.is_empty() => {
                            let mut dist = vec![0.0; MAX_SCORE + 1];
                            for &(s, p) in sparse {
                                dist[s] = p;
                            }
                            let total: f64 = dist.iter().sum();
                            Par::from_dist(dist.into_iter().map(|p| p / total).collect())
                        }
                        _ => Par::from_dist(pars()[row].dist.clone()),
                    })
                    .collect()
            })
            .collect();
        Values { levels }
    }

    #[cfg(test)]
    pub fn to_stored(&self) -> StoredValues {
        StoredValues {
            levels: self
                .levels
                .iter()
                .map(|l| {
                    l.iter()
                        .map(|par| {
                            par.dist
                                .iter()
                                .enumerate()
                                .filter(|(_, p)| **p > 1e-7)
                                .map(|(s, p)| (s, (p * 1e7).round() / 1e7))
                                .collect()
                        })
                        .collect()
                })
                .collect(),
        }
    }

    pub fn par(&self, row: usize, turns_left: usize) -> &Par {
        &self.levels[turns_left.min(TURNS)][row]
    }

    fn mean(&self, col: &Column, row: usize, turns_left: usize) -> f64 {
        col[row].map(f64::from).unwrap_or_else(|| self.par(row, turns_left).mean)
    }

    fn p_bonus(&self, col: &Column, turns_left: usize) -> f64 {
        let written: i32 = (0..6).filter_map(|r| col[r]).sum();
        let need = (UPPER_BONUS_AT - written).max(0) as usize;
        if need == 0 {
            return 1.0;
        }
        let mut acc = vec![0.0; CAP + 1];
        acc[0] = 1.0;
        for r in (0..6).filter(|&r| is_upper(r) && col[r].is_none()) {
            let mut next = vec![0.0; CAP + 1];
            for (a, pa) in acc.iter().enumerate().filter(|(_, p)| **p > 0.0) {
                for (s, ps) in self.par(r, turns_left).dist.iter().enumerate().filter(|(_, p)| **p > 0.0) {
                    next[(a + s).min(CAP)] += pa * ps;
                }
            }
            acc = next;
        }
        acc[need.min(CAP)..].iter().sum()
    }

    pub fn column_expectation(&self, col: &Column, turns_left: usize) -> f64 {
        let m = |r| self.mean(col, r, turns_left);
        let upper: f64 = (0..6).map(m).sum();
        let bonus = UPPER_BONUS as f64 * self.p_bonus(col, turns_left);
        let max_min = m(ONES) * (m(MAX) - m(MIN));
        let lower: f64 = (STRAIGHT..ROWS).map(m).sum();
        upper + bonus + max_min + lower
    }
}

const CAP: usize = UPPER_BONUS_AT as usize;

pub fn learned() -> &'static Values {
    static V: OnceLock<Values> = OnceLock::new();
    V.get_or_init(|| {
        let stored: StoredValues = serde_json::from_str(include_str!("values.json"))
            .unwrap_or(StoredValues { levels: vec![] });
        Values::from_stored(&stored)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::yamb::score::{POKER, YAMB};

    #[test]
    fn par_distributions_are_sane() {
        for (row, par) in pars().iter().enumerate() {
            let total: f64 = par.dist.iter().sum();
            assert!((total - 1.0).abs() < 1e-9, "row {row}");
        }
        let p = pars();
        assert!(p[MAX].mean > 24.0 && p[MAX].mean < 28.0, "max {}", p[MAX].mean);
        assert!(p[MIN].mean > 7.0 && p[MIN].mean < 11.0, "min {}", p[MIN].mean);
        assert!(p[ONES].mean > 1.8 && p[ONES].mean < 2.8, "ones {}", p[ONES].mean);
        assert!(p[YAMB].mean < p[POKER].mean);
    }

    #[test]
    fn learned_values_roundtrip() {
        let v = learned();
        let back = Values::from_stored(&v.to_stored());
        for k in [1, 20, 47] {
            for row in 0..ROWS {
                assert!((back.par(row, k).mean - v.par(row, k).mean).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn bonus_is_certain_once_reached() {
        let mut col = [None; ROWS];
        col[5] = Some(30);
        col[4] = Some(25);
        col[3] = Some(8);
        assert_eq!(Values::par_only().p_bonus(&col, 5), 1.0);
    }

    #[test]
    fn more_ones_raise_expectation_via_max_min() {
        let empty = [None; ROWS];
        let mut two = empty;
        two[ONES] = Some(2);
        let mut three = empty;
        three[ONES] = Some(3);
        let v = Values::par_only();
        assert!(v.column_expectation(&three, 10) - v.column_expectation(&two, 10) > 10.0);
    }
}

#[cfg(test)]
#[test]
#[ignore]
fn print_cell_values() {
    let names = ["1", "2", "3", "4", "5", "6", "Max", "Min", "Straight", "Full", "Poker", "Yamb"];
    let ks = [47, 36, 24, 12, 6, 3, 1];
    println!("{:>9} {}", "turns", ks.map(|k| format!("{k:>7}")).join(""));
    for (row, name) in names.iter().enumerate() {
        println!("{name:>9} {}", ks.map(|k| format!("{:>7.1}", learned().par(row, k).mean)).join(""));
    }
}
