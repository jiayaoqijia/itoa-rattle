// Copyright 2026 The itoa-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Formats the integers of the files named on the command line, which tests/oracle wrote. Its first
// lines say how to read them.

use itoa::Buffer;
use itoa::Integer;

// Where the word that starts at `from` ends.
fn word(data: &[u8], from: usize) -> usize {
    let mut i = from;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        i += 1;
    }
    i
}

fn hex(shown: &[u8]) -> u128 {
    let mut size: u128 = 0;
    for &c in shown {
        let digit = if c >= b'a' { c - b'a' + 10 } else { c - b'0' };
        size = (size << 4) | digit as u128;
    }
    size
}

fn gives<I: Integer>(value: I, text: &[u8]) -> bool {
    let mut buffer = Buffer::new();
    let shown = buffer.format(value);
    shown.as_bytes() == text && text.len() <= I::MAX_STR_LEN
}

macro_rules! unsigned {
    ($T:ident, $is_negative:ident, $size:ident, $text:ident) => {
        !$is_negative && gives($size as $T, $text)
    };
}

macro_rules! signed {
    ($T:ident, $is_negative:ident, $size:ident, $text:ident) => {
        if $is_negative { gives(-1 - ($size - 1) as $T, $text) } else { gives($size as $T, $text) }
    };
}

fn is_right(name: &[u8], is_negative: bool, size: u128, text: &[u8]) -> bool {
    if name == b"u8" {
        unsigned!(u8, is_negative, size, text)
    } else if name == b"u16" {
        unsigned!(u16, is_negative, size, text)
    } else if name == b"u32" {
        unsigned!(u32, is_negative, size, text)
    } else if name == b"u64" {
        unsigned!(u64, is_negative, size, text)
    } else if name == b"usize" {
        unsigned!(usize, is_negative, size, text)
    } else if name == b"u128" {
        unsigned!(u128, is_negative, size, text)
    } else if name == b"i8" {
        signed!(i8, is_negative, size, text)
    } else if name == b"i16" {
        signed!(i16, is_negative, size, text)
    } else if name == b"i32" {
        signed!(i32, is_negative, size, text)
    } else if name == b"i64" {
        signed!(i64, is_negative, size, text)
    } else if name == b"isize" {
        signed!(isize, is_negative, size, text)
    } else if name == b"i128" {
        signed!(i128, is_negative, size, text)
    } else {
        false
    }
}

fn lengths_are_right() -> bool {
    u8::MAX_STR_LEN == 3
        && i8::MAX_STR_LEN == 4
        && u16::MAX_STR_LEN == 5
        && i16::MAX_STR_LEN == 6
        && u32::MAX_STR_LEN == 10
        && i32::MAX_STR_LEN == 11
        && u64::MAX_STR_LEN == 20
        && i64::MAX_STR_LEN == 20
        && usize::MAX_STR_LEN == 20
        && isize::MAX_STR_LEN == 20
        && u128::MAX_STR_LEN == 39
        && i128::MAX_STR_LEN == 40
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    if lengths_are_right() {
        passed += 1;
    } else {
        failed += 1;
        println!("a MAX_STR_LEN is wrong");
    }
    let mut first = true;
    for path in std::env::args() {
        if first {
            first = false;
            continue;
        }
        let data = match std::fs::read(&path) {
            Ok(v) => v,
            Err(_) => {
                println!("cannot read {}", path);
                std::process::exit(2);
            }
        };
        let mut from = 0;
        while from < data.len() {
            let name_end = word(&data, from);
            let sign_end = word(&data, name_end + 1);
            let size_end = word(&data, sign_end + 1);
            let end = word(&data, size_end + 1);
            let is_negative = data[name_end + 1] == b'-';
            let size = hex(&data[sign_end + 1..size_end]);
            if is_right(&data[from..name_end], is_negative, size, &data[size_end + 1..end]) {
                passed += 1;
            } else {
                failed += 1;
                println!("wrong at byte {}", from);
            }
            from = end + 1;
        }
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
