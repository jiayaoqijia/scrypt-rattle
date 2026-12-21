<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">scrypt-rattle</h1>

<p align="center">
  <strong>scrypt and PBKDF2, proved correct</strong>
  <br />
  The Rust crates <a href="https://github.com/RustCrypto/password-hashes/tree/master/scrypt"><code>scrypt</code></a> and <a href="https://github.com/RustCrypto/password-hashes/tree/master/pbkdf2"><code>pbkdf2</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20scrypt%200.12.0-163%2C083%20cases-blue" alt="tested against scrypt 0.12.0: 163,083 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/RustCrypto/password-hashes"><img src="https://img.shields.io/badge/port%20of-scrypt%20and%20pbkdf2-dea584?logo=rust&amp;logoColor=white" alt="port of: scrypt and pbkdf2" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!IMPORTANT]
> **Don't use this with real passwords or other secrets.** It is a research project, Rattle is a research preview, and
> nobody has audited this code for security.
>
> - **Nothing here takes constant time.** The memory that scrypt reads depends on the password, as RFC 7914 defines it,
>   and nothing is proved about the time of any other step.
> - **Nothing is wiped.** The password's HMAC state, the blocks and the big vector stay in memory after a call.
> - **Tested and not proved:** that the results are those of the Rust crates, the texts of the errors, the constants
>   `RECOMMENDED` and `RECOMMENDED_*`, and `Params::default()`.
> - **Missing:** password hash strings such as `$scrypt$...` with the types `Scrypt` and `PasswordHasher`, and PBKDF2
>   with any hash function but SHA-256.
> - **Running out of memory ends the program.** The parameters choose how much memory scrypt takes.

These functions make a key from a password. PBKDF2 repeats a hash function, so that each guess of an attacker takes
time. scrypt also fills a large vector with data that it needs again in an order that nobody knows before, so that each
guess takes memory too. Here it is proved that both give exactly the key that their RFC defines.

```rust
use pbkdf2::pbkdf2_hmac;
use scrypt::{Params, scrypt};

// N = 2^14, r = 8 and p = 1, which takes 16 MiB
let params = Params::new(14, 8, 1).unwrap();
let mut key = [0u8; 64];
scrypt(b"pleaseletmein", b"SodiumChloride", &params, &mut key).unwrap();
assert!(key[..4] == [0x70, 0x23, 0xbd, 0xcb]);

// 600,000 rounds of HMAC-SHA-256
let mut short = [0u8; 20];
pbkdf2_hmac(b"password", b"salt", 600_000, &mut short);
assert!(short[..4] == [0x66, 0x9c, 0xfe, 0x52]);
```

| Claim | Basis |
|:--|:--|
| `scrypt` gives the key of RFC 7914 for every password, every salt, every length that the RFC allows, and all parameters that `Params::new` accepts | **Proved** |
| `pbkdf2_hmac` gives the key of RFC 8018 with HMAC-SHA-256, for every password, salt and count, and every length that the RFC allows | **Proved** |
| Which parameters and which lengths are refused, and that nothing panics | **Proved** |
| They give the same results as the Rust crates, in 163,083 cases. Where the crate accepts parameters by mistake, this port refuses them | **Tested** |
| scrypt takes as long as the Rust crate, and PBKDF2 18 to 22 % less time on a processor without SHA instructions | **Measured**, on one machine |
| The keys are hard to guess, or the time tells nothing about the password | **No claim** |

**Related work.** Others have these functions in Rattle too:

- [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36/pbkdf2)
  proves PBKDF2 with HMAC-SHA-256 for keys of up to 8,192 bytes.
- [johnpyp/rattle-libs](https://github.com/johnpyp/rattle-libs/tree/e5e4f1ad5a638eefd3b581063ae24d91573d05be/lib/cryptography/password)
  has scrypt, and PBKDF2 with three hash functions. The work is done by functions outside of Rattle, which it calls, and
  the calls have no contract about the key.

This one proves scrypt with all its parts, has the interface of the Rust crates, and says in contracts what is refused.

## Features

- **Proved from the RFCs**: Salsa20/8, scryptBlockMix, scryptROMix with Integerify, PBKDF2, HMAC and SHA-256.
- **The definition is tested too.** The proof checker computes the RFC's test vectors for the parts from it.
- **Exact limits**: a contract says which parameters are accepted, and which are not.
- **Salsa20/8 in four vectors**, with SSE and AVX instructions that Rattle's `u32x4` gives.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/scrypt-rattle.git
cd scrypt-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crates, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/scrypt.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/scrypt.txt

# The same with the RFC's largest vector, which needs 1 GiB of memory
bazel run //tests/vector_test -- $PWD/tests/vectors/scrypt.txt --large
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "scrypt_rattle")
local_path_override(module_name = "scrypt_rattle", path = "../scrypt-rattle")
```

and depend on what you need in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@scrypt_rattle//pbkdf2",
        "@scrypt_rattle//scrypt",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the main part of the
definition of scrypt, from [`scrypt/specs/Rfc.antt`](scrypt/specs/Rfc.antt), which follows the steps of RFC 7914.
Strings are lists of bytes, and `++` puts one behind another:

```
mix_x r B zero = block B (2 * r - 1)
mix_x r B (suc i) = salsa (xor (mix_x r B i) (block B i))

block_mix r B = joined (λ i. mix_y r B (2 * i)) r ++ joined (λ i. mix_y r B (2 * i + 1)) r

rom_v r B zero = B
rom_v r B (suc i) = block_mix r (rom_v r B i)

integerify r X = of_little_endian (block X (2 * r - 1))

rom_x r B N zero = rom_v r B N
rom_x r B N (suc i) =
    let X : List ℕ = rom_x r B N i in
    let j : ℕ = integerify r X % N in
    block_mix r (xor X (rom_v r B j))

ro_mix r B N = rom_x r B N N

scrypt P S N r p dkLen =
    let B : List ℕ = pbkdf2 P S 1 (p * 128 * r) in
    pbkdf2 P (joined (λ i. ro_mix r (lane r B i) N) p) 1 dkLen
```

```mermaid
flowchart LR
    src["<b>scrypt/src, pbkdf2/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>scrypt/specs, pbkdf2/specs</b><br/>the RFCs"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>scrypt/proofs, pbkdf2/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `scrypt` | For 1 to (2^32 - 1) * 32 bytes, the result is `Ok(())` and the output is the RFC's key. For any other length it is `InvalidOutputLen`, and the output stays as it was |
| `Params::new` | It gives the parameters if `r` and `p` aren't 0, `128 * r * N` is below 2^64 and `r * p` is below 2^30. Otherwise it gives `InvalidParams` |
| `Params::recommended`, `log_n`, `n`, `r`, `p` | The values, where `n` is 2 to the power of `log_n` |
| `pbkdf2_hmac`, `pbkdf2_hmac_array` | For up to (2^32 - 1) * 32 bytes, the output is the key of RFC 8018. A count of 0 gives the key of a count of 1. The contract also says what a longer output gets, where the RFC defines nothing |

A value of the type `Params` always has parameters that `Params::new` accepts, so `scrypt` needs no error for them.
Nothing panics, and every call ends.

The proofs go through all steps: the vectors compute Salsa20/8, the blocks go in and out as little-endian words,
BlockMix puts the even blocks before the odd ones, `V` has the N strings of the RFC, and the 8 bytes that the code reads
give the same `j` as the whole number of 64 bytes.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: [`scrypt/specs/Rfc.antt`](scrypt/specs/Rfc.antt),
  [`scrypt/specs/Limits.antt`](scrypt/specs/Limits.antt), [`pbkdf2/specs/Rfc.antt`](pbkdf2/specs/Rfc.antt), and the
  standards of [HMAC](hmac_sha2/specs/Fips.antt) and [SHA-256](sha256/specs/Fips.antt). The proof checker computes test
  vectors of RFC 7914 from them, [for scrypt's parts](scrypt/proofs/Examples.antt) and [for
  PBKDF2](pbkdf2/proofs/Examples.antt).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes or what can be learnt from its timing. A program can still end
because it has no stack or heap left. scrypt takes `128 * r * (N + p)` bytes and a little more.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| scrypt | 305 | 243 | 1,304 |
| PBKDF2 | 67 | 70 | 340 |
| HMAC and SHA-256, from openssl-rattle | 299 | 209 | 1,102 |

That is about four lines of proof for each line of scrypt and PBKDF2. Most of the proofs carry a fact from one shape to
another: from four vectors to 16 words, from words to bytes, and from blocks in a row to the RFC's strings.

## Design

```mermaid
flowchart LR
    pw["password, salt"] --> first["<b>PBKDF2</b><br/>1 round"]
    first --> b["<b>B</b><br/>p parts of 128 r bytes"]
    b -- "one part after the other" --> rom["<b>ROMix</b>"]
    rom --> b2["B, mixed"]
    pw --> last["<b>PBKDF2</b><br/>1 round, with B as the salt"]
    b2 --> last
    last --> key["the key"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class first,rom,last step
    class key done
```

ROMix has two loops over the big vector `V`. The place `j` in the second loop is why scrypt takes memory, and also why
its time depends on the password:

```mermaid
flowchart LR
    x["X"] -- "N times: keep X in V,<br/>then BlockMix" --> v[("<b>V</b><br/>N strings of 128 r bytes")]
    v --> pick["<b>j = Integerify(X) mod N</b><br/>X = BlockMix(X xor V[j])"]
    pick -- "N times" --> pick
    pick --> out["X"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class v,pick step
    class out done
```

**Salsa20/8** works on four vectors of four words. The first has the diagonal of the square of 16 words, so that the
four columns are computed at once, and then the four rows after the vectors were turned. The blocks stay in this order
in `V`, and only the start and the end of ROMix change them from bytes and back.

**No zeros are written to `V`** before it is filled. All parts use the same `V`, one after the other.

## API

| Part | Available |
|:--|:--|
| `scrypt::scrypt` | `scrypt(password, salt, &params, &mut output)` |
| `scrypt::Params` | `new`, `recommended`, `log_n`, `n`, `r`, `p`, `RECOMMENDED`, `RECOMMENDED_LOG_N`, `RECOMMENDED_R`, `RECOMMENDED_P`, `RECOMMENDED_LEN`, with `Clone`, `Copy`, `Debug`, `Default`, `PartialEq` |
| `scrypt::errors` | `InvalidParams`, `InvalidOutputLen`, with `Clone`, `Copy`, `Debug`, `Display`, `Eq`, `PartialEq`, `std::error::Error` |
| `pbkdf2` | `pbkdf2_hmac(password, salt, rounds, &mut output)`, `pbkdf2_hmac_array::<N>(password, salt, rounds)` |

The Rust crate writes `pbkdf2_hmac::<Sha256>`. Here there is only SHA-256, so leave that out.

### What is missing

- Password hash strings: the types `Scrypt` and `Pbkdf2`, the traits `PasswordHasher` and `PasswordVerifier`, the
  modules `phc` and `mcf`, and `Params::new_with_output_len`.
- PBKDF2 with SHA-1, SHA-512 or a pseudorandom function of your own, so `pbkdf2`, `pbkdf2_array` and
  `pbkdf2_hmac_with_params`.
- The feature `parallel`, which computes the `p` parts in several threads, and the feature `kdf`.
- A comparison in constant time. Don't compare keys with `==` where someone can measure the time.

### Where it differs from the Rust crates

| Case | Rust crate | This port |
|:--|:--|:--|
| `Params::new` with an `r * p` of 2^32 or more, such as `new(1, 65536, 65536)` | `scrypt` 0.12.0 multiplies in 32 bits. A release build accepts some of these, against the RFC, and a debug build panics | `InvalidParams` |
| `scrypt` with an output of 1 to 31 bytes more than (2^32 - 1) * 32 | It is accepted, though the documentation says otherwise | `InvalidOutputLen` |
| `scrypt` with N above 2^32 | Integerify reads 4 bytes, so the key isn't the RFC's. That takes at least 1 TiB of memory | The RFC's key |
| `scrypt` with a big vector of 2^63 bytes or more | It panics with "capacity overflow" | The program ends, as it does without memory |
| `pbkdf2_hmac` with more than (2^32 - 1) * 32 bytes | The block's number wraps in a release build, and a debug build panics | It wraps |

The first row is tested. The others were found by reading the crate's code. Both the crate and this port accept N = 1,
which the RFC excludes, and neither checks that N is below 2^(128 * r / 8). The crate explains that this bound is [an
error in the RFC](https://www.rfc-editor.org/errata/eid5971).

## Use it with an AI model

[`skills/scrypt-rattle`](skills/scrypt-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/scrypt-rattle
/plugin install scrypt-rattle@scrypt-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/scrypt-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a program that checks the scrypt test vectors in a file, and prove that it compares whole keys.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`scrypt`](scrypt) | scrypt: the code with its contracts in `src`, RFC 7914 in `specs`, and the proofs |
| [`pbkdf2`](pbkdf2) | PBKDF2 with HMAC-SHA-256, in the same way, with RFC 8018. `lemmas` has what other crates may import |
| [`hmac_sha2`](hmac_sha2), [`sha256`](sha256) | HMAC-SHA-256 and SHA-256, [from openssl-rattle](THIRD_PARTY.md) |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crates |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them, and has the RFC's vectors |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

**The RFC's vectors.** The proved program computes the two vectors for PBKDF2 and the four for scrypt in RFC 7914. The
last one needs 1 GiB, so it runs only with `--large`. The vectors for Salsa20/8, BlockMix and ROMix are checked by each
build, as [proofs](scrypt/proofs/Examples.antt) about the definition.

**The Rust crates.** The program replays 163,083 cases with what `scrypt` 0.12.0 and `pbkdf2` 0.13.0 gave:

- 2,424 calls of `scrypt`, with all N up to 2^7, `r` up to 9 and `p` up to 4, random larger ones, passwords and salts
  of 0 to 149 bytes, and keys of 0 to 199 bytes. A key of 0 bytes is an error, whose texts are compared too.
- 10,809 calls of the two PBKDF2 functions, with keys of 0 to 2,097,153 bytes and counts from 0 to 100,000.
- 149,850 calls of `Params::new`, around each limit. In 22,147 of them the crate accepted parameters whose `r * p`
  doesn't fit into 32 bits, and there the test expects the error.

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Forty-eight planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- Salsa20/8: a rotation by 8 instead of 7, a rotation that loses a bit, an old word where the new one belongs, a vector
  that is turned the wrong way, one double round less, no addition of the input at the end, and an exclusive or that
  misses four words
- bytes and blocks: two words that change places when a block is read or when it is written, words that overlap, the
  same block read again and again, and a block written to the wrong place
- BlockMix: it starts with the first block, it doesn't interleave its output, both halves of the output are the same, it
  uses each even block twice, and it doesn't chain the odd blocks
- ROMix: Integerify with only 32 bits, modulo 2 * N, or from the last block but one, the strings of `V` read in another
  order, step 2 done N / 2 times, step 3 done N - 1 times, step 2 that mixes the first string again and again, and
  step 3 that takes another string than the chosen one
- `Params`: `log_n` = 56 refused, `p` = 0 accepted, a `V` of 2^64 bytes, an `r * p` of 2^30, an `r * p` that wraps in 32
  bits, another `r` from `recommended()`, an `n()` that is twice N, and `r` and `p` that change places
- `scrypt`: a key that is up to 31 bytes too long, a key of 0 bytes, 2 rounds in the first or in the last PBKDF2, the
  first part left out, and parts that overlap
- PBKDF2: blocks numbered from 2, a round less, a round more, only the last round kept, the sum hashed again, the
  number 1 for the last block, blocks that overlap, and `pbkdf2_hmac_array` with 1 round
- SHA-256: a wrong digit in a constant

Three of them are what the Rust crate does: the 32 bits of Integerify, the product that wraps, and the 31 bytes.

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it. Two more bugs were refused only because a step had another name
or because a proof couldn't be read any more, so they aren't counted.

The build accepts bugs in what has no contract. Three were planted there, and the tests found each: another text of an
error, another `p` in `RECOMMENDED`, and another `r` in `Params::default()`.

</details>

## Benchmarks

One call, and the lower the better. The keys have 32 bytes unless it says otherwise. `Rust` is `scrypt` 0.12.0 and
`pbkdf2` 0.13.0, compiled by rustc 1.97 with LTO. Rattle always assumes a processor with AVX2, and the last column lets
rustc assume it too.

| Call | Size | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| `scrypt` | N = 2^4, r = 1, p = 1 | **9.2 µs** | 10.6 µs | 10.5 µs |
| | N = 2^10, r = 8, p = 1 | **1.79 ms** | 1.84 ms | 1.80 ms |
| | N = 2^14, r = 8, p = 1 | **31.3 ms** | 32.6 ms | 33.3 ms |
| | N = 2^17, r = 8, p = 1 | **376 ms** | 382 ms | 377 ms |
| `pbkdf2_hmac` | 1 round | **1.33 µs** | 1.68 µs | 1.63 µs |
| | 1,000 rounds | **666 µs** | 829 µs | 811 µs |
| | 600,000 rounds | **399 ms** | 498 ms | 485 ms |
| | 1 round, 16 KiB | **343 µs** | 438 µs | 461 µs |

These are the best of 162 runs, in which the three programs took turns, on a cloud machine (Intel Xeon at 2.2 GHz) that
was shared and busy with other work. A typical run took 12 to 80 % longer, so small differences mean nothing, and
the two are equally fast for scrypt.

The processor has no SHA instructions. Where there are some, the Rust crate uses them, and this port doesn't, so PBKDF2
should then be much slower here than in Rust. That wasn't measured. `bazel run //bench` and `cargo run --release` in
`bench/rust` time the same source.

## FAQ

### Can I use it for passwords?

No. Nobody has audited it, it wipes nothing, and nothing is known about its timing. Use a library that people
maintain for this purpose.

### Is a proof not enough?

The proof says that the key is the right one. It doesn't say that nobody can learn the password from the time, the
cache or the memory of the program, or that your parameters are high enough.

### Why does `Params::new` refuse what the Rust crate accepts?

RFC 7914 bounds `r * p`, and the crate means to check that. But its product wraps in 32 bits, so some large values pass.
This port follows the RFC, and [the table](#where-it-differs-from-the-rust-crates) has all such cases.

### How much memory does it take?

`128 * r * (N + p)` bytes and a little more, so 128 MiB for the recommended parameters. If the program doesn't get them,
then it ends. That isn't an error that you can handle, so limit the parameters if they come from someone else.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use the Rust crates there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //scrypt:scrypt.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/scrypt-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

scrypt-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`scrypt`](https://github.com/RustCrypto/password-hashes/tree/master/scrypt) and
[`pbkdf2`](https://github.com/RustCrypto/password-hashes/tree/master/pbkdf2) by the RustCrypto Developers, which are
under the MIT or Apache-2.0 license, as you choose. SHA-256 and HMAC follow OpenSSL, and come with their proofs from
[openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle). None of these authors has a part in this port.
scrypt is by Colin Percival, and Salsa20 by Daniel J. Bernstein. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from
where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
