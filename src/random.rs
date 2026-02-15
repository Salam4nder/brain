/// DISCLAIMER: Generated with chat geppity.
use std::time::{SystemTime, UNIX_EPOCH};

/// Simple xorshift64* PRNG
struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }

    fn next_usize(&mut self, max: usize) -> usize {
        (self.next_u64() as usize) % max
    }
}

pub fn random_string(length: usize) -> String {
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

    // Seed using current time in nanoseconds.
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards")
        .as_nanos() as u64;

    let mut rng = XorShift64::new(seed);

    (0..length)
        .map(|_| {
            let idx = rng.next_usize(CHARSET.len());
            CHARSET[idx] as char
        })
        .collect()
}

fn main() {
    let s = random_string(16);
    println!("{}", s);
}
