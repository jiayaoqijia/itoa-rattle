// Copyright 2026 The itoa-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the texts of the Rust crate `itoa` 1.0.19.
//!
//! A line is `TYPE SIGN SIZE TEXT`, where SIZE is the integer's absolute value in base 16. There is
//! each integer of 8 and 16 bits. For the wider types there are the ends of their ranges, what lies
//! around each power of 2 and of 10, the cases of the crate's own tests (tests/test.rs, under the
//! MIT license or Apache-2.0), and random integers of every length.

use std::io::Write;

/// SplitMix64, by Sebastiano Vigna (public domain).
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
}

macro_rules! write_one {
    ($out:ident, $T:ident, $bits:expr) => {{
        let value = $bits as $T;
        let text = itoa::Buffer::new().format(value).to_string();
        assert_eq!(text, value.to_string());
        #[allow(unused_comparisons)]
        let (sign, size) = if value < 0 { ('-', (value as i128).unsigned_abs()) } else { ('+', value as u128) };
        writeln!($out, "{} {} {:x} {}", stringify!($T), sign, size, text).unwrap();
    }};
}

macro_rules! write_all {
    ($out:ident, $bits:expr, $($T:ident),*) => {{ $( write_one!($out, $T, $bits); )* }};
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    for bits in 0..=u8::MAX {
        write_all!(out, bits, u8, i8);
    }
    for bits in 0..=u16::MAX {
        write_all!(out, bits, u16, i16);
    }
    let mut centers: Vec<u128> = vec![0, u32::MAX as u128];
    for shift in 0..128 {
        centers.push(1 << shift);
    }
    let mut ten: u128 = 1;
    while let Some(next) = ten.checked_mul(10) {
        centers.push(next);
        centers.push(next * 3);
        ten = next;
    }
    for center in centers {
        for off in 0..5u128 {
            let near = center.wrapping_add(off).wrapping_sub(2);
            write_all!(out, near, u32, i32, u64, i64, usize, isize, u128, i128);
            let below = near.wrapping_neg();
            write_all!(out, below, u32, i32, u64, i64, usize, isize, u128, i128);
        }
    }
    let mut random = Random(20261219);
    for _ in 0..20000 {
        let wide = (random.next() as u128) << 64 | random.next() as u128;
        let bits = wide >> (random.next() % 128);
        write_all!(out, bits, u32, i32, u64, i64, usize, isize, u128, i128);
        write_all!(out, bits.wrapping_neg(), i32, i64, isize, i128);
    }
}
