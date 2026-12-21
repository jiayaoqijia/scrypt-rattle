# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**`scrypt` gives the key of RFC 7914.** That holds for every password, every salt, every length from 1 to
(2^32 - 1) * 32 bytes, and all parameters that `Params::new` accepts. For any other length the result is
`InvalidOutputLen`, and the output stays as it was. The contract is in [`scrypt/src/lib.rt`](scrypt/src/lib.rt), and the
RFC in [`scrypt/specs/Rfc.antt`](scrypt/specs/Rfc.antt).

**`Params::new` accepts exactly what [`scrypt/specs/Limits.antt`](scrypt/specs/Limits.antt) says**: `r` and `p` aren't
0, `128 * r * N` is below 2^64, and `r * p` is below 2^30. A value of the type `Params` can't have others.

**`pbkdf2_hmac` and `pbkdf2_hmac_array` give the key of RFC 8018** with HMAC-SHA-256, for every password, every salt,
every count and up to (2^32 - 1) * 32 bytes. The RFC has no count of 0, and here it gives the same as 1. A longer output
has a contract too, which says that the block's number wraps in 32 bits
([`pbkdf2/specs/Crate.antt`](pbkdf2/specs/Crate.antt)).

**They never panic, and always end.** Every function is `#[total]`.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- There is no `unsafe` block. No crate calls foreign code, sets `proved = False`, lists modules as `unproved` or adds
  an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does the time depend on the password? | Yes. scrypt reads memory at places that depend on it, as the RFC defines it. For all other steps, nothing is known |
| Is the password wiped from memory? | No, and neither are the states of HMAC, the blocks, the big vector and the keys on the stack |
| Is the key hard to guess? | Nothing. That depends on the password, the parameters and the functions themselves |
| Can a program run out of memory or stack? | Yes. Either one ends the program, and the theorem allows that. scrypt takes `128 * r * (N + p)` bytes and a little more |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crates do? | 163,083 cases give the same results, but for the parameters that [the crate accepts by mistake](README.md#where-it-differs-from-the-rust-crates). The contracts of `scrypt` say nothing of the crate |
| Are the texts of the errors and the output of `Debug` right? | The tests compare them with those of the Rust crate. They have no contract |
| Are `RECOMMENDED`, `RECOMMENDED_*` and `Params::default()` the values that they should be? | The tests compare them. Only `Params::recommended()` has a contract |

## What the proofs rest on

- **The definitions.** They are about 200 lines for scrypt and PBKDF2, and 145 for HMAC and SHA-256, and follow
  RFC 7914, RFC 8018, FIPS 198-1 and FIPS 180-4. The proof checker computes the RFC's vectors for Salsa20/8, BlockMix, ROMix and
  PBKDF2 from them, in [`scrypt/proofs/Examples.antt`](scrypt/proofs/Examples.antt) and
  [`pbkdf2/proofs/Examples.antt`](pbkdf2/proofs/Examples.antt). The vectors for the whole of scrypt are run by a program
  that was proved.
- **Two readings of the RFC.** It leaves out the "endianness conversion" of Salsa20/8, and the definition takes the
  lowest byte of a word first, as the RFC's vectors do. And the definition gives a key for each N that is a power of
  2, also for N = 1 and for N of 2^(128 * r / 8) or more, which the RFC excludes and `Params::new` accepts.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
