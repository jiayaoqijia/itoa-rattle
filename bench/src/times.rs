// Copyright 2026 The itoa-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the text of integers. This file also compiles against the Rust crate `itoa`, with which it
// compares: see README.md.

use itoa::Buffer;
use itoa::Integer;
use std::hint::black_box;
use std::time::Instant;

const ROUNDS: usize = 50000000;

fn one<I: Integer>(name: &str, value: I) {
    let mut buffer = Buffer::new();
    let mut sum: usize = 0;
    let start = Instant::now();
    for _ in 0..ROUNDS {
        sum = sum.wrapping_add(black_box(buffer.format(black_box(value))).len());
    }
    let nanos = start.elapsed().as_nanos() as u64;
    let hundredths = nanos * 100 / ROUNDS as u64;
    black_box(sum);
    println!("{:<26} {:>4}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// A thousand random integers in turn, so that their lengths can't be predicted.
fn mixed() {
    let mut values: Vec<u64> = Vec::new();
    let mut state: u64 = 20261219;
    for _ in 0..1000 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        values.push(state >> (state >> 58));
    }
    let mut buffer = Buffer::new();
    let mut sum: usize = 0;
    let start = Instant::now();
    for _ in 0..ROUNDS / 1000 {
        for &value in &values {
            sum = sum.wrapping_add(black_box(buffer.format(black_box(value))).len());
        }
    }
    let nanos = start.elapsed().as_nanos() as u64;
    let hundredths = nanos * 100 / ROUNDS as u64;
    black_box(sum);
    println!("{:<26} {:>4}.{:02} ns", "u64, random lengths", hundredths / 100, hundredths % 100);
}

pub fn all() {
    one("u64 0", 0u64);
    one("u64 4294967295", 4294967295u64);
    one("u64 18446744073709551615", u64::MAX);
    one("i64 lowest", i64::MIN);
    one("i16 0", 0i16);
    one("i16 -32768", i16::MIN);
    one("u32 1234567", 1234567u32);
    one("u128 0", 0u128);
    one("u128 highest", u128::MAX);
    mixed();
}
