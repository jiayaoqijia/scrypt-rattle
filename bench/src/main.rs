// Copyright 2026 The scrypt-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

/// What `times.rs` uses. The Rust crate also wants the name of the hash function.
mod api {
    pub use pbkdf2::pbkdf2_hmac;
}

fn main() {
    times::all();
}
