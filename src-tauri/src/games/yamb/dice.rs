use std::sync::OnceLock;

pub type Counts = [u8; 6];

pub const KEY_SPACE: usize = 46656;

pub fn key(c: &Counts) -> usize {
    c.iter().rev().fold(0, |k, &n| k * 6 + n as usize)
}

pub fn size(c: &Counts) -> u8 {
    c.iter().sum()
}

pub fn add(a: &Counts, b: &Counts) -> Counts {
    std::array::from_fn(|i| a[i] + b[i])
}

pub fn from_faces(faces: &[u8]) -> Counts {
    let mut c = [0u8; 6];
    for &f in faces {
        c[(f - 1) as usize] += 1;
    }
    c
}

pub fn to_faces(c: &Counts) -> Vec<u8> {
    (0..6)
        .flat_map(|i| std::iter::repeat_n(i as u8 + 1, c[i] as usize))
        .collect()
}

pub fn multisets(n: u8) -> Vec<Counts> {
    fn go(i: usize, left: u8, cur: &mut Counts, out: &mut Vec<Counts>) {
        if i == 5 {
            cur[5] = left;
            out.push(*cur);
            return;
        }
        for k in 0..=left {
            cur[i] = k;
            go(i + 1, left - k, cur, out);
        }
    }
    let mut out = Vec::new();
    go(0, n, &mut [0; 6], &mut out);
    out
}

pub fn sub_multisets(c: &Counts) -> Vec<Counts> {
    let mut out = vec![[0u8; 6]];
    for i in 0..6 {
        let mut next = Vec::with_capacity(out.len() * (c[i] as usize + 1));
        for base in &out {
            for k in 0..=c[i] {
                let mut s = *base;
                s[i] = k;
                next.push(s);
            }
        }
        out = next;
    }
    out
}

pub struct Outcome {
    pub counts: Counts,
    pub p: f64,
}

fn factorial(n: u8) -> f64 {
    (1..=n as u32).map(f64::from).product()
}

fn outcomes(n: u8) -> Vec<Outcome> {
    let total = 6f64.powi(n as i32);
    multisets(n)
        .into_iter()
        .map(|counts| {
            let ways = factorial(n) / counts.iter().map(|&k| factorial(k)).product::<f64>();
            Outcome { counts, p: ways / total }
        })
        .collect()
}

pub struct Tables {
    pub fives: Vec<Counts>,
    pub holds: Vec<Counts>,
    five_index: Vec<u16>,
    hold_index: Vec<u16>,
    pub five_holds: Vec<Vec<usize>>,
    pub hold_outcomes: Vec<Vec<(usize, f64)>>,
    pub start: Vec<(usize, f64)>,
}

impl Tables {
    pub fn five(&self, c: &Counts) -> usize {
        self.five_index[key(c)] as usize
    }

    pub fn hold(&self, c: &Counts) -> usize {
        self.hold_index[key(c)] as usize
    }
}

pub fn tables() -> &'static Tables {
    static T: OnceLock<Tables> = OnceLock::new();
    T.get_or_init(|| {
        let fives = multisets(5);
        let holds: Vec<Counts> = (0..=4).flat_map(multisets).collect();
        let rolls: Vec<Vec<Outcome>> = (0..=5).map(outcomes).collect();
        let mut five_index = vec![u16::MAX; KEY_SPACE];
        for (i, f) in fives.iter().enumerate() {
            five_index[key(f)] = i as u16;
        }
        let mut hold_index = vec![u16::MAX; KEY_SPACE];
        for (i, h) in holds.iter().enumerate() {
            hold_index[key(h)] = i as u16;
        }
        let five_holds = fives
            .iter()
            .map(|f| {
                sub_multisets(f)
                    .iter()
                    .filter(|h| size(h) < 5)
                    .map(|h| hold_index[key(h)] as usize)
                    .collect()
            })
            .collect();
        let hold_outcomes = holds
            .iter()
            .map(|h| {
                rolls[(5 - size(h)) as usize]
                    .iter()
                    .map(|o| (five_index[key(&add(h, &o.counts))] as usize, o.p))
                    .collect()
            })
            .collect();
        let start = rolls[5].iter().map(|o| (five_index[key(&o.counts)] as usize, o.p)).collect();
        Tables { fives, holds, five_index, hold_index, five_holds, hold_outcomes, start }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_of_multisets() {
        assert_eq!(multisets(5).len(), 252);
        assert_eq!(tables().holds.len(), 1 + 6 + 21 + 56 + 126);
    }

    #[test]
    fn roll_probabilities_sum_to_one() {
        for n in 0..=5 {
            let s: f64 = outcomes(n).iter().map(|o| o.p).sum();
            assert!((s - 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn sub_multisets_of_pair() {
        assert_eq!(sub_multisets(&from_faces(&[2, 2, 5])).len(), 6);
    }
}
