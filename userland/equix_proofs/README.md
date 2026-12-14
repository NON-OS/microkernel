# equix_proofs

Host proofs for [`nonos_equix`](../nonos_equix/README.md), the port of HashX
and Equi-X that `capsule_net_anon` uses for the Tor onion-service
proof-of-work puzzle and that `capsule_payment`, `nonos_nox_chunks` and
`nonos_nox_meter` also depend on. Every expected value comes from outside the
port: Tor 0.4.9.17 `src/ext/equix` built from
[`vectors/equix_gen.c`](vectors/equix_gen.c), the upstream HashX test suite,
and RFC 7693 for BLAKE2b ([`src/lib.rs:21`](src/lib.rs#L21 "hex")).

## What it holds

| Path | Role |
|---|---|
| [`vectors/equix.expect`](vectors/equix.expect) | output of the reference build, the source of the solve and verify vectors |
| [`src/tests/vectors.rs`](src/tests/vectors.rs#L24 "EXPECT") | reads `equix.expect` into typed records |
| [`src/hex.rs`](src/hex.rs#L22 "hex") | hex to bytes, for the tests only |
| `src/tests/*.rs` | one test file per primitive |

## What it proves

| File | Property | Cite |
|---|---|---|
| `blake2b.rs` | BLAKE2b matches RFC 7693 Appendix A and the Tor build, salted and not, across the 128-byte block edge | [blake2b](src/tests/blake2b.rs#L36 "rfc_7693_appendix_a") |
| `hashx.rs` | HashX matches the upstream suite values; one seed byte changes every output | [hashx](src/tests/hashx.rs#L25 "upstream_suite_values") |
| `equix_solve.rs` | for 32 challenges the solver finds the reference solutions in the same order | [solve](src/tests/equix_solve.rs#L33 "every_reference_solution_list_matches_in_order") |
| `equix_verify.rs` | every reference solution verifies; each way of breaking one is refused with its own reason; of 40320 index orderings exactly one is accepted | [verify](src/tests/equix_verify.rs#L32 "every_reference_solution_verifies") |
| `incremental.rs` | hashing in slices, as the capsule does per tick, equals one call whatever the slice size | [slices](src/tests/incremental.rs#L39 "slice_size_does_not_matter") |
| `onion_puzzle.rs` | the solutions of the Tor solve loop and of `test_hs_pow.c` verify under the 100-byte onion challenge and meet their effort; vectors Tor rejects fail | [onion](src/tests/onion_puzzle.rs#L51 "every_solve_loop_answer_verifies_and_meets_its_effort") |

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/equix_proofs/Cargo.toml
```

Run on 2026-12-14: 28 tests passed, 0 failed. Regenerating `equix.expect`
needs a Tor source tree and a C compiler; the steps are in the header of
[`vectors/equix_gen.c`](vectors/equix_gen.c).

## Limits

The tests hold the port to the reference values; they do not measure solve
time on a NONOS machine, and they do not run the onion-service introduction
that uses the puzzle. See [anonymity transports](../../docs/security/anonymity-transports.md).
