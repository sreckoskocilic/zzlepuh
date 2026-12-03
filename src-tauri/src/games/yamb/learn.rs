use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use super::advisor::{advise_with, empty_sheet};
use super::dice::{add, from_faces};
use super::model::{pars, Par, Values, TURNS};
use super::score::{column_total, COLS, MAX_SCORE, ROWS};
use super::types::Sheet;

fn roll(rng: &mut StdRng, n: usize) -> Vec<u8> {
    (0..n).map(|_| rng.random_range(1..=6)).collect()
}

pub fn play_with(values: &Values, seed: u64, on_write: &mut dyn FnMut(&Sheet, (usize, usize))) -> i32 {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut sheet = empty_sheet();
    for _ in 0..TURNS {
        let c = roll(&mut rng, 4);
        let colored = [c[0], c[1], c[2], c[3]];
        let mut whites = from_faces(&roll(&mut rng, 5));
        for r in 1..=3 {
            let a = advise_with(values, &sheet, &whites, &colored, r, false, false);
            let best = &a.writes[0];
            match a.holds.first() {
                Some(h) if h.expected_total > best.expected_total => {
                    whites = add(&from_faces(&h.keep), &from_faces(&roll(&mut rng, 5 - h.keep.len())));
                }
                _ => {
                    sheet[best.col][best.row] = Some(best.score);
                    on_write(&sheet, (best.col, best.row));
                    break;
                }
            }
        }
    }
    sheet.iter().map(column_total).sum()
}

type Counts = Vec<Vec<Vec<f64>>>;

fn empty_counts() -> Counts {
    vec![vec![vec![0.0; MAX_SCORE + 1]; ROWS]; TURNS + 1]
}

fn run_batch(values: &Values, seeds: std::ops::Range<u64>) -> (Counts, Vec<i32>) {
    let mut counts = empty_counts();
    let mut scores = Vec::new();
    for seed in seeds {
        let mut filled_at = [[0usize; ROWS]; COLS];
        let mut turn = 0;
        let mut last = empty_sheet();
        scores.push(play_with(values, seed, &mut |sheet, (c, r)| {
            turn += 1;
            filled_at[c][r] = turn;
            last = *sheet;
        }));
        for c in 0..COLS {
            for r in 0..ROWS {
                let s = last[c][r].unwrap_or(0) as usize;
                for t in 0..filled_at[c][r] {
                    counts[TURNS - t][r][s] += 1.0;
                }
            }
        }
    }
    (counts, scores)
}

const PRIOR: f64 = 300.0;
const WINDOW: usize = 1;

fn fit(counts: &Counts) -> Values {
    let levels = (0..=TURNS)
        .map(|k| {
            (0..ROWS)
                .map(|row| {
                    let lo = k.saturating_sub(WINDOW).max(1);
                    let hi = (k + WINDOW).min(TURNS);
                    let mut dist = vec![0.0; MAX_SCORE + 1];
                    let mut n = 0.0;
                    if k >= 1 {
                        for kk in lo..=hi {
                            for (s, c) in counts[kk][row].iter().enumerate() {
                                dist[s] += c;
                                n += c;
                            }
                        }
                    }
                    let par = &pars()[row].dist;
                    let blended = (0..=MAX_SCORE).map(|s| (dist[s] + PRIOR * par[s]) / (n + PRIOR)).collect();
                    Par::from_dist(blended)
                })
                .collect()
        })
        .collect();
    Values { levels }
}

fn parallel_batch(values: &Values, games: u64, seed_base: u64) -> (Counts, Vec<i32>) {
    let threads: u64 = std::env::var("YAMB_THREADS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(4, |n| n.get() as u64));
    let per = games.div_ceil(threads);
    let parts: Vec<(Counts, Vec<i32>)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|i| {
                let start = seed_base + i * per;
                scope.spawn(move || run_batch(values, start..start + per))
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut counts = empty_counts();
    let mut scores = Vec::new();
    for (c, s) in parts {
        for k in 0..=TURNS {
            for r in 0..ROWS {
                for x in 0..=MAX_SCORE {
                    counts[k][r][x] += c[k][r][x];
                }
            }
        }
        scores.extend(s);
    }
    (counts, scores)
}

fn mean(xs: &[i32]) -> f64 {
    xs.iter().map(|&x| x as f64).sum::<f64>() / xs.len() as f64
}

#[test]
#[ignore]
fn learn_values() {
    let games: u64 = std::env::var("YAMB_GAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(4000);
    let iters: u64 = std::env::var("YAMB_ITERS").ok().and_then(|v| v.parse().ok()).unwrap_or(4);
    let mut values = if std::env::var("YAMB_WARM").is_ok() {
        Values::from_stored(&super::model::learned().to_stored())
    } else {
        Values::par_only()
    };
    let mut best: Option<(f64, Values)> = None;
    for i in 0..iters {
        let (counts, scores) = parallel_batch(&values, games, 1_000_000 * (i + 1));
        let avg = mean(&scores);
        println!("iter {i}: avg {avg:.1} over {} games", scores.len());
        let next = fit(&counts);
        if best.as_ref().is_none_or(|(b, _)| avg > *b) {
            best = Some((avg, values));
        }
        values = next;
    }
    let (_, eval_scores) = parallel_batch(&values, games, 7_000_000);
    let avg = mean(&eval_scores);
    println!("final: avg {avg:.1}");
    if best.as_ref().is_none_or(|(b, _)| avg > *b) {
        best = Some((avg, values));
    }
    let (avg, values) = best.unwrap();
    println!("keeping values with avg {avg:.1}");
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/games/yamb/values.json");
    std::fs::write(path, serde_json::to_string(&values.to_stored()).unwrap()).unwrap();
}

#[test]
#[ignore]
fn yamb_frequency() {
    use super::advisor::{solve_turn, START_ROLLS_LEFT};
    use super::dice::tables;
    use super::model::learned;
    use super::score::{cell_score, YAMB};

    let mut p_any = 0.0;
    let mut p_one = 0.0;
    for code in 0..1296u32 {
        let colored: [u8; COLS] = std::array::from_fn(|i| (code / 6u32.pow(i as u32) % 6) as u8 + 1);
        let term: Vec<f64> = tables()
            .fives
            .iter()
            .map(|w| (0..COLS).any(|c| cell_score(YAMB, colored[c], w) > 0) as u8 as f64)
            .collect();
        p_any += solve_turn(&term, START_ROLLS_LEFT).start_value / 1296.0;
        if code < 6 {
            let one: Vec<f64> = tables().fives.iter().map(|w| (cell_score(YAMB, colored[0], w) > 0) as u8 as f64).collect();
            p_one += solve_turn(&one, START_ROLLS_LEFT).start_value / 6.0;
        }
    }
    println!("exact: one turn chasing yamb in one fixed column {:.1}%, in any of 4 columns {:.1}%", p_one * 100.0, p_any * 100.0);

    let games = 1000u64;
    let threads = 8u64;
    let results: Vec<(usize, usize, u64)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads)
            .map(|t| {
                s.spawn(move || {
                    let mut out = Vec::new();
                    for seed in (t * games / threads)..((t + 1) * games / threads) {
                        let mut rng = StdRng::seed_from_u64(seed + 42);
                        let mut sheet = empty_sheet();
                        let (mut seen, mut throws) = (0usize, 0u64);
                        for _ in 0..TURNS {
                            let c = roll(&mut rng, 4);
                            let colored = [c[0], c[1], c[2], c[3]];
                            let mut whites = from_faces(&roll(&mut rng, 5));
                            for r in 1..=3 {
                                throws += 1;
                                if (0..COLS).any(|col| cell_score(YAMB, colored[col], &whites) > 0) {
                                    seen += 1;
                                }
                                let a = advise_with(learned(), &sheet, &whites, &colored, r, false, false);
                                let best = &a.writes[0];
                                match a.holds.first() {
                                    Some(h) if h.expected_total > best.expected_total => {
                                        whites = add(&from_faces(&h.keep), &from_faces(&roll(&mut rng, 5 - h.keep.len())));
                                    }
                                    _ => {
                                        sheet[best.col][best.row] = Some(best.score);
                                        break;
                                    }
                                }
                            }
                        }
                        let filled = (0..COLS).filter(|&c| sheet[c][YAMB].unwrap_or(0) > 0).count();
                        out.push((seen, filled, throws));
                    }
                    out
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let n = results.len() as f64;
    let throws: f64 = results.iter().map(|r| r.2 as f64).sum::<f64>() / n;
    let mut seen_hist = [0u32; 16];
    let mut filled_hist = [0u32; 5];
    for &(seen, filled, _) in &results {
        seen_hist[seen.min(15)] += 1;
        filled_hist[filled] += 1;
    }
    let more_than_4 = results.iter().filter(|r| r.0 > 4).count() as f64 / n;
    println!("avg throws per game {throws:.1}");
    println!("throws showing a yamb, games with 0..15+: {seen_hist:?}");
    println!("P(more than 4 yamb throws) {:.1}%", more_than_4 * 100.0);
    println!("yamb cells filled >0, games with 0..4: {filled_hist:?}");
}

#[derive(Clone)]
enum Choice {
    Write(usize, usize, i32),
    Hold(Vec<u8>),
}

fn finish(
    values: &Values,
    mut sheet: Sheet,
    rng: &mut StdRng,
    mut pending: Option<(super::dice::Counts, [u8; COLS], u8)>,
) -> i32 {
    while sheet.iter().flatten().any(Option::is_none) {
        let (mut whites, colored, start) = pending.take().unwrap_or_else(|| {
            let c = roll(rng, 4);
            ([0; 6], [c[0], c[1], c[2], c[3]], 0)
        });
        if start == 0 {
            whites = from_faces(&roll(rng, 5));
        }
        for r in start.max(1)..=3 {
            let a = advise_with(values, &sheet, &whites, &colored, r, false, false);
            let best = &a.writes[0];
            match a.holds.first() {
                Some(h) if h.expected_total > best.expected_total => {
                    whites = add(&from_faces(&h.keep), &from_faces(&roll(rng, 5 - h.keep.len())));
                }
                _ => {
                    sheet[best.col][best.row] = Some(best.score);
                    break;
                }
            }
        }
    }
    sheet.iter().map(column_total).sum()
}

#[test]
#[ignore]
fn check_advice() {
    use super::model::learned;
    let names = ["1", "2", "3", "4", "5", "6", "Max", "Min", "Straight", "Full", "Poker", "Yamb"];
    let cols = ["G", "R", "Y", "B"];
    let positions: u64 = std::env::var("YAMB_POSITIONS").ok().and_then(|v| v.parse().ok()).unwrap_or(50);
    let rollouts: u64 = std::env::var("YAMB_ROLLOUTS").ok().and_then(|v| v.parse().ok()).unwrap_or(100);
    let threads: u64 = 4;
    let values = learned();

    let mut spots = Vec::new();
    for g in 0..positions {
        let mut rng = StdRng::seed_from_u64(900_000 + g);
        let stop_turn = rng.random_range(0..TURNS);
        let stop_roll: u8 = rng.random_range(1..=3);
        let mut sheet = empty_sheet();
        'game: for t in 0..TURNS {
            let c = roll(&mut rng, 4);
            let colored = [c[0], c[1], c[2], c[3]];
            let mut whites = from_faces(&roll(&mut rng, 5));
            for r in 1..=3u8 {
                let a = advise_with(values, &sheet, &whites, &colored, r, false, false);
                if t == stop_turn && (r == stop_roll || r == 3) {
                    spots.push((sheet, whites, colored, r, a));
                    break 'game;
                }
                let best = &a.writes[0];
                match a.holds.first() {
                    Some(h) if h.expected_total > best.expected_total => {
                        whites = add(&from_faces(&h.keep), &from_faces(&roll(&mut rng, 5 - h.keep.len())));
                    }
                    _ => {
                        sheet[best.col][best.row] = Some(best.score);
                        break;
                    }
                }
            }
        }
    }

    if let Ok(only) = std::env::var("YAMB_ONLY") {
        let keep: Vec<usize> = only.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        spots = spots.into_iter().enumerate().filter(|(i, _)| keep.contains(i)).map(|(_, s)| s).collect();
    }
    let results: Vec<String> = std::thread::scope(|s| {
        let chunks: Vec<_> = spots.chunks(spots.len().div_ceil(threads as usize)).collect();
        let hs: Vec<_> = chunks
            .into_iter()
            .map(|chunk| {
                s.spawn(move || {
                    let mut out = Vec::new();
                    for (sheet, whites, colored, r, a) in chunk {
                        let mut opts: Vec<(Choice, f64, String)> = a
                            .writes
                            .iter()
                            .map(|w| (Choice::Write(w.col, w.row, w.score), w.expected_total, format!("write {} {}·{}", w.score, names[w.row], cols[w.col])))
                            .chain(a.holds.iter().map(|h| (Choice::Hold(h.keep.clone()), h.expected_total, format!("hold {:?}", h.keep))))
                            .collect();
                        opts.sort_by(|x, y| y.1.total_cmp(&x.1));
                        opts.truncate(3);
                        let runs: Vec<Vec<f64>> = opts
                            .iter()
                            .map(|(choice, _, _)| {
                                (0..rollouts)
                                    .map(|i| {
                                        let mut rng = StdRng::seed_from_u64(5_000_000 + i);
                                        (match choice {
                                            Choice::Write(c, row, sc) => {
                                                let mut s2 = *sheet;
                                                s2[*c][*row] = Some(*sc);
                                                finish(values, s2, &mut rng, None)
                                            }
                                            Choice::Hold(keep) => {
                                                let w2 = add(&from_faces(keep), &from_faces(&roll(&mut rng, 5 - keep.len())));
                                                finish(values, *sheet, &mut rng, Some((w2, *colored, r + 1)))
                                            }
                                        }) as f64
                                    })
                                    .collect()
                            })
                            .collect();
                        let n = rollouts as f64;
                        let sims: Vec<f64> = runs.iter().map(|v| v.iter().sum::<f64>() / n).collect();
                        let errs: Vec<f64> = runs
                            .iter()
                            .map(|v| {
                                let d: Vec<f64> = v.iter().zip(&runs[0]).map(|(a, b)| a - b).collect();
                                let m = d.iter().sum::<f64>() / n;
                                (d.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0)).sqrt() / n.sqrt()
                            })
                            .collect();
                        let open = sheet.iter().flatten().filter(|c| c.is_none()).count();
                        let mut line = format!("open {open:>2} roll {r} dice {:?}+{:?}:", super::dice::to_faces(whites), colored);
                        for (k, (_, pred, label)) in opts.iter().enumerate() {
                            line += &format!("  [{label}: pred {:+.1}, sim {:+.1} ±{:.1}]", pred - opts[0].1, sims[k] - sims[0], errs[k]);
                        }
                        let worst = sims.iter().skip(1).map(|s| s - sims[0]).fold(f64::NEG_INFINITY, f64::max);
                        out.push(format!("{}{line}", if worst > 3.0 { "!! " } else { "   " }));
                    }
                    out
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    for l in &results {
        println!("{l}");
    }
    let flagged = results.iter().filter(|l| l.starts_with("!!")).count();
    println!("positions {} flagged (alternative > best by 3+) {flagged}", results.len());
}
