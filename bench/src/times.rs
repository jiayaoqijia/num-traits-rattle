// Copyright 2026 The num-traits-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times a few methods through their traits. This file also compiles against the Rust crate `num-traits`, with which
// it compares: see README.md.

use num_traits::{
    checked_pow, CheckedAdd, CheckedMul, Euclid, Num, Pow, PrimInt, SaturatingSub, Signed, ToPrimitive, WrappingMul,
};
use std::hint::black_box;
use std::time::Instant;

const COUNT: usize = 1024;
const ROUNDS: usize = 200;
const RUNS: usize = 9;

fn random() -> Vec<u64> {
    let mut data: Vec<u64> = Vec::new();
    let mut state: u64 = 20261221;
    for _ in 0..COUNT + 1 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        data.push(state ^ (state >> 29));
    }
    data
}

// `best` is the time of all rounds together.
fn report(name: &str, best: u64, calls: usize) {
    let hundredths = best * 100 / calls as u64;
    println!("{:<28} {:>6}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// Times `$call` over every number `$x` and its neighbour `$y`, and adds up what it gives so that nothing is dropped.
macro_rules! time {
    ($name:expr, $data:ident, |$x:ident, $y:ident| $call:expr) => {{
        let mut best = u64::MAX;
        for _ in 0..RUNS {
            let start = Instant::now();
            let mut sum: u64 = 0;
            for _ in 0..ROUNDS {
                for i in 0..COUNT {
                    let $x = black_box($data[i]);
                    let $y = black_box($data[i + 1]);
                    sum = sum.wrapping_add($call);
                }
            }
            black_box(sum);
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        report($name, best, COUNT * ROUNDS);
    }};
}

pub fn all() {
    let data = random();
    let mut texts: Vec<String> = Vec::new();
    for i in 0..COUNT {
        texts.push(format!("{}", data[i]));
    }

    time!("u64 checked_add", data, |x, y| match CheckedAdd::checked_add(&x, &y) {
        Some(sum) => sum,
        None => 1,
    });
    time!("u64 checked_mul", data, |x, y| match CheckedMul::checked_mul(&(x >> 33), &(y >> 30)) {
        Some(product) => product,
        None => 1,
    });
    time!("u64 wrapping_mul", data, |x, y| WrappingMul::wrapping_mul(&x, &y));
    time!("i32 saturating_sub", data, |x, y| SaturatingSub::saturating_sub(&(x as i32), &(y as i32)) as u64);
    time!("i64 div_euclid", data, |x, y| Euclid::div_euclid(&(x as i64), &((y as i64) | 1)) as u64);
    time!("i64 rem_euclid", data, |x, y| Euclid::rem_euclid(&(x as i64), &((y as i64) | 1)) as u64);
    time!("i32 abs", data, |x, y| Signed::abs(&((x ^ y) as i32)) as u64);
    time!("i64 to_u8", data, |x, y| match ((x ^ y) as i64 >> 55).to_u8() {
        Some(small) => small as u64,
        None => 300,
    });
    time!("u64 count_ones", data, |x, y| PrimInt::count_ones(x ^ y) as u64);
    time!("u32 swap_bytes", data, |x, y| PrimInt::swap_bytes((x ^ y) as u32) as u64);
    time!("i16 unsigned_shr", data, |x, y| PrimInt::unsigned_shr(x as i16, y as u32) as u64);
    time!("u64 pow, a u32 exponent", data, |x, y| Pow::pow(x, (y >> 58) as u32));
    time!("u64 pow, a usize exponent", data, |x, y| Pow::pow(x, (y >> 58) as usize));
    time!("u64 checked_pow", data, |x, y| match checked_pow(x >> 56, (y >> 60) as usize) {
        Some(power) => power,
        None => 1,
    });
    time!("u64 from_str_radix, 10", data, |x, y| match <u64 as Num>::from_str_radix(
        &texts[((x ^ y) % COUNT as u64) as usize],
        10
    ) {
        Ok(value) => value,
        Err(_) => 1,
    });
}
