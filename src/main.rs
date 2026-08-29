use std::{ptr::read, time::Instant};

use md5::{Md5, Digest};

const BENCHMARK_CYCLES: usize = 32;

const TARGET_SEED: u64 = 0x5EED_1234_ABCD_EF01;

// 
const TARGET_SIZES: [usize; 8] = [0, 8, 64, 512, 4_096, 32_768, 262_144, 1_048_576];

const ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

// xorshift64*
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Rng(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }

    fn next_u64(&mut self) -> u64 {
        let mut state = self.0;
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        self.0 = state;
        state.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

fn random_string(rng: &mut Rng, len: usize) -> String {
    let mut string = String::with_capacity(len);

    for _ in 0 .. len {
        string.push(ALPHABET[(rng.next_u64() & 63) as usize] as char);
    }

    return string;
}

// One test string per target size in `TARGET_SIZES`
fn get_target_strings() -> [String; TARGET_SIZES.len()] {
    std::array::from_fn(|index| {
        random_string(&mut Rng::new(TARGET_SEED ^ index as u64), TARGET_SIZES[index])
    })
}

fn main() {
    let target_strings: [String; 8] = get_target_strings();
    let mut results: [(u128, u128); BENCHMARK_CYCLES] = [(0, 0); BENCHMARK_CYCLES];
}
