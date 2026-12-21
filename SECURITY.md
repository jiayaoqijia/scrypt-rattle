# Security

**Don't use this with real passwords or other secrets.** It is a research project, nobody has audited it, and
only the newest commit on `main` gets fixes.

## Report a bug

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/scrypt-rattle/security/advisories/new),
and not in a public issue. Say which commit you used, and give the input or the code that shows the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside an array.
- A result that breaks a function's contract.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report: nothing takes constant time, and scrypt reads memory at places that depend on
the password. Nothing is wiped from memory. A program ends if it has no stack or heap left, which large parameters of
scrypt can bring about.

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
