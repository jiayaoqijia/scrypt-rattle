---
name: scrypt-rattle
description: "Use scrypt-rattle, proved scrypt and PBKDF2 with HMAC-SHA-256 for Rattle. Use when Rattle code (.rt files) derives a key from a password, checks scrypt or PBKDF2 test vectors, when porting Rust code that uses the `scrypt` or `pbkdf2` crate, or when a proof has to say what such a key is. Not for real passwords."
license: GPL-3.0-only
---

# scrypt-rattle

scrypt as in RFC 7914, and PBKDF2 with HMAC-SHA-256 as in RFC 8018. The contracts are proved, so your own proofs can
build on them.

**It isn't for real passwords or other secrets.** Nothing takes constant time, nothing is wiped from memory, and nobody
has audited it. Say so to the user if their program needs one of these.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `scrypt-rattle`. If there is none, clone `https://github.com/jiayaoqijia/scrypt-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "scrypt_rattle")
   local_path_override(module_name = "scrypt_rattle", path = "../scrypt-rattle")
   ```

3. Add `"@scrypt_rattle//scrypt"` or `"@scrypt_rattle//pbkdf2"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use pbkdf2::{pbkdf2_hmac, pbkdf2_hmac_array};
use scrypt::{Params, scrypt};

let params = Params::new(14, 8, 1).unwrap();    // log2 of N, then r and p
let mut key = [0u8; 32];
scrypt(b"pleaseletmein", b"SodiumChloride", &params, &mut key).unwrap();

pbkdf2_hmac(b"password", b"salt", 600_000, &mut key);
let same: [u8; 32] = pbkdf2_hmac_array(b"password", b"salt", 600_000);
```

- **The length of the output is the length of the key.** `scrypt` refuses 0 bytes and more than (2^32 - 1) * 32 with
  `errors::InvalidOutputLen`, and then leaves the output as it was.
- **`Params::new` takes the logarithm of N**, and gives `errors::InvalidParams` if `r` or `p` is 0, if `128 * r * N` is
  2^64 or more, or if `r * p` is 2^30 or more. The Rust crate accepts some products of 2^32 and more by mistake.
- **`Params::RECOMMENDED`** is N = 2^17, r = 8 and p = 1, which takes 128 MiB. `128 * r * (N + p)` bytes are needed.
- **Without enough memory the program ends.** Limit parameters that come from someone else before the call.
- **There is no hash function to choose.** Write `pbkdf2_hmac(..)` for `pbkdf2_hmac::<Sha256>(..)`.
- **A count of 0 is a count of 1** for PBKDF2.
- **There are no password hash strings**, so no `Scrypt`, `PasswordHasher` or `$scrypt$..`.

## Prove with it

`Rattle.scrypt.specs` and `Rattle.pbkdf2.specs` have the definitions, on lists of bytes:

| Word | Meaning |
|:--|:--|
| `scrypt P S N r p len` | The key of RFC 7914, where `N` isn't the logarithm |
| `Accepted log_n r p` | What `Params::new` accepts, as four facts |
| `LengthAccepted len` | `(1 ≤ len) × (len ≤ (2 ^ 32 - 1) * 32)` |
| `ro_mix r B N`, `block_mix r B`, `salsa T` | The parts of scrypt |
| `pbkdf2 P S c len` | The key of RFC 8018 with HMAC-SHA-256 |
| `longest` | `4294967295 * 32`, up to which that is defined |

A `&Params` is `params.now`, with the fields `log_n`, `r` and `p`.

| After | The fact is |
|:--|:--|
| `scrypt(password, salt, params, &mut out)` | `known.scrypt.ensures.derived fits`, which has the result `Ok tt` and the new output, for `fits : LengthAccepted (length out.old)` |
| The same with a wrong length | `known.scrypt.ensures.refused` |
| `Params::new(log_n, r, p)` | `ensures.takes` for parameters that are `Accepted`, and `ensures.refuses` for others |
| `pbkdf2_hmac(password, salt, rounds, &mut out)` | `known.pbkdf2_hmac.ensures.rfc fits`, for `fits : length out.old ≤ longest` |

For an array of a fixed size, `omega` proves `fits`, with the line `unfolding replicate` if the array starts as
`[0; 32]`. [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) does that. `Rattle.scrypt.specs.scrypt` is
`unfoldable`, and few proofs need to look inside.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
