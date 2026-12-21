// Copyright 2026 The scrypt-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Runs the test vectors of RFC 7914, and then the cases of the file named on the command line, which tests/oracle
// wrote. Its first lines say how to read it. With `--large` after the file, the vector that takes 1 GiB runs too.

mod rfc;

use pbkdf2::{pbkdf2_hmac, pbkdf2_hmac_array};
use scrypt::{Params, scrypt};

// The number at `from`, and where the next field starts.
fn number(data: &[u8], from: usize) -> (u64, usize) {
    let mut i = from;
    let mut value: u64 = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as u64;
        i += 1;
    }
    (value, i + 1)
}

fn half(digit: u8) -> u8 {
    if digit <= b'9' { digit - b'0' } else { digit - b'a' + 10 }
}

// The bytes at `from`, two digits each, and where the next field starts.
fn bytes(data: &[u8], from: usize) -> (Vec<u8>, usize) {
    let mut i = from;
    let mut out: Vec<u8> = Vec::new();
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        out.push(half(data[i]) * 16 + half(data[i + 1]));
        i += 2;
    }
    (out, i + 1)
}

// What `scrypt` leaves in 170, 170, .., with 1 before it, or with 0 if there was an error.
fn with_scrypt(params: &Params, password: &[u8], salt: &[u8], len: usize) -> Vec<u8> {
    let mut key: Vec<u8> = vec![170; len];
    let mut out: Vec<u8> = Vec::new();
    match scrypt(password, salt, params, &mut key) {
        Ok(()) => out.push(1),
        Err(error) => {
            out.push(0);
            out.extend_from_slice(format!("{} {:?}", error, error).as_bytes());
        }
    }
    out.extend_from_slice(&key);
    out
}

// What `Params::new` gives, in words.
fn with_params(log_n: u64, r: u64, p: u64) -> Vec<u8> {
    let text = match Params::new(log_n as u8, r as u32, p as u32) {
        Ok(params) => format!("{:?} {} {} {} {}", params, params.log_n(), params.n(), params.r(), params.p()),
        Err(error) => format!("{} {:?}", error, error),
    };
    text.into_bytes()
}

fn with_array(password: &[u8], salt: &[u8], rounds: u32, len: usize) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    match len {
        0 => out.extend_from_slice(&pbkdf2_hmac_array::<0>(password, salt, rounds)),
        1 => out.extend_from_slice(&pbkdf2_hmac_array::<1>(password, salt, rounds)),
        32 => out.extend_from_slice(&pbkdf2_hmac_array::<32>(password, salt, rounds)),
        _ => out.extend_from_slice(&pbkdf2_hmac_array::<100>(password, salt, rounds)),
    }
    out
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let large = match std::env::args().nth(2) {
        Some(word) => word == "--large",
        None => false,
    };
    let (mut passed, mut failed) = rfc::run(large);
    println!("vectors of RFC 7914: {} passed, {} failed", passed, failed);

    let same = [Params::default(), Params::RECOMMENDED, Params::recommended()];
    for params in same {
        if params == Params::new(Params::RECOMMENDED_LOG_N, Params::RECOMMENDED_R, Params::RECOMMENDED_P).unwrap() {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the recommended parameters");
        }
    }

    let mut from = 0;
    while from < data.len() {
        let kind = data[from];
        let (a, next) = number(&data, from + 2);
        let (b, next) = number(&data, next);
        let (c, next) = number(&data, next);
        let (len, next) = number(&data, next);
        let (password, next) = bytes(&data, next);
        let (salt, next) = bytes(&data, next);
        let (expected, next) = bytes(&data, next);
        let len = len as usize;
        let got = match kind {
            b's' => match Params::new(a as u8, b as u32, c as u32) {
                Ok(params) => with_scrypt(&params, &password, &salt, len),
                Err(_) => Vec::new(),
            },
            b'k' => {
                let mut key: Vec<u8> = vec![170; len];
                pbkdf2_hmac(&password, &salt, a as u32, &mut key);
                key
            }
            b'a' => with_array(&password, &salt, a as u32, len),
            _ => with_params(a, b, c),
        };
        if got == expected {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", from);
        }
        from = next;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 100 {
        std::process::exit(1);
    }
}
