use super::dice::Counts;

pub const COLS: usize = 4;
pub const ROWS: usize = 12;

pub const ONES: usize = 0;
pub const MAX: usize = 6;
pub const MIN: usize = 7;
pub const STRAIGHT: usize = 8;
pub const FULL: usize = 9;
pub const POKER: usize = 10;
pub const YAMB: usize = 11;

pub const MAX_SCORE: usize = 80;
pub const UPPER_BONUS_AT: i32 = 60;
pub const UPPER_BONUS: i32 = 30;

pub fn is_upper(row: usize) -> bool {
    row < 6
}

fn sum(c: &Counts) -> i32 {
    c.iter().enumerate().map(|(i, &n)| (i as i32 + 1) * n as i32).sum()
}

pub fn score5(row: usize, c: &Counts) -> i32 {
    match row {
        0..=5 => c[row] as i32 * (row as i32 + 1),
        MAX | MIN => sum(c),
        STRAIGHT => {
            if c[1..5].iter().all(|&n| n == 1) {
                if c[0] == 1 {
                    30
                } else if c[5] == 1 {
                    40
                } else {
                    0
                }
            } else {
                0
            }
        }
        FULL => {
            let three = c.iter().any(|&n| n == 3);
            let two = c.iter().any(|&n| n == 2);
            if three && two {
                sum(c) + 30
            } else {
                0
            }
        }
        POKER => match c.iter().position(|&n| n >= 4) {
            Some(f) => 4 * (f as i32 + 1) + 40,
            None => 0,
        },
        YAMB => match c.iter().position(|&n| n == 5) {
            Some(f) => 5 * (f as i32 + 1) + 50,
            None => 0,
        },
        _ => 0,
    }
}

pub fn cell_score(row: usize, colored: u8, whites: &Counts) -> i32 {
    let mut best = Some(score5(row, whites));
    for drop in 0..6 {
        if whites[drop] == 0 {
            continue;
        }
        let mut c = *whites;
        c[drop] -= 1;
        c[(colored - 1) as usize] += 1;
        let s = score5(row, &c);
        best = Some(match best {
            None => s,
            Some(b) if row == MIN => b.min(s),
            Some(b) => b.max(s),
        });
    }
    best.unwrap_or(0)
}

pub fn column_total(col: &[Option<i32>; ROWS]) -> i32 {
    let v = |r: usize| col[r].unwrap_or(0);
    let upper: i32 = (0..6).map(v).sum();
    let bonus = if upper >= UPPER_BONUS_AT { UPPER_BONUS } else { 0 };
    let mm = if col[ONES].is_some() && col[MAX].is_some() && col[MIN].is_some() {
        v(ONES) * (v(MAX) - v(MIN))
    } else {
        0
    };
    let lower: i32 = (STRAIGHT..ROWS).map(v).sum();
    upper + bonus + mm + lower
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::yamb::dice::from_faces;

    #[test]
    fn screenshot_scores() {
        assert_eq!(score5(POKER, &from_faces(&[4, 4, 4, 4, 2])), 56);
        assert_eq!(score5(FULL, &from_faces(&[4, 4, 4, 5, 5])), 52);
    }

    #[test]
    fn straights() {
        assert_eq!(score5(STRAIGHT, &from_faces(&[1, 2, 3, 4, 5])), 30);
        assert_eq!(score5(STRAIGHT, &from_faces(&[6, 2, 3, 4, 5])), 40);
        assert_eq!(score5(STRAIGHT, &from_faces(&[1, 2, 3, 4, 6])), 0);
    }

    #[test]
    fn yamb_is_not_a_full() {
        assert_eq!(score5(FULL, &from_faces(&[3, 3, 3, 3, 3])), 0);
        assert_eq!(score5(POKER, &from_faces(&[3, 3, 3, 3, 3])), 52);
        assert_eq!(score5(YAMB, &from_faces(&[3, 3, 3, 3, 3])), 65);
    }

    #[test]
    fn five_whites_count_without_the_colored_die() {
        let ones = from_faces(&[1, 1, 1, 1, 1]);
        assert_eq!(cell_score(ONES, 5, &ones), 5);
        assert_eq!(cell_score(YAMB, 5, &ones), 55);
        assert_eq!(cell_score(MIN, 6, &ones), 5);
        assert_eq!(cell_score(MAX, 1, &from_faces(&[6, 6, 6, 6, 5])), 29);
    }

    #[test]
    fn cell_uses_best_five_of_six() {
        let whites = from_faces(&[6, 6, 6, 6, 1]);
        assert_eq!(cell_score(YAMB, 6, &whites), 80);
        assert_eq!(cell_score(YAMB, 5, &whites), 0);
        assert_eq!(cell_score(MAX, 5, &whites), 29);
        assert_eq!(cell_score(MIN, 2, &from_faces(&[1, 1, 1, 1, 6])), 6);
        assert_eq!(cell_score(ONES, 1, &from_faces(&[1, 1, 3, 4, 5])), 3);
    }

    #[test]
    fn column_total_counts_bonus_and_max_min() {
        let mut col = [None; ROWS];
        for (r, s) in [3, 8, 12, 16, 15, 18].into_iter().enumerate() {
            col[r] = Some(s);
        }
        col[MAX] = Some(26);
        col[MIN] = Some(8);
        col[POKER] = Some(56);
        assert_eq!(column_total(&col), 72 + 30 + 3 * 18 + 56);
    }
}
