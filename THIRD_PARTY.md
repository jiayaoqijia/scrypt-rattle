# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crates `scrypt` and `pbkdf2`

`scrypt` is copyright (c) 2021-2026 The RustCrypto Project Developers, under the
[MIT](licenses/scrypt/LICENSE-MIT) or [Apache-2.0](licenses/scrypt/LICENSE-APACHE) license, as you choose. `pbkdf2` is
copyright (c) 2017 Artyom Pavlov and (c) 2018-2023 The RustCrypto Project Developers, under the
[MIT](licenses/pbkdf2/LICENSE-MIT) or [Apache-2.0](licenses/pbkdf2/LICENSE-APACHE) license.

| Files | Follow |
|:--|:--|
| `scrypt/src/lib.rt`, `scrypt/src/params.rt`, `scrypt/src/errors.rt` | The interface of `scrypt` 0.12.0: the names, the signatures, the recommended values, what is refused, and the texts of the errors |
| `scrypt/src/salsa.rt` | The order of the words in four vectors, which its code for SSE2 has too |
| `pbkdf2/src/lib.rt` | The interface of `pbkdf2` 0.13.0, and what it does for a count of 0 and for a key that is too long |

`tests/oracle` and `bench/rust` depend on the crates, and `cargo` downloads them. No copy of them is in this repository.

## OpenSSL, by way of openssl-rattle

`sha256` and `hmac_sha2` were copied from the folder `crypto` of
[openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle/tree/43cc3746b402e8f8d1c53a0adc402b763df2dcdb/crypto) at commit `43cc374`. The code
follows OpenSSL's `crypto/sha/sha256.c` and `crypto/hmac/hmac.c`, copyright The OpenSSL Project Authors, under the
[Apache License 2.0](licenses/openssl/LICENSE). Each file with code keeps that notice. The specifications, the proofs
and the changes are by the authors of openssl-rattle, under GPL-3.0-only.

`sha256` is unchanged. `hmac_sha2` lost its half for SHA-512, SHA-384 and their relatives.

## Other ports in Rattle

| Files | Come from |
|:--|:--|
| `scrypt/proofs/Lanes.antt`, `scrypt/proofs/Shuffles.antt`, and the operations on vectors in `scrypt/src/salsa.rt` | [blake3-rattle](https://github.com/jiayaoqijia/blake3-rattle) and [chacha20-rattle](https://github.com/jiayaoqijia/chacha20-rattle), under GPL-3.0-only, with changes |

The [README](README.md) names two other projects that have scrypt or PBKDF2. Nothing here comes from them.

## The definitions

- `scrypt/specs/Rfc.antt` and `scrypt/specs/Limits.antt` follow [RFC 7914](https://www.rfc-editor.org/rfc/rfc7914) by
  Colin Percival and Simon Josefsson. Its test vectors are in `scrypt/proofs/Examples.antt`,
  `pbkdf2/proofs/Examples.antt` and `tests/vector_test/src/rfc.rs`, and one is in `example/src/main.rt`. Comments quote
  two of the RFC's lines of C code.
- `pbkdf2/specs/Rfc.antt` follows section 5.2 of [RFC 8018](https://www.rfc-editor.org/rfc/rfc8018), edited by Kathleen
  Moriarty, Burt Kaliski and Andreas Rusch.
- `hmac_sha2/specs/Fips.antt` follows FIPS 198-1, and `sha256/specs/Fips.antt` follows FIPS 180-4.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
