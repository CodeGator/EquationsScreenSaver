//! Which equation is up, how far through its turn, and what comes next.

/// How long an equation takes to leave, and the dark pause after it.
pub const LEAVE: f32 = 1.5;
const PAUSE: f32 = 0.5;

struct Random(u64);

impl Random {
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x2545_f491_4f6c_dd1d) | 1)
    }

    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 16) % n as u64) as usize
    }
}

/// One moment of the show.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moment {
    pub equation: usize,
    /// How many equations came before this one.
    pub turn: u32,
    /// Seconds since this one arrived, standing still once it starts to leave.
    pub age: f32,
    /// From 0 to 1 as it goes.
    pub leaving: f32,
    /// How far the page is moved, so that nothing burns in.
    pub shift: [f32; 2],
}

pub struct Show {
    random: Random,
    count: usize,
    /// The equations still to come in this round; the next is last.
    bag: Vec<usize>,
    equation: usize,
    turn: u32,
    began: f32,
    /// How long each is shown before it leaves.
    stay: f32,
    shift: [f32; 2],
}

impl Show {
    pub fn new(count: usize, stay: f32, seed: u64) -> Self {
        let mut show = Self {
            random: Random::new(seed),
            count,
            bag: Vec::new(),
            equation: usize::MAX,
            turn: 0,
            began: 0.0,
            stay,
            shift: [0.0; 2],
        };
        show.next();
        show
    }

    /// Puts a certain equation up, to look at it.
    pub fn force(&mut self, equation: usize) {
        self.equation = equation % self.count;
    }

    fn next(&mut self) {
        if self.bag.is_empty() {
            self.bag = (0..self.count).collect();
            for i in (1..self.count).rev() {
                self.bag.swap(i, self.random.below(i + 1));
            }
            // A new round must not open with the one just shown.
            if self.count > 1 && self.bag.last() == Some(&self.equation) {
                self.bag.swap(0, self.count - 1);
            }
        }
        self.equation = self.bag.pop().unwrap_or(0);
        self.shift = [
            self.random.below(41) as f32 - 20.0,
            self.random.below(29) as f32 - 14.0,
        ];
    }

    /// The show at `time` seconds, which never goes backward.
    pub fn at(&mut self, time: f32) -> Moment {
        let whole = self.stay + LEAVE + PAUSE;
        while time - self.began >= whole {
            self.began += whole;
            self.turn += 1;
            self.next();
        }
        let age = time - self.began;
        Moment {
            equation: self.equation,
            turn: self.turn,
            age: age.min(self.stay),
            leaving: ((age - self.stay) / LEAVE).clamp(0.0, 1.0),
            shift: self.shift,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_equation_has_a_turn_and_none_twice_running() {
        for seed in 0..50 {
            let mut show = Show::new(3, 10.0, seed);
            let seen: Vec<usize> = (0..30)
                .map(|i| show.at(i as f32 * (10.0 + LEAVE + PAUSE) + 1.0).equation)
                .collect();
            for round in seen.chunks(3) {
                let mut round = round.to_vec();
                round.sort();
                assert_eq!(round, [0, 1, 2]);
            }
            assert!(seen.windows(2).all(|w| w[0] != w[1]));
        }
    }

    #[test]
    fn leaves_after_its_stay() {
        let mut show = Show::new(3, 10.0, 1);
        assert_eq!(show.at(5.0).leaving, 0.0);
        let going = show.at(10.0 + LEAVE / 2.0);
        assert_eq!(going.age, 10.0);
        assert!((going.leaving - 0.5).abs() < 1e-3);
    }
}
