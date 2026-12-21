// Copyright 2026 The scrypt-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times scrypt and PBKDF2. This file also compiles against the Rust crates `scrypt` and `pbkdf2`, with which it
// compares: see README.md.

use crate::api::pbkdf2_hmac;
use scrypt::{Params, scrypt};
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 9;

// `best` is the time of all rounds together.
fn report(name: &str, size: &str, best: u64, rounds: usize) {
    let hundredths = best / 10 / rounds as u64;
    println!("{:<12} {:<28} {:>9}.{:02} us", name, size, hundredths / 100, hundredths % 100);
}

fn one_scrypt(size: &str, log_n: u8, r: u32, p: u32, rounds: usize) {
    let params = Params::new(log_n, r, p).unwrap();
    let mut key = [0u8; 32];
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            scrypt(black_box(b"password"), black_box(b"salt"), &params, &mut key).unwrap();
            black_box(&key);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("scrypt", size, best, rounds);
}

fn one_pbkdf2(size: &str, count: u32, len: usize, rounds: usize) {
    let mut key: Vec<u8> = vec![0; len];
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            pbkdf2_hmac(black_box(b"password"), black_box(b"salt"), count, &mut key);
            black_box(&key);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("pbkdf2_hmac", size, best, rounds);
}

pub fn all() {
    one_scrypt("N = 2^4, r = 1, p = 1", 4, 1, 1, 2000);
    one_scrypt("N = 2^10, r = 8, p = 1", 10, 8, 1, 100);
    one_scrypt("N = 2^14, r = 8, p = 1", 14, 8, 1, 5);
    one_scrypt("N = 2^17, r = 8, p = 1", 17, 8, 1, 1);
    one_pbkdf2("1 round, 32 bytes", 1, 32, 20000);
    one_pbkdf2("1000 rounds, 32 bytes", 1000, 32, 100);
    one_pbkdf2("600000 rounds, 32 bytes", 600000, 32, 1);
    one_pbkdf2("1 round, 16 KiB", 1, 16384, 200);
}
