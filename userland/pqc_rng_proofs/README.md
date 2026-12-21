# pqc_rng_proofs

Host proofs that the post-quantum samplers of the kernel draw only from the seeded RNG and refuse when it cannot answer. The SPHINCS+, NTRU and McEliece files are mounted where the kernel has them, over its own SHA-3 and constant-time code ([`lib.rs:28`](src/lib.rs#L28 "crypto")); only the RNG stands in. No other crate depends on it; the flake runs it as `proofs-pqc_rng_proofs` ([`checks.nix:23`](../../tools/nix/checks.nix#L23 "_proofs")).

## What it holds

| File | Role |
|---|---|
| [`lib.rs`](src/lib.rs#L45 "pqc") | mounts `src/crypto` with `rng` bound to the stand-in |
| [`stand_in.rs`](src/stand_in.rs#L34 "fail_from") | a fixed word stream that fails from its Nth draw on, or at only the Nth, on this thread; only refusing calls exist, so a sampler using another would not build ([`stand_in.rs:19`](src/stand_in.rs#L19 "build")) |
| [`stand_in/derived.rs`](src/stand_in/derived.rs#L26 "random_range_secure") | 32-bit draws and bounded draws by rejection, as the kernel makes them |
| [`tests/`](src/tests/mod.rs#L17 "mceliece") | one file per scheme |

## What it proves

| Property | Test |
|---|---|
| A SPHINCS+ key pair takes three fresh seeds, and any one failed draw refuses it | [`sphincs.rs:29`](src/tests/sphincs.rs#L29 "a_key_pair_takes_three_fresh_seeds"), [`:40`](src/tests/sphincs.rs#L40 "any_one_failed_draw_refuses_the_key_pair"), [`:49`](src/tests/sphincs.rs#L49 "each_failed_draw_refuses_the_key_pair") |
| A failed draw refuses a SPHINCS+ signature | [`sphincs.rs:57`](src/tests/sphincs.rs#L57 "a_failed_draw_refuses_the_signature") |
| A failed draw refuses an NTRU key pair and an NTRU encapsulation | [`ntru.rs:30`](src/tests/ntru.rs#L30 "a_failed_draw_refuses_the_key_pair"), [`:40`](src/tests/ntru.rs#L40 "a_failed_draw_refuses_the_encapsulation") |
| A failed draw refuses a McEliece key pair and a McEliece encapsulation | [`mceliece.rs:30`](src/tests/mceliece.rs#L30 "a_failed_draw_refuses_the_key_pair"), [`:41`](src/tests/mceliece.rs#L41 "a_failed_draw_refuses_the_encapsulation") |

## Run it

```sh
cargo test --manifest-path userland/pqc_rng_proofs/Cargo.toml
```

Run on 2026-12-14: 8 passed, 0 failed. The test profile builds at `opt-level = 2` because the samplers do real work.

## Limits

The test files record three defects in the kernel code, older than these proofs and reported rather than fixed:

- SPHINCS+ signing shifts the 32-bit leaf index by up to 54 bits; a debug build panics from the fourth layer and a release build wraps to a wrong index, so no whole signature is tested ([`sphincs.rs:20`](src/tests/sphincs.rs#L20 "shifts")).
- NTRU key generation never ends: each secret is zero at x = 1, so it has no inverse and the loop draws forever; only refusals are tested ([`ntru.rs:20`](src/tests/ntru.rs#L20 "never")).
- McEliece `polynomial_gcd` indexes the degree of a zero polynomial, `usize::MAX`, and panics, so no whole key pair is tested ([`mceliece.rs:22`](src/tests/mceliece.rs#L22 "polynomial_gcd")).

The three schemes are built only with the `pqc-unvetted` feature and are not shipped ([`mod.rs:28`](../../src/crypto/pqc/mod.rs#L28 "pqc-unvetted")). See [post-quantum limits](../../docs/security/post-quantum-limits.md).
