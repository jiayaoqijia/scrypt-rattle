// Copyright 2026 The scrypt-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crates `scrypt` 0.12.0 and `pbkdf2` 0.13.0 give. Run it with
//! `--release`, since a debug build of `scrypt` panics for some parameters.
//!
//! A line is `KIND A B C LENGTH PASSWORD SALT EXPECTED`. The first four after KIND are in base 10, and the last three
//! have two digits for each byte. The kinds are:
//!
//! - `s`: `scrypt` with log N, r and p. EXPECTED starts with 1 if it worked, or with 0 and the error's texts. Then
//!   comes what is in the output, which was 170, 170, .. before.
//! - `k`: `pbkdf2_hmac` with A rounds
//! - `a`: `pbkdf2_hmac_array` with A rounds
//! - `n`: `Params::new` with log N, r and p. EXPECTED is a text with the parameters or the error.
//!
//! `Params::new` multiplies r by p in 32 bits, and so takes some parameters that are too large. Where that product
//! wraps, the line expects the error that the crate's documentation and the RFC ask for.

use pbkdf2::sha2::Sha256;
use pbkdf2::{pbkdf2_hmac, pbkdf2_hmac_array};
use scrypt::{scrypt, Params};
use std::io::Write;

/// SplitMix64, by Sebastiano Vigna (public domain).
struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, limit: u64) -> u64 {
        self.next() % limit
    }

    fn bytes(&mut self, len: u64) -> Vec<u8> {
        (0..len).map(|_| (self.next() >> 56) as u8).collect()
    }
}

struct Out {
    file: std::io::BufWriter<std::fs::File>,
}

impl Out {
    fn line(&mut self, kind: char, numbers: [u64; 4], password: &[u8], salt: &[u8], expected: &[u8]) {
        let [a, b, c, len] = numbers;
        write!(self.file, "{kind} {a} {b} {c} {len}").unwrap();
        for bytes in [password, salt, expected] {
            write!(self.file, " ").unwrap();
            for byte in bytes {
                write!(self.file, "{byte:02x}").unwrap();
            }
        }
        writeln!(self.file).unwrap();
    }

    fn scrypt(&mut self, (log_n, r, p): (u8, u32, u32), password: &[u8], salt: &[u8], len: u64) {
        let mut key = vec![170; len as usize];
        let mut expected = match scrypt(password, salt, &Params::new(log_n, r, p).unwrap(), &mut key) {
            Ok(()) => vec![1],
            Err(error) => {
                let mut texts = vec![0];
                texts.extend(format!("{error} {error:?}").bytes());
                texts
            }
        };
        expected.extend(key);
        self.line('s', [log_n as u64, r as u64, p as u64, len], password, salt, &expected);
    }

    fn pbkdf2(&mut self, rounds: u32, password: &[u8], salt: &[u8], len: u64) {
        let mut key = vec![170; len as usize];
        pbkdf2_hmac::<Sha256>(password, salt, rounds, &mut key);
        self.line('k', [rounds as u64, 0, 0, len], password, salt, &key);
    }

    fn array<const N: usize>(&mut self, rounds: u32, password: &[u8], salt: &[u8]) {
        let key = pbkdf2_hmac_array::<Sha256, N>(password, salt, rounds);
        self.line('a', [rounds as u64, 0, 0, N as u64], password, salt, &key);
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = Out { file: std::io::BufWriter::new(std::fs::File::create(path).unwrap()) };
    let mut random = Random { state: 20261221 };

    // PBKDF2: every length up to 200, the counts around 0 and 1, and passwords around the 64 bytes of a block
    for len in 0..=200 {
        for rounds in 0..4 {
            let (password, salt) = (random.bytes(len), random.bytes(200 - len));
            out.pbkdf2(rounds, &password, &salt, len);
        }
    }
    for _ in 0..2000 {
        let (rounds, password, salt, len) =
            (random.below(300) as u32, random.below(150), random.below(150), random.below(300));
        let (password, salt) = (random.bytes(password), random.bytes(salt));
        out.pbkdf2(rounds, &password, &salt, len);
        out.array::<0>(rounds, &password, &salt);
        out.array::<1>(rounds, &password, &salt);
        out.array::<32>(rounds, &password, &salt);
        out.array::<100>(rounds, &password, &salt);
    }
    // Enough blocks for a second byte of the block's number, and a third one
    for len in [32 * 255, 32 * 256, 32 * 257 + 5, 32 * 65536 + 1] {
        out.pbkdf2(1, b"password", b"salt", len);
    }
    out.pbkdf2(100_000, b"password", b"salt", 40);

    // scrypt: all small parameters, and then random ones
    for log_n in 0..8 {
        for r in 1..=9 {
            for p in 1..=4 {
                let (password, salt, len) = (random.below(100), random.below(100), random.below(150));
                let (password, salt) = (random.bytes(password), random.bytes(salt));
                out.scrypt((log_n, r, p), &password, &salt, len);
            }
        }
    }
    for _ in 0..2000 {
        let log_n = random.below(12) as u8;
        let r = 1 + random.below(20) as u32;
        let p = 1 + random.below(5) as u32;
        let (password, salt, len) = (random.below(150), random.below(150), random.below(200));
        let (password, salt) = (random.bytes(password), random.bytes(salt));
        out.scrypt((log_n, r, p), &password, &salt, len);
    }
    for len in 0..=130 {
        out.scrypt((3, 2, 2), b"password", b"salt", len);
    }
    for params in [(1, 1000, 1), (0, 1, 3000), (15, 8, 1), (16, 1, 2), (2, 333, 7)] {
        out.scrypt(params, b"password", b"salt", 64);
    }

    // Params::new, around each limit
    let mut sizes: Vec<u32> = vec![0, 1, 2, 3, 7, 8, 9, 1000, 32767, 32768, 32769, 0x3fff_ffff, 0x4000_0000, u32::MAX];
    for shift in 1..32 {
        sizes.push(1 << shift);
    }
    let mut wrapped = 0;
    for log_n in (0..=70).chain([127, 128, 255]) {
        for &r in &sizes {
            for &p in &sizes {
                let mut result = Params::new(log_n, r, p);
                if r.checked_mul(p).is_none() {
                    wrapped += result.is_ok() as u32;
                    result = Err(scrypt::errors::InvalidParams);
                }
                let text = match result {
                    Ok(params) => {
                        format!("{params:?} {} {} {} {}", params.log_n(), params.n(), params.r(), params.p())
                    }
                    Err(error) => format!("{error} {error:?}"),
                };
                out.line('n', [log_n as u64, r as u64, p as u64, 0], b"", b"", text.as_bytes());
            }
        }
    }
    println!("the crate took {wrapped} parameters whose r * p doesn't fit into 32 bits");
}
