use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use serde::Serialize;

use crate::games::{bimaru, nonogram};

const CAPACITY: usize = 2;
const RETRY_AFTER_FAILURE: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Debug)]
pub struct PoolKey {
    pub game: &'static str,
    pub size: usize,
    pub difficulty: &'static str,
}

/// The combinations that can take longer than a second to generate.
pub const POOLED: [PoolKey; 5] = [
    PoolKey { game: "bimaru", size: 12, difficulty: "easy" },
    PoolKey { game: "bimaru", size: 12, difficulty: "medium" },
    PoolKey { game: "bimaru", size: 12, difficulty: "hard" },
    PoolKey { game: "nonogram", size: 25, difficulty: "medium" },
    PoolKey { game: "nonogram", size: 25, difficulty: "hard" },
];

enum Pooled {
    Bimaru(bimaru::types::BimaruPuzzle),
    Nonogram(nonogram::types::NonogramPuzzle),
}

#[derive(Serialize)]
pub struct PoolStatus {
    #[serde(flatten)]
    pub key: PoolKey,
    pub ready: bool,
}

#[derive(Default)]
pub struct PuzzlePool {
    slots: Mutex<HashMap<PoolKey, VecDeque<Pooled>>>,
    wake: Condvar,
}

impl PuzzlePool {
    pub fn start() -> Arc<Self> {
        let pool = Arc::new(Self::default());
        let worker = Arc::clone(&pool);
        std::thread::spawn(move || worker.fill_forever());
        pool
    }

    fn find(game: &str, size: usize, difficulty: &str) -> Option<PoolKey> {
        POOLED
            .iter()
            .copied()
            .find(|k| k.game == game && k.size == size && k.difficulty == difficulty)
    }

    fn take(&self, key: PoolKey) -> Option<Pooled> {
        let taken = self.slots.lock().ok()?.get_mut(&key)?.pop_front();
        self.wake.notify_one();
        taken
    }

    pub fn take_bimaru(&self, size: usize, difficulty: &str) -> Option<bimaru::types::BimaruPuzzle> {
        match self.take(Self::find("bimaru", size, difficulty)?)? {
            Pooled::Bimaru(p) => Some(p),
            Pooled::Nonogram(_) => None,
        }
    }

    pub fn take_nonogram(&self, size: usize, difficulty: &str) -> Option<nonogram::types::NonogramPuzzle> {
        match self.take(Self::find("nonogram", size, difficulty)?)? {
            Pooled::Nonogram(p) => Some(p),
            Pooled::Bimaru(_) => None,
        }
    }

    pub fn status(&self) -> Vec<PoolStatus> {
        let slots = self.slots.lock().ok();
        POOLED
            .iter()
            .map(|&key| PoolStatus {
                key,
                ready: slots.as_ref().is_some_and(|s| s.get(&key).is_some_and(|q| !q.is_empty())),
            })
            .collect()
    }

    // Every key gets its first puzzle before any key gets a second.
    fn next_to_fill(slots: &HashMap<PoolKey, VecDeque<Pooled>>) -> Option<PoolKey> {
        POOLED
            .iter()
            .copied()
            .map(|k| (k, slots.get(&k).map_or(0, VecDeque::len)))
            .filter(|&(_, n)| n < CAPACITY)
            .min_by_key(|&(_, n)| n)
            .map(|(k, _)| k)
    }

    fn fill_forever(&self) {
        loop {
            let key = {
                let Ok(mut slots) = self.slots.lock() else { return };
                loop {
                    if let Some(key) = Self::next_to_fill(&slots) {
                        break key;
                    }
                    let Ok(guard) = self.wake.wait(slots) else { return };
                    slots = guard;
                }
            };
            match generate(key) {
                Some(puzzle) => {
                    let Ok(mut slots) = self.slots.lock() else { return };
                    slots.entry(key).or_default().push_back(puzzle);
                }
                None => std::thread::sleep(RETRY_AFTER_FAILURE),
            }
        }
    }
}

fn generate(key: PoolKey) -> Option<Pooled> {
    match key.game {
        "bimaru" => {
            let fleet = bimaru::types::Fleet::for_size(key.size, key.size);
            bimaru::generator::generate(key.size, key.size, key.difficulty, &fleet)
                .map(|s| Pooled::Bimaru(s.puzzle))
        }
        _ => nonogram::generator::generate(key.size, key.size, key.difficulty)
            .map(|s| Pooled::Nonogram(s.puzzle)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_every_key_once_before_any_twice() {
        let mut slots: HashMap<PoolKey, VecDeque<Pooled>> = HashMap::new();
        let mut order = Vec::new();
        for _ in 0..POOLED.len() {
            let k = PuzzlePool::next_to_fill(&slots).unwrap();
            order.push(k);
            slots.entry(k).or_default().push_back(Pooled::Nonogram(nonogram::generator::generate(5, 5, "easy").unwrap().puzzle));
        }
        assert_eq!(order.len(), POOLED.len());
        assert!(POOLED.iter().all(|k| order.contains(k)));
        for _ in 0..POOLED.len() {
            let k = PuzzlePool::next_to_fill(&slots).unwrap();
            slots.entry(k).or_default().push_back(Pooled::Nonogram(nonogram::generator::generate(5, 5, "easy").unwrap().puzzle));
        }
        assert!(PuzzlePool::next_to_fill(&slots).is_none());
    }

    fn small_nonogram() -> Pooled {
        Pooled::Nonogram(nonogram::generator::generate(5, 5, "easy").unwrap().puzzle)
    }

    #[test]
    fn take_returns_oldest_and_frees_a_slot_for_refill() {
        let pool = PuzzlePool::default();
        let key = PuzzlePool::find("nonogram", 25, "hard").unwrap();
        let (first, second) = (small_nonogram(), small_nonogram());
        let first_clues = match &first { Pooled::Nonogram(p) => p.row_clues.clone(), _ => unreachable!() };
        {
            let mut slots = pool.slots.lock().unwrap();
            for k in POOLED {
                slots.entry(k).or_default().extend([small_nonogram(), small_nonogram()]);
            }
            *slots.get_mut(&key).unwrap() = VecDeque::from([first, second]);
            assert!(PuzzlePool::next_to_fill(&slots).is_none());
        }

        assert!(pool.take_bimaru(25, "hard").is_none(), "a nonogram key must not serve bimaru");
        assert!(pool.take_nonogram(20, "hard").is_none(), "an unpooled size takes nothing");
        assert_eq!(pool.take_nonogram(25, "hard").unwrap().row_clues, first_clues);

        let slots = pool.slots.lock().unwrap();
        assert_eq!(PuzzlePool::next_to_fill(&slots), Some(key));
        drop(slots);
        assert!(pool.status().iter().all(|s| s.ready));
        pool.take_nonogram(25, "hard");
        assert!(!pool.status().iter().find(|s| s.key == key).unwrap().ready);
    }

    #[test]
    fn only_slow_combinations_are_pooled() {
        assert!(PuzzlePool::find("bimaru", 12, "hard").is_some());
        assert!(PuzzlePool::find("bimaru", 10, "hard").is_none());
        assert!(PuzzlePool::find("nonogram", 25, "easy").is_none());
    }
}
