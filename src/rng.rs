use std::time::{SystemTime, UNIX_EPOCH};

// Constants from the famous "Numerical Recipes" textbook.
// Do not change these! They are finely-tuned mathematical magic numbers.
// Ensures the numbers scramble drastically and look chaotic on every loop.
const MULTIPLIER: u64 = 1_664_525;

// An odd prime number that guarantees the generator cycles through
// billions of combinations before it ever repeats the same sequence.
const INCREMENT: u64 = 1_013_904_223;

struct LcgRng {
    state: u64,
}

impl LcgRng {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u32(&mut self) -> u32 {
        self.state = self.state.wrapping_mul(MULTIPLIER).wrapping_add(INCREMENT);
        (self.state >> 32) as u32
    }

    fn gen_range(&mut self, min: u32, max: u32) -> u32 {
        let range = max - min + 1;
        let random_value = self.next_u32() % range;
        min + random_value
    }
}

pub fn generate_random_vec(size: usize, min: u32, max: u32) -> Vec<u32> {
    let current_time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards")
        .as_nanos() as u64;

    let mut rng = LcgRng::new(current_time);
    let mut numbers = Vec::with_capacity(size);

    for _ in 0..size {
        numbers.push(rng.gen_range(min, max));
    }

    numbers
}
