# baked_trust_proofs

Host proofs of which trust a kernel build may embed. The rules are the kernel build script files themselves, mounted by `#[path]`: `build_baked_trust_rule.rs` and `build_ceiling_rule.rs` ([`src/lib.rs:6`](src/lib.rs#L6 "build_baked_trust_rule"), [`src/lib.rs:13`](src/lib.rs#L13 "build_ceiling_rule")). They show that a release build refuses a test trust set or a policy key named at build time, and that a production or release build refuses an image capability ceiling that is absent, short or zero ([`src/ceiling_tests.rs:3`](src/ceiling_tests.rs#L3 "NKA-2026-023")). 11 tests pass.

## What it holds

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | the two build rules by path |
| [`src/refusal_tests.rs`](src/refusal_tests.rs) | `NONOS_BAKED_TRUST_DIR` and `NONOS_DEVICE_POLICY_PUBKEY` overrides against the release rule ([`refusal_tests.rs:7`](src/refusal_tests.rs#L7 "NONOS_BAKED_TRUST_DIR")) |
| [`src/ceiling_tests.rs`](src/ceiling_tests.rs) | the image ceiling, including the committed `image_capability_ceiling.bin` ([`ceiling_tests.rs:9`](src/ceiling_tests.rs#L9 "COMMITTED")) |

## What it proves

| Test | Property |
|---|---|
| `a_release_build_refuses_each_override_and_names_it` | each override is refused by name in a release build ([`refusal_tests.rs:20`](src/refusal_tests.rs#L20 "a_release_build_refuses_each_override_and_names_it")) |
| `a_release_build_with_the_trees_trust_goes_on` | the trust of the tree passes |
| `a_build_that_is_not_for_release_may_take_a_test_set` | any other build may take either ([`refusal_tests.rs:35`](src/refusal_tests.rs#L35 "a_build_that_is_not_for_release_may_take_a_test_set")) |
| `the_build_asks_before_it_reads_the_set` | the refusal is decided before the set is read |
| `a_strict_build_refuses_an_absent_ceiling`, `..._of_any_other_length`, `..._a_zero_ceiling` | absent, wrong-length or zero ceilings are refused ([`ceiling_tests.rs:27`](src/ceiling_tests.rs#L27 "a_strict_build_refuses_a_zero_ceiling")) |
| `a_strict_build_takes_any_non_zero_eight_byte_ceiling` | any non-zero 8-byte ceiling is taken |
| `a_development_build_refuses_nothing` | development builds keep the unrestricted default ([`ceiling_tests.rs:40`](src/ceiling_tests.rs#L40 "a_development_build_refuses_nothing")) |
| `the_committed_ceiling_builds_strict` | the committed ceiling passes the strict rule ([`ceiling_tests.rs:47`](src/ceiling_tests.rs#L47 "the_committed_ceiling_builds_strict")) |

## Run it

```sh
cargo test --manifest-path userland/baked_trust_proofs/Cargo.toml
nix build .#checks.x86_64-linux.proofs-baked_trust_proofs -L
```

Run here on 2026-12-14 with `--offline --locked`: 11 passed, 0 failed. Every `*_proofs` directory with a lock file is a Nix lane ([`checks.nix:22`](../../tools/nix/checks.nix#L22 "proofDirs")).

## Limits

- It tests the decision of the build rules, not a built kernel; the rules are mounted by the build files [`build_baked_trust.rs`](../../build_baked_trust.rs#L22 "build_baked_trust_rule") and [`build_trust_stage.rs`](../../build_trust_stage.rs#L23 "build_ceiling_rule").
- It does not check the contents of the trust set, only which set a release may take.
