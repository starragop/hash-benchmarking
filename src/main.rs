use std::{ time::Instant, hint::black_box, fs::File, io::{BufWriter, Write}};

use md5::{Md5, Digest};

const BENCHMARK_CYCLES: usize = 2usize.pow(12);

const TARGET_SEED: u64 = 0x5EED_1234_ABCD_EF01;

// 
const TARGET_SIZES: [usize; 8] = [0, 8, 64, 512, 4_096, 32_768, 262_144, 1_048_576];

const ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

type TestResult = [(usize, [u128; BENCHMARK_CYCLES]); TARGET_SIZES.len()];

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

fn md5_benchmark(target_string: &String) -> [u128; BENCHMARK_CYCLES] {
    let mut hasher = Md5::new();
    let mut results: [u128; BENCHMARK_CYCLES] = [0; BENCHMARK_CYCLES];

    for iteration in 0 .. BENCHMARK_CYCLES {
        let run_start = Instant::now();

        hasher.update(black_box(target_string));
        black_box(hasher.finalize_reset());

        let run_duration = run_start.elapsed().as_nanos();

        results[iteration] = run_duration;
    }

    return results;
}

fn write_results_to_csv(name: &str, results: TestResult) -> std::io::Result<()> {
    let file = File::create(&name)?;

    let mut out_buffer = BufWriter::new(file);
    writeln!(out_buffer, "size_bytes,cycle,duration_ns")?;

    for (_, (target_size, timings)) in results.iter().enumerate() {
        for (cycle, duration_ns) in timings.iter().enumerate() {
            writeln!(out_buffer, "{},{},{}", target_size, cycle, duration_ns)?;
        }
    }

    let _ = out_buffer.flush();
    Ok(())
}

fn main() {
    let target_strings: [String; TARGET_SIZES.len()] = get_target_strings();

    let results: TestResult =
        std::array::from_fn(|target_index| {
            let input: &String = &target_strings[target_index];
            (input.len(), md5_benchmark(input))
        });
    
    let _ = write_results_to_csv("md5.csv", results);
}
